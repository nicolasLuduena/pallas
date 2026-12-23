# Where this package differs from Pallas v1.5.2

Ledger paths are relative to `libs/` in `cardano-ledger` at `03f4706`, with `core/` for
`cardano-ledger-core/src/Cardano/Ledger/` and `binary/` for
`cardano-ledger-binary/src/Cardano/Ledger/Binary/`.

No ledger rule listed here depends on the protocol version, so they hold for old blocks too.

## Following the ledger

| Item | Pallas | Ledger | Here | Test |
|---|---|---|---|---|
| Every record and sum | extra elements skipped | refused, `binary/Decoding/Decoder.hs:640` `decodeRecordNamed`, `:656` `decodeRecordSum` | refused | "a credential reads either length form", and the same check on each type |
| `RationalNumber` tag | any | 30, `binary/Plain.hs:159` `decodeRationalWithTag`, from `core/BaseTypes.hs:399` | 30 | "a rational refuses what the ledger refuses" |
| `RationalNumber` length | reads two integers whatever the header says, even past a short array | exactly two, same function | exactly two | same |
| `RationalNumber` with denominator 0 | kept when both fit `u64` | refused, same function | refused | same |
| `ExUnits` | any `u64` | at most the largest `i64`, `core/Plutus/ExUnits.hs:217` | as the ledger | "execution units fit an i64" |
| `TransactionInput.index` | any `u64` | 16 bits, `core/BaseTypes.hs:925` `TxIx` | 16 bits; the field stays `u64` | "a transaction input holds a 16-bit index" |
| `Relay` port | 32 bits | 16 bits, `core/BaseTypes.hs:700` `Port` | `u16` | "a relay refuses ports, addresses and variants no node took" |
| `Relay` addresses | any length | shorter than 4 and 16 bytes refused, `binary/Decoding/DecCBOR.hs:245`; longer ones, see "Historical behaviour" | shorter refused | same |
| `Nonce` | `[0, hash]` and `[1]` are read | refused, `core/BaseTypes.hs:580` | refused | "a nonce is neutral or a hash" |

## Plutus data, metadata and native scripts

| Item | Pallas | Ledger | Here | Test |
|---|---|---|---|---|
| Order and equality of integers under tag 3 | compares the `n` of `-1 - n` with the absolute value of an integer in another form, so `3(h'00')` equals 0 | by value: `Data` holds an `Integer`, plutus `PlutusCore/Data.hs` | by value | "ordering", "big integers order by value whatever their form" |
| Order of `Metadatum` | integers, bytes, text, lists, maps; negative integers above the others; a map's length form counts | maps, lists, integers, bytes, text, each by value: `deriving Ord` in `core/Metadata.hs:60` | as the ledger | "metadata orders as the ledger's type does", "the metadata order of Rust Pallas differs only in ranks, map forms and negative integers" |
| Native script arrays | extra elements skipped | refused, `eras/allegra/impl/src/Cardano/Ledger/Allegra/Scripts.hs:246`, `binary/Decoding/Coders.hs` | refused | "native scripts read either form of their arrays and refuse extra elements" |
| Lists in `Metadatum` | always written definite | not re-encoded: the bytes are kept | keep their length form | "metadata agrees with Rust Pallas, which writes every list definite" |

## Byron

The node reads every Byron block, on any network, with the decoders of `cardano-ledger-byron` at
protocol version 1, so we take what they take. `byron.cddl` says less. Paths are relative to
`eras/byron/ledger/impl/src/Cardano/Chain/`; `binary/` is as above. Tests are in
`byron/rules_tests.blood`, and `byron/damage_tests.blood` accounts for every difference from Rust
Pallas over 8048 damaged values.

| Item | Pallas | Node | Test |
|---|---|---|---|
| Records | any length form; extra elements skipped | definite and exact, `binary/Decoding/Decoder.hs:1357` `enforceSize` | "records are definite and exact" |
| Lists: inputs, outputs, transactions, certificates, votes, leaders, shares | either form | indefinite, `Decoder.hs:550` `decodeListWith`, `binary/Decoding/Drop.hs` `dropList` | "transactions hold inputs and outputs in indefinite arrays", "votes and certificates are indefinite arrays" |
| Witness lists | either form | definite, `Decoder.hs:1126` `decodeVector` | "witnesses are a definite array of keys and signatures of fixed sizes" |
| Maps | either form, any order | definite and ascending, `Decoder.hs:722` `decodeMapSkel`; seed maps in any order, `Drop.hs` `dropMap` | "attributes are bytes under ascending one-byte keys", "an update proposal has no attributes and sorted systems" |
| Hashes and text | either form | definite, `Decoder.hs:354`, `:1551` | "strings are definite", "hashes have 32 bytes" |
| Inputs and outputs | may be empty | not empty, `Decoder.hs:541` `decodeNonEmptyList` | "transactions hold inputs and outputs in indefinite arrays" |
| `Attributes` | any item, skipped, written back as `{}` | a map of bytes under one-byte keys, `Common/Attributes.hs:213`; empty in main blocks, their headers and proposals, `:241` `dropEmptyAttributes` | "attributes are bytes under ascending one-byte keys", "the extra data of main blocks is empty" |
| Boundary blocks' attributes | lost when re-encoded | `{255: "Genesis"}` marks a chain that starts late, `Block/Boundary.hs:61`; order is free in the body, `:81` | "a boundary block keeps extra attributes in any order" |
| Address checksum | not checked | must match, `Common/CBOR.hs:125` `decodeCrcProtected` | "an address must match its checksum" |
| `TxOut.amount` | any `u64` | at most 45e15, `Common/Lovelace.hs:107` | "amounts stop at the lovelace there is" |
| `TxIn` index | 32 bits | 16 bits, `UTxO/Tx.hs:143` | "an input points at a 16-bit index inside tag 24" |
| Keys and signatures | any length | 64 bytes, redeem keys 32, `eras/byron/crypto/src/Cardano/Crypto/Signing/`; the length of an extended key in its shortest form, `VerificationKey.hs:97` | "witnesses are a definite array of keys and signatures of fixed sizes" |
| Sizes and durations of `BVerMod`, `TxSizeLinear` | `u64`, `i64` | integers of any size, `Update/ProtocolParametersUpdate.hs:35`, `Common/TxSizeLinear.hs`: here `BigInt` | "parameter updates hold naturals of any size, and portions up to one" |
| Portions | any `u64` | at most 1e15, `Common/LovelacePortion.hs:78` | same |
| Tag of a seed set | any, written back as 258 | any, `Drop.hs` `dropSet`: kept here | "seed sets keep any tag, and their lists have one form" |
| `EbbHead.protocol_magic` | `u32` | signed 32 bits, `Block/Header.hs:617` `dropInt32` | "a boundary block's protocol magic is signed" |
| Fields the node drops: leader ids, `extra_proof`, the boundary `body_proof`, seed hashes, three of the four `UpData` hashes | hashes | byte strings of any length, `Drop.hs:28` `dropBytes`: here `ByteVec` | "a boundary block keeps extra attributes in any order", "an update proposal has no attributes and sorted systems" |
| `TxIn.Other`, `Twit.Other`, `TxFeePol.Other` | bare bytes | refused; the CDDL has `encoded-cbor`, tag 24 over bytes, which is what we read | "forms only the CDDL has are read and kept" |

