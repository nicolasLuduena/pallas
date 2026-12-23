# Differences from Pallas v1.5.2

Ledger paths are in `cardano-ledger` at 03f4706c. `Address.hs` is
`libs/cardano-ledger-core/src/Cardano/Ledger/Address.hs`; `Common/` is
`eras/byron/ledger/impl/src/Cardano/Chain/Common/`.

The reason in the first column is the one `vectors/addr_diff.tsv` and `text_diff.tsv` give for every
row where Pallas and the ledger part; the differential tests fail on any other difference.

## Following the ledger: Shelley and stake addresses

| Reason | Pallas | Ledger | Here |
|---|---|---|---|
| `header-bits` | Any network nibble decodes, as `Network::Other(n)` above 1; `0x80`-`0x8f` go to the Byron decoder | Bits 1 to 3 must be clear (`Address.hs` 680, 963); only `0x82` is Byron (676) | `InvalidHeader`. `Network` has two values, `Network.from_id` answers `.None` for other ids, and `hrp` and `to_bech32` cannot fail for a network |
| `pointer-range` | Slot, transaction and certificate are 64-bit. Reading stops at the byte where an integer passes 64 bits, answers the largest 64-bit value, and starts the next integer in the middle of this one | Before version 9 the whole integer is read, its low 64 bits kept (893-900), and the pointer becomes `0, 0, 0` when the parts pass 32, 16 and 16 bits (`mkPtrNormalized`, `Credential.hs` 279). From version 9 it is refused (849-890) | The same as the ledger. `Pointer` has the ledger's widths |
| `pointer-overflow` | For the reason above, accepts a pointer whose last integer is missing | Refused, not enough bytes | Refused |
| `trailing` (accounts) | Bytes after a stake address are ignored | Refused at every version (970) | `TrailingBytes` |
| - | One lenient rule for bytes after a payment address | Refused from version 7 (466-500, 690) | `Address.from_bytes` stays lenient; `Address.from_output` takes the decoder version |

`Pointer.parse_strict` keeps Pallas's meaning, shortest encodings only. That is stricter than any
ledger version: version 9 still takes zero padding up to 5, 3 and 3 bytes. Test: "version 9 accepts
zero padding inside its byte limits".

## Following the ledger: Byron addresses

Pallas checks nothing but the outer shape in `from_bytes` and leaves the payload to `decode`. The
ledger refuses the address, at every version, when any of this fails, and so do we:

| Reason | Ledger |
|---|---|
| `byron-crc` | the CRC-32 must match (`Common/CBOR.hs` 138) |
| `byron-tag` | the tag must be 24 (`libs/cardano-ledger-binary/.../Decoding.hs` 214); Pallas's `TagWrap` ignores it |
| `byron-trailing` | nothing may follow the address, the payload or a known attribute value (`decodeFull'`, `Common/CBOR.hs` 140, `Common/AddrAttributes.hs` 137, 142) |
| `byron-key-order` | attribute keys must increase strictly (`decodeMapSkel`, `Decoding/Decoder.hs` 731) |
| `byron-non-canonical` | the derivation path, the network magic and the address type must use shortest forms (`Common/AddrAttributes.hs` 142, 179, `Common/AddrSpendingData.hs` 110) |
| `byron-indefinite`, `byron-array-length`, `byron-root-length`, `byron-cbor` | definite lengths, arrays of exactly 2 and 3, a root of 28 bytes, keys up to 255, magic up to 32 bits |
| `byron-type` | only 0 and 2 (`Common/AddrSpendingData.hs` 110). `AddrType` and `SpendingData` have no script or other variant |
| `byron-unknown-attribute` | the other way round: keys other than 1 and 2 are kept unread (`Common/AddrAttributes.hs` 143), where Pallas's `decode` fails. Key 0 too: Pallas expects a bare array there, which the ledger's map of byte strings cannot hold |

Attribute values are held decoded: `NetworkTag(u32)` and `DerivationPath` without its inner CBOR
header, where Pallas holds the inner CBOR of both. `AddrAttrs.new` sorts by key and refuses repeats.

## Following the CIPs: text

| Reason | Pallas | CIP | Here |
|---|---|---|---|
| `bech32m` | accepted | CIP-19 names Bech32 (BIP-173) | refused |
| `padding` | ignored | BIP-173 | refused by `pallas_bech32` |
| `byron-in-bech32` | accepted | CIP-19, "User-facing Encoding": reject addresses encoded against convention | `InvalidForByron` |
| - | `ShelleyPaymentPart::to_bech32` and the delegation part's write script hashes as `addr_shared_vkh` and `stake_shared_vkh` | CIP-5: those are hashes of shared verification keys; a script hash is `script` | `script`. Test: "addresses built from parts agree with Pallas" |
| - | `base58` 0.2.0 reads at most 128 bytes, so a longer Byron address fails | no such limit in the ledger | up to `MAX_BASE58_LEN` digits |

Like Pallas, `from_bech32` does not compare the prefix with the header. CIP-19's own examples pair
`addr` and `stake` with testnet enterprise addresses.

## Historical behaviour

The gates are in `pallas.quirks`: `address_may_have_trailing_bytes` and `pointer_may_overflow`
(`HISTORY.md` H-10, H-11). Both change at an era boundary, because blocks are decoded with the first
version of their era (H-02). What else we found:

- **Extra bytes are on mainnet.** Transaction `369826b2...2871c`, slot 39249764 (Mary), pays an
  address followed by 21 bytes. The bytes come from the chain and match the transaction id. It is the
  address of the Rust test `test_minted_extra_bytes_base_address`. Test: "a mainnet output of the Mary
  era has 21 bytes after its address".
- **An overflowing pointer** is in `alonzo27.block` (testnet, Alonzo). Test: "addresses in real blocks
  decode at their version".
- **Conway still accepts padded pointers.** A part may start with zero groups (`80 05` for 5) within 5,
  3 and 3 bytes: the range check looks only at a part that uses its last byte (`Address.hs` 849-890).
- **Byron addresses never had a lenient rule** in this source: Byron and every later era decode them
  with `byronProtVer`. The checks are listed above. Other headers may be longer than needed, so the
  original bytes matter.
- **Stake addresses** have one rule for every version (`Address.hs` 955-971).

A node that syncs from genesis today uses these decoders, so no address on the public chains is
refused by the rule of its era. We have only checked the 1,157 distinct addresses in `test_data`.

## Kept from Pallas

`Address.network` answers `.None` for a Byron address. The ledger's `getNetwork` (`Address.hs` 180)
says testnet when the address names a magic and mainnet otherwise; that is `ByronAddress.network`.

## API

- Fields are public where Rust has accessors: `a.payment`, not `a.payment()`.
- `ByronAddress.new` can fail, and `payload` and `crc` are read-only, so a `ByronAddress` is always valid.
- `ByronAddress` keeps its original bytes and compares by them, as the ledger's `CompactAddr` does.
- `PointerStrictError` is folded into `Error`; `varuint` has one error type.
