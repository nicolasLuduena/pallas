# Where each Rust item went

"Ported" keeps the name. Tests are quoted by their name here. Paths are under `pallas-primitives/`.

## `src/lib.rs`

| Rust | State |
|---|---|
| type aliases (`AddrKeyhash` to `VrfKeyhash`) | replaced: the README lists the type each one stands for |
| `ExUnits`, `ExUnitPrices`, `NetworkId`, `PoolMetadata`, `Relay`, `StakeCredential`, `TransactionInput`, `VrfCert` | ported, `framework.blood` |
| `NetworkId` to and from `u8` | ported: `to_u8`, `from_u8` |
| `Nonce`, `NonceVariant` | replaced by one enum, `Nonce` |
| `PlutusScript<const VERSION>` | replaced by `PlutusScript<V>` |
| `protocol_version::{decode, decode_option}` | replaced by the codecs of `ProtocolVersion` and `Option<ProtocolVersion>` |
| `RationalNumber`, `decode_integer`, `reduce` | ported, `rational.blood` |
| `Metadatum` | missing: waits for `pallas.codec`'s tree traversal |
| re-exports of `pallas-codec`, `pallas-crypto` | not needed: Blood names them by path |
| features `relaxed`, `unstable`, `json` | none: `relaxed` only pads or cuts hashes, which would misreport them |
| serde impls | not ported |

| Rust test | Here |
|---|---|
| `pool_metadata_url_decodes_in_either_length_form` | "pool metadata url decodes in either length form" |
| `relay_strings_decode_in_either_length_form` | "relay strings decode in either length form" |
| `rationals_decode_as_the_ledger_reads_them` | "a rational reads as the ledger reads it", "a rational refuses what the ledger refuses", "a rational encodes the value kept as a definite pair" |
| `large_rationals_reduce_in_bounded_work` | "large rationals reduce in bounded work" |
| `a_rational_reads_its_denominator_past_the_end_of_a_short_definite_array` | reversed: "a rational refuses what the ledger refuses" |
| `a_version_of_two_numbers_decodes_in_either_length_form` | "a protocol version decodes in either length form" |

## `src/framework.rs`

| Rust | State |
|---|---|
| `Fragment`, `Error` | replaced: every type has `pallas.codec.Cbor`; call `pallas.codec.to_vec` and `decode` |
| `ToCanonicalJson` | missing: comes with `PlutusData` |

## `src/flat_enum.rs`

| Rust | State |
|---|---|
| `decode_flat_enum!` | replaced by `pallas.codec.ArrayFields` and a `match` |
| `assert_reads_either_length_form`, `decode_all` | ported to the tests: `check_either_length_form` |
| test `a_credential_reads_either_length_form` | "a credential reads either length form" |
| test `a_credential_with_extra_elements_reads_to_the_end_of_its_array` | reversed, as the ledger refuses it: same test |
| test `a_credential_without_its_hash_or_with_an_unknown_index_is_refused` | "a credential without its hash or with an unknown index is refused" |

## Not started

`src/plutus_data.rs`, `src/metadatum.rs`, `src/native_script.rs`, `src/byron/`,
`tests/decode_depth_cap.rs`, `tests/deep_drop.rs`, and the later eras.