Read but refused by the node, because the CDDL and Pallas have them: the `Other` forms above,
`Twit.ScriptWitness` (`UTxO/TxWitness.hs:118`), `BlockSig.Signature` and `BlockSig.LwdlgSig`
(`Block/Header.hs:691`). A validator must refuse them.

Not checked here: what is inside an address (`pallas_addresses` reads it), and that the fee
coefficients round to a valid amount (`Common/TxSizeLinear.hs`).

## Historical behaviour

Decoders take what some version of the node took. What a validator has to ask, and the source:

- **Metadata strings** (HISTORY.md H-26): at most 64 bytes from Allegra on, any length in Shelley,
  `core/Metadata.hs:155`. Ask `Metadatum.sizes_are_limited` when
  `pallas.quirks.metadatum_size_is_limited`.
- **Plutus data** (H-29): byte strings and chunks above 64 bytes, and a big integer's tag in more than
  one byte, are refused in every era with Plutus: plutus `PlutusCore/Data.hs` `decodeBoundedBytes`, and
  `TypeInteger` in cborg's `Codec/CBOR/Read.hs`. Pallas takes both, and so does the decoder here, for
  values that never were on chain. Ask `plutus_data_is_bounded` with the raw bytes; it holds for the 192
  datums and redeemers in `../test_data`.
- **Native scripts**: time locks came with Allegra (`uses_time_locks`), guards with Dijkstra
  (`uses_guards`, `eras/dijkstra/impl/src/Cardano/Ledger/Dijkstra/Scripts.hs:298`). Rust has one type
  for Alonzo to Conway and another for Dijkstra; here one type reads all eras.
- **Relay addresses** (H-27): bytes after an IPv4 or IPv6 address were ignored before Conway until the
  node of April 2026 refused them in every era. Ask `Relay.addresses_are_exact`.
- **URLs and DNS names** (H-27): 64 bytes before Conway, 128 from it. Not checked.
- **Byron**: today's node replays all of it with one set of decoders, so there is nothing to gate.

## Lenient like Pallas

- URLs, DNS names and byte strings are read in either length form. The ledger refused the indefinite
  one until 1.9.0 of `cardano-ledger-binary`, read it from protocol version 12 in 1.9.0 and 1.10.0,
  and refuses it again in 1.10.2.0 (its `CHANGELOG.md`). Transactions written that way are on a
  public testnet: `../test_data/dijkstra-indef-bytes1.tx`.
- The sizes of URLs, DNS names, pool metadata hashes and VRF results are not checked.

## API differences forced by Blood

- `PlutusScript<const VERSION>` is `PlutusScript<V>`, with the version as a type: `PlutusV1` to `PlutusV4`.
- `ProtocolVersion` is a struct with its own codec, not a pair with a `decode_with` module.
- `Nonce` is an enum. Rust has a variant tag beside an optional hash, which can disagree.
- Copy deep values with `deep_clone`: `.clone()` cannot be replaced, and recurses.
- `ToCanonicalJson` has only `to_json_string`; parse the text for a `std.json.Value`. `PlutusData` and
  `NativeScript` show as that JSON, `Metadatum` in CBOR diagnostic notation. The JSON of a Dijkstra
  guard is ours: Pallas has none.
- `Constr::constr_index` panics in Rust on a tag that means nothing; `constructor_value` gives `.None`.
- `VrfCert` names its fields `output` and `proof`.
- Serde impls are not ported.
- Byron: tuples are structs with named fields (`SlotId`, `BVer`, `TxProof`, `SscComm`, ...), lists are
  plain `Vec`s since each has one form, `ZeroOrOneArray<T>` is `Option<T>`, `[u64]` difficulties are
  `u64`, and attributes that must be empty are checked and not kept.
- Byron: `BlockBody.ssc_payload`, `dlg_payload` and `upd_payload` are `KeepRaw`, because the header
  proofs are hashes of their bytes.
