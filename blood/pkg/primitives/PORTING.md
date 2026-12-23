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
| `Metadatum` | ported, `metadatum.blood` |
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
| `ToCanonicalJson` | ported, `json.blood`; `to_json` is replaced by parsing `to_json_string` |

## `src/flat_enum.rs`

| Rust | State |
|---|---|
| `decode_flat_enum!` | replaced by `pallas.codec.ArrayFields` and a `match` |
| `assert_reads_either_length_form`, `decode_all` | ported to the tests: `check_either_length_form` |
| test `a_credential_reads_either_length_form` | "a credential reads either length form" |
| test `a_credential_with_extra_elements_reads_to_the_end_of_its_array` | reversed, as the ledger refuses it: same test |
| test `a_credential_without_its_hash_or_with_an_unknown_index_is_refused` | "a credential without its hash or with an unknown index is refused" |

## `src/byron/model.rs`

All in `byron/`: `wire.blood`, `tx.blood`, `ssc.blood`, `update.blood`, `block.blood`.

| Rust | State |
|---|---|
| `Blake2b256`, `TxId`, `BlockId`, `UpdId`, `ByronHash` | `pallas.crypto.Hash32` |
| `Blake2b224`, `AddressId`, `StakeholderId` | `ByteVec`: the node drops these fields without checking their size |
| `PubKey`, `Signature`, `VssPubKey`, `VssSec`, `VssDec` | `ByteVec` |
| `EpochId` | `u64` |
| `SlotId`, `Address`, `TxOut`, `TxIn`, `Tx`, `Twit`, `Ssc`, `SscProof`, `Dlg`, `Lwdlg`, `TxFeePol`, `BVerMod`, `UpProp`, `UpVote`, `Up`, `BlockSig`, `BlockCons`, `BlockHeadEx`, `BlockProof`, `BlockHead`, `TxPayload`, `BlockBody`, `EbbCons`, `EbbHead`, `Block`, `EbBlock` | ported |
| `UpProp.from` | ported as `from_key`: `from` is a keyword |
| `Attributes` | replaced: keeps its entries |
| `(TxId, u32)` in `TxIn` | `OutputRef` |
| `(PubKey, Signature)` in `Twit` | `KeySignature`, `RedeemSignature` |
| `ValidatorScript`, `RedeemerScript` | `Script`, in `ScriptPair` |
| `TxProof`, `BVer`, `UpData`, `SscComm`, `SscCert`, `VssProof` | ported as structs; `Commitment` is the middle of `SscComm` |
| `VssEnc` | `Shares` |
| `SscComms`, `SscCerts` | `SscSet<SscComm>`, `SscSet<SscCert>` |
| `SscOpens`, `SscShares` | `SscMap<ByteVec, ByteVec>`, `SscMap<ByteVec, SscMap<ByteVec, Shares>>` |
| `DlgSig`, `LwdlgSig` | the payloads of `BlockSig.DlgSig` and `.LwdlgSig` |
| `(String, u32)` | `SoftwareVersion` |
| `Difficulty` | `u64` |
| `Witnesses` | ported as a struct |
| `MintedTxPayload`, `MintedBlockBody`, `MintedBlock`, `MintedEbBlock` | not ported: deprecated aliases |

| Rust test | Here |
|---|---|
| `boundary_block_isomorphic_decoding_encoding` | "boundary block isomorphic decoding encoding" |
| `main_block_isomorphic_decoding_encoding` | "main block isomorphic decoding encoding" |
| `header_isomorphic_decoding_encoding` | "header isomorphic decoding encoding" |
| `byron_transaction_hash_works` (`pallas-traverse/src/hashes.rs`) | "block hashes and transaction ids match Rust Pallas" |

## `src/plutus_data.rs`

| Rust | State |
|---|---|
| `PlutusData`, `Constr`, `BigInt`, `BoundedBytes` | ported, `plutus_data.blood`, `big_int.blood` |
| `into_constr`, `into_map`, `into_array`, `into_bigint`, `into_bounded_bytes` | ported |
| `Constr::constr_index` | replaced by `constructor_value`, which is `Constr::constructor_value` of `alonzo/json.rs` |
| `Clone` | `deep_clone` |
| `Drop` of the builder | not needed: Blood frees nested values without recursion |

Blood has no way to run a test on a small stack, so the tests below that Rust runs on 128 KiB run on the
default one.

