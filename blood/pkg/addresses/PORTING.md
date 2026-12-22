# pallas-addresses, item by item

"ported" keeps the name in Blood style. Conversions `From` and `TryFrom` become constructors.

## `src/lib.rs`

| Rust | Status |
|---|---|
| `Error` | ported. `BadBase58` and `BadHex` keep their names; `VarUintError` is `VarUint`; `UnknownNetworkHrp`, `InvalidPointerData` and `InvalidHashSize` cannot occur and are gone; `TrailingBytes` is new. `Display` texts replaced by `Show` |
| `PaymentKeyHash`, `StakeKeyHash`, `ScriptHash` | replaced: `pallas.crypto.Hash28` |
| `Slot`, `TxIdx`, `CertIdx` | replaced: `u32`, `u16`, `u16`, the ledger's widths |
| `Pointer`: `new`, `parse`, `parse_strict`, `to_vec` | ported |
| `Pointer`: `slot`, `tx_idx`, `cert_idx` | replaced: fields |
| `PointerStrictError` | replaced: `Error.VarUint`, `Error.TrailingBytes` |
| `ShelleyPaymentPart`: `as_hash`, `to_vec`, `to_hex`, `to_bech32`, `is_script` | ported |
| `ShelleyPaymentPart`: `key_hash`, `script_hash` | replaced: variants `.Key(h)`, `.Script(h)` |
| `ShelleyDelegationPart`: `from_pointer`, `as_hash`, `to_vec`, `to_hex`, `to_bech32`, `is_script` | ported |
| `ShelleyDelegationPart`: `key_hash`, `script_hash` | replaced: variants |
| `StakePayload`: `is_script`, `as_hash` | ported |
| `StakePayload`: `AsRef<[u8]>` | replaced: `as_hash().bytes` |
| `Network`: `is_mainnet`, `value` | ported |
| `Network::Other`, `From<u8>` | replaced: `Network.from_id`, `.None` past 1; the ledger has two networks |
| `ShelleyAddress`: `new`, `typeid`, `to_header`, `hrp`, `to_vec`, `to_hex`, `to_bech32`, `has_script` | ported |
| `ShelleyAddress`: `network`, `payment`, `delegation` | replaced: fields |
| `StakeAddress`: `new`, `typeid`, `to_header`, `hrp`, `to_vec`, `to_hex`, `to_bech32`, `is_script` | ported |
| `StakeAddress`: `network`, `payload` | replaced: fields |
| `TryFrom<ShelleyAddress> for StakeAddress` | replaced: `StakeAddress.from_shelley` |
| `Address`: `to_bech32`, `from_bech32`, `from_bytes`, `from_hex`, `network`, `typeid`, `hrp`, `has_script`, `is_enterprise`, `to_vec`, `to_hex` | ported |
| `Display for Address` | ported: `std.Show` |
| `FromStr for Address` | ported: `Address.from_str` |
| `TryFrom<&[u8]> for Address` | replaced: `Address.from_bytes` |
| `From<ByronAddress>`, `From<ShelleyAddress>`, `From<StakeAddress>` for `Address` | replaced: variants |
| private `encode_bech32`, `decode_bech32`, `parse_network`, `parse_type_*`, `slice_to_hash` | replaced: `pallas.bech32` and one reader, `payment_address` |

New: `Address.from_output`, `OutputAddress`, `StakeAddress.from_bytes`.

| Rust test | Status |
|---|---|
| `roundtrip_bech32`, `roundtrip_string`, `typeid_matches`, `network_matches`, `payload_matches`, `construct_from_parts`, `test_shelley_into_stake`, `pointer_parse_accepts_noncanonical_varuint_encoding`, `pointer_parse_strict_rejects_noncanonical_varuint_encoding`, `pointer_parse_strict_accepts_canonical_encoding`, `pointer_parse_strict_rejects_trailing_bytes` | ported, same names and vectors |
| `test_minted_invalid_pointed_address`, `test_minted_extra_bytes_base_address` | ported, and extended to every version |

## `src/varuint.rs`

| Rust | Status |
|---|---|
| `Error`, `StrictError` | replaced: one `Error` |
| `read` | ported with the ledger's wrap-around, see `DEVIATIONS.md` |
| `read_strict`, `write` | ported |
| tests `read_accepts_noncanonical_zero_for_compatibility`, `read_strict_rejects_noncanonical_zero`, `read_strict_accepts_canonical_zero`, `read_strict_rejects_overflow` | ported, same names |

New: `read_u32`, `read_u16`, the bounded readers of protocol version 9.

## `src/byron.rs`

| Rust | Status |
|---|---|
| `Blake2b224`, `AddressId`, `StakeholderId` | replaced: `pallas.crypto.Hash28` |
| `AddrDistr` with its codec | ported |
| `AddrType` with its codec | ported without `Script` and `Other`, which the ledger refuses |
| `AddrAttrProperty` with its codec | ported: `DerivationPath`, `NetworkTag`; `AddrDistr` is `Unknown` with key 0. The codec is `AddrAttrs`'s, since the ledger's is |
| `SpendingData` with its codec | ported without `Script` |
| `AddrAttrs` | ported as a type of its own, ordered as the ledger demands |
| `AddressPayload` with its codec, `hash_address_id`, `new`, `new_redeem` | ported; `new_redeem` takes the magic as `u32` |
| `From<AddressPayload> for ByronAddress` | replaced: `ByronAddress.from_decoded` |
| `ByronAddress` with its codec, `new`, `from_decoded`, `from_bytes`, `from_base58`, `typeid`, `to_vec`, `to_base58`, `to_hex`, `decode` | ported |
| crates `base58`, `crc` | replaced: `pallas.addresses.base58`, `std.hash.crc32` |
| tests `roundtrip_base58`, `roundtrip_cbor`, `payload_crc_matches` | ported, same names and vectors |

New: `ByronAddress.network`, `AddressPayload.from_bytes`, `AddrAttrs.derivation_path`,
`AddrAttrs.network_tag`.

Nothing is missing.
