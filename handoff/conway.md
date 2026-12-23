# Handoff: conway (Conway and Dijkstra primitives)

## State
- Code: the commit before this one, on `wip/conway`. `blood check pkg/primitives` passes. Workspace check: not run.
- Tests: not run, and none written for `conway/`. No Conway byte has been decoded by this code.
- `dijkstra/` is not started.

## Ready to land
None.

## Broken or half done
`blood/pkg/primitives/conway/`, all compiling, all untested:
- `governance`, `parameters`, `certificate`, `output`, `witness`, `block`: every type of `conway/model.rs`.
- `script_data`: `LanguageViews`, `ScriptData.build_for`, `hash`.
- Missing: tests, `PORTING-conway-dijkstra.md`, DEVIATIONS entries, README alias rows, differential runs.

## Next steps
1. Fix the base. The branch sits on `wip/alonzo` e9b8ae7 plus copies of three commits already in `blood-rewrite`. Once byron and alonzo have landed, cherry-pick only this branch's two commits onto `blood-rewrite`.
2. Copy the shape of `babbage/block_tests.blood`: round-trip `conway1` to `4` and `conway-v11.block`, `body_hash` against the header, auxiliary data hashes, all `conway*.tx`, `hydra-init.tx`, `datum-only.tx`.
3. Port `test_script_data_hash` (five transactions; cost models are in `conway/script_data.rs`).
4. Port the other tests in `conway/model.rs`, and the Conway cases of `tests/stable_codec.rs`. Extra array elements and missing optional anchors are refused here: reverse those expectations.
5. `chain.py` samples at PV 9, 10 and 11, about ten blocks each, governance included. Commit slot and hash with the bytes. Compare script data hashes with the cost models then in force (V3 went from 251 to 297 values at mainnet epoch 526).
6. Negative tests, then mutated inputs against Rust through `blood/oracle/primitives`.
7. Dijkstra: model, tests, and the citation test over `defs.cddl`.

## Decisions and why
- Sets are `Set`/`NonEmptySet`, maps `KeyValuePairs`: wire form, order and repeats survive.
- `CostModels` keeps its pairs. Rust drops unknown languages when encoding. Dijkstra can reuse it (language 3 is V4).
- `AuxiliaryData` is Conway's own type; Pallas uses Alonzo's, which drops V2 and V3 scripts.
- Parameter widths and `action_index: u16` follow the ledger; Pallas has `u64` and `u32`.
- `ScriptData` holds raw bytes. Rust re-encodes redeemers, which reorders a map.
- `Redeemers.budgets` keeps the last of repeated keys (H-24).
- `NativeScript` is one type for all eras and already has the Dijkstra guard, so `dijkstra/native_script.rs` needs only tests.
- Idea, not built: a function naming the first Conway decoder rule a body or witness set breaks (empties, repeats, zeros, ratios above 1, URLs over 128 bytes).

## Ledger facts
Ledger at 03f4706.
- All of Conway is decoded at version 9, Dijkstra at 12. Gates at 10 or 11 never fire on a block (H-02).
- Body fields 4, 5, 9, 13, 14, 18, 19, 20 must not be empty, each voter needs a vote, donation must not be 0 (`Conway/TxBody.hs`, `Governance/Procedures.hs`).
- Script data: no redeemers hash as `a0` from Conway, `80` before (`Alonzo/TxWits.hs:160`); an empty datum list adds no bytes; a language without a model is null; V1 is double-wrapped, indefinite and last.
- Certificates and proposals are ordered sets compared by value. Our `Eq` keeps 2/4 and 1/2 apart, and neither type has `Ord`, so `has_duplicates` does not work on them yet.
- Dijkstra: Pallas vendors `dijkstra.cddl` at 1587f21a. At 03f4706 it differs: header field 9 is `[highest major, software tag]`, BLS key sizes 192 and 96 (were 96 and 48), parameter keys 49 to 56, `eb_references` renamed and bounded. Follow Pallas and record this.
- Dijkstra guards: the first element decides whether all are credentials or key hashes.

## Traps
- `conway5.block` has a Conway body under a 12-field header, so `conway.Block` should refuse it. Read its header with the Dijkstra type and the rest by hand.
- `conway8.block` needs `Decoder.with_long_hashes`.
- `.cmp` on a tuple expression is refused; compare field by field. Clone a view with `.to_owned()`.
- A single-field struct derives a one-element array, so `CostModels` has a hand-written codec.
- `priv fn` does not cross namespaces: each era has its own `put`.
- The ledger clone is shallow; use its CHANGELOGs for history.

## Unverified
- That `conway1` to `4`, from early test networks, fit the narrow widths and the strict header.
- That the datum hash bytes include tag 258 (read in the source, not tested on chain data).
- `MapFields` detects repeated keys only below 64; Dijkstra's highest is 48.