| Rust test | Here |
|---|---|
| `cbor_roundtrip`, `clone_preserves_value_and_encoding`, `equals_list_irrespective_of_encoding` | "copies keep value and encoding, and length forms do not count in equality" |
| `json_string_matches_json_value` | "the canonical JSON agrees with Rust Pallas" |
| `tag_102_definite_pair`, `tag_102_indefinite_pair`, `tag_102_indefinite_pair_followed_by_a_sibling`, `tag_102_constr_on_its_own` | same names |
| `tag_102_indefinite_pair_without_a_break`, `tag_102_indefinite_list_of_three`, `tag_102_definite_list_of_other_lengths` | "tag 102 pairs hold exactly two elements" |
| `ordering` | "ordering", with the tag 3 cases by value |
| `decodes_deep_nesting_on_a_small_stack`, `clones_and_encodes_deep_nesting_on_a_small_stack`, `compares_deep_nesting_on_a_small_stack` | "deep Plutus data" |
| `rejects_malformed_deep_nesting_and_cleans_up_on_a_small_stack` | "malformed deep Plutus data is refused" |
| `preserves_container_encodings_and_rejects_dangling_keys` | "container encodings are preserved and dangling keys refused" |

## `src/metadatum.rs`

| Rust | State |
|---|---|
| `into_bytes`, `into_text`, `into_array`, `into_map` | ported |
| `Clone` | `deep_clone` |

| Rust test | Here |
|---|---|
| `decodes_deep_nesting_on_a_small_stack`, `encodes_deep_nesting_on_a_small_stack`, `clones_deep_nesting_on_a_small_stack`, `compares_deep_nesting_on_a_small_stack` | "deep metadata" |
| `rejects_malformed_deep_nesting_and_cleans_up_on_a_small_stack` | "malformed deep metadata is refused" |
| `walks_keys_and_values_in_order` | "metadata walks keys and values in order" |
| `orders_like_the_derived_ord_did` | changed to the ledger's order: "metadata orders as the ledger's type does" |
| `round_trips_leaves_and_containers` | "metadata round-trips leaves and containers" |
| `indefinite_arrays_encode_as_definite` | reversed, to keep the wire form: same test |
| `decodes_strings_in_either_length_form` | "metadata strings decode in either length form" |
| `rejects_dangling_keys_and_foreign_types` | "metadata refuses dangling keys and foreign types" |

## `src/native_script.rs` and the `native_script.rs` of Alonzo and Dijkstra

| Rust | State |
|---|---|
| trait `NativeScript`, `impl_native_script!` | not needed: one type, `native_script.blood`, has the variants of every era |
| `alonzo::NativeScript`, `dijkstra::NativeScript` | `pallas.primitives.NativeScript` |

| Rust test (both eras) | Here |
|---|---|
| `round_trips_through_cbor` | "native scripts agree with Rust Pallas, or are refused for a rule of the ledger" |
| `matches_ledger_cddl_wire_format`, `shares_alonzo_wire_format_for_common_variants` | "native scripts match the ledger's wire format" |
| `deep_script_lifecycle_on_small_stack` | "deep native scripts" |
| `malformed_deep_script_cleans_up_completed_children` | "malformed deep native scripts are refused" |
| `preserves_permissive_array_decoding` | "native scripts read either form of their arrays and refuse extra elements": two cases reversed |
| `n_of_k_threshold_is_signed` | "n of k threshold is signed" |
| `malformed_arrays_are_rejected_without_reserving_claimed_length`, `malformed_arrays_are_rejected` | "malformed native scripts are refused" |
| `equality_checks_variant_payload_order_and_arity` | "native script equality checks variant, payload, order and number of children" |

## `src/alonzo/json.rs`

| Rust | State |
|---|---|
| `ToCanonicalJson` for `PlutusData` and `NativeScript` | ported, `json.blood` |

| Rust test | Here |
|---|---|
| `test_datums_serialize_as_expected` | "datums serialize as expected" |
| `test_native_scripts_serialize_as_expected` | "native scripts serialize as expected" |
| `native_script_json_preserves_mixed_shape_trees` | "native script JSON agrees with Rust Pallas" |
| `plutus_data_json_preserves_mixed_shapes` | "plutus data json preserves mixed shapes" |
| `plutus_data_json_string_handles_deeply_nested_data_on_a_small_stack`, `native_script_json_string_handles_deeply_nested_scripts_on_a_small_stack` | "deep Plutus data", "deep native scripts" |
| the two for `to_json` | not needed without `to_json` |

## `tests/`

| Rust test | Here |
|---|---|
| `decode_depth_cap.rs`, all four | `check_deep`, in "deep metadata", "deep Plutus data" and "deep native scripts" |
| `deep_drop.rs`: `deep_trees_decode_and_clone_on_a_small_stack` | the same three tests |
| `deep_drop.rs`: `consuming_accessors_preserve_payloads_and_mismatched_values` | "consuming accessors give the payload or the value back", "consuming metadata accessors give the payload or the value back" |
| `stable_codec.rs`: credentials, relays, rationals, native scripts | the tests of each type; extra elements are refused instead of skipped |
| `stable_codec.rs`: the other types | with their eras |

## Later eras

`src/alonzo/model.rs`, `src/babbage/`, `src/conway/` and `src/dijkstra/` are ported apart, each in its own
folder.
