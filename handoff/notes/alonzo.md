# Handoff: alonzo (Shelley to Babbage types, package `pallas_primitives`)

Code: `blood/pkg/primitives/{alonzo,babbage}/`. Branch `wip/alonzo`, on top of byron's `a66f18d`, which was not in `blood-rewrite` when this was written: land that first.

## State
- Code and tests end at `4024a87`; a `wip:` oracle commit and this file follow.
- `blood check` (workspace): ok on the code of `4024a87`.
- This branch's own tests: 5 picked, 5 passed. All of `pkg/primitives`: not run to the end.
- Those tests round-trip byte for byte, with block body hash and auxiliary data hashes checked: 28 + 11 fixture blocks, 6 mainnet update blocks, 1131 mainnet transactions (ids checked too), 67 ledger golden items.

## Ready to land
Up to `4024a87` compiles and its tests pass, but the porting table and negative tests are missing, so it is not "done".

## Broken or half done
- `blood/oracle/primitives_eras/`: does not compile. `src/main.rs:58`: wrap in a closure and unwrap the `KeepRaw`. `src/random.rs:339`: bind the closures with `let` before the `vec!`. Never run. `collect.py` works.
- Missing: fixture `.tx`, `alonzo26.header` and `babbage1.fr` tests; damage, random, truncation, hostile and per-type tests; VRF output test; `PORTING-alonzo-babbage.md`; `DEVIATIONS.md` entries.

## Next steps
1. Fix and run the oracle: `cargo run --release -- ../../pkg/primitives/vectors`.
2. Compare in Blood. Encode afresh with raw bytes cleared, after imitating Rust: its `BTreeMap`s sort, keep the last repeat and write definite maps; metadata arrays become definite. Explain each difference by reason, as `byron/damage_tests.blood` does.
3. Add the missing tests. Port the alonzo and babbage cases of `pallas-primitives/tests/stable_codec.rs` and `a_datum_option_reads_either_length_form`. Round-trip `test_data/{01285,01836,02019}.chunk`: 1782 preprod Babbage blocks.
4. Write the two documents. Code comments already point to the first for the era of each field.

## Decisions and why
- Block parts, `plutus_data` and `redeemer` are `KeepRaw` as a whole: the body hash and script data hash cover their bytes. Hence `alonzo9`, `alonzo21` and `babbage9` round-trip, which Rust's tests omit.
- Added over Pallas: `min_utxo_value` (update key 15, Shelley to Mary), V2 cost models in Alonzo updates, `Tx.has_flag` (three-element transactions), Babbage auxiliary data with V2 scripts, u64 `minfee_a/b`.
- Stricter, as the ledger: key, signature and proof sizes; asset names up to 32 bytes; the compact-form limit (`44 * assets + 28 * policies <= 65535`); index ranges and witness count in blocks; 28-byte genesis hashes; output maps headed `0xbb`.
- `NoScripts`: the ledger accepts an empty list under a Plutus version the era lacks.
- `PostAlonzoAuxiliaryData` does not write tag 259; `AuxiliaryData` does.

## For Conway
Reuse from `alonzo`: `Multiasset<A>` (with `PositiveCoin`, `NonZeroInt`), `TransactionOutput` (legacy), `VKeyWitness`, `BootstrapWitness`, `sized_bytes`, `vrf_cert`, `next_flag`, `check_witness_count`, `check_transaction_index`. From `babbage`: `Header`, `OperationalCert`, `DatumOption`, `check_map_head`. Define anew: `Value`, `ScriptRef`, outputs, witness set, `RedeemerTag`, block.

## Traps
- Trait method names are global to dot calls: a trait method `is_zero` here broke `pallas.bls12_381`. Run the workspace check, not only the package's.
- Tests in these folders use namespace `pallas.primitives` to reach its private helpers.
- The coordinator says `Decoder.skip` will soon refuse a break: use the cursors or `take_break`. Never derive `Eq`, `Ord`, `Hash` or `Show` on recursive types.
- Ledger facts per era: Shelley requires body key 3, has two-element outputs and no keys above 7; Allegra adds 8, Mary 9, Alonzo 11 to 15. Update keys 12 and 13 end with Alonzo, 15 with Mary; 17 and up start with Alonzo.
- Preprod Alonzo blocks sampled at four points held no transactions.

## Unverified
- Allegra's decoder also takes `9: null` in a body (its mint type is `()`); we refuse it. Not known on chain.
- No failed transaction (`success` false) from a chain is in the vectors; none was found in the samples.
- The ledger uses 16 bits for some update fields kept at 32 here; MIR amounts beyond an `i64` are refused, the ledger's rules should too.
- Block hashes and ids against Rust Pallas: not compared yet, only against the chain.
