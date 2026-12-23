# uplc: `pallas_uplc` (`blood/pkg/uplc`, `blood/oracle/uplc`), branch `wip/uplc`

A full Untyped Plutus Core engine in Blood, following the Haskell and replacing `amaru-uplc` 0.1.0.
Read `blood/pkg/uplc/README.md` first, then `DEVIATIONS.md` and `PORTING.md` beside it.

## State
- Code commit `4008b62`, seven commits on top of `84bec1b`. **Nothing has ever landed.**
- `blood check pkg/uplc`: ok. `blood test pkg/uplc`: 65 picked, 65 passed (59 executed, 6 cached), 0 failed, skipped or refused.
  Not run on this commit: check and tests of the whole workspace. Lint leaves 4 advices, no warning.
- Conformance, all 1102 cases, from that run. A budget exists only for cases that succeed.

| Category | Cases | Result right | Budgets | Budget right | Also from `.flat` |
|---|---|---|---|---|---|
| builtin/interleaving | 18 | 18 | 10 | 10 | 18/18 |
| builtin/parser | 102 | 102 | 44 | 44 | none exist |
| builtin/semantics | 888 | 888 | 687 | 687 | 888/888 |
| example | 17 | 17 | 15 | 15 | 17/17 |
| term | 77 | 77 | 40 | 40 | 76/76 |
| All | 1102 | 1102 | 796 | 796 | 999/999 |

Failing or unsupported cases: none. All 106 builtins are implemented.
- BLS12-381, secp256k1, Ed25519, keccak_256 and ripemd_160 are wired to our packages and covered by the suite.

## Ready to land
All commits, as one piece. `blood-rewrite` has moved to `274df40`: rebase, then run `land.sh`.

## Broken or half done
Nothing known to be broken.

## Next steps
1. Rebase, run the whole suite, land.
2. Mutation testing: none done. Start with `runtime.blood`, `cost.blood`, `machine.blood`, `flat.blood`, `value.blood`.
3. Run real transactions once the validation package builds script contexts: `Context.new` with the chain's parameters of
   that epoch, then `Program.run_script`. A declared budget is an upper bound, not the cost.
4. Add chain scripts for version 5 and for V3 at version 9 (`oracle/uplc/fetch_scripts.py`); the sampled blocks had none.
5. Compare mainnet's version 11 cost models with `vectors/chain-cost-models.tsv`, which is preprod's.

## Decisions and why
- Terms, values and environments are indices into append-only tables: no recursion, not even when freeing; O(1) copies.
- Every entry point takes language and protocol version. Gates come from `pallas.quirks`, never inline.
- Limits on arguments (H-39) apply from version 11 only, although today's Haskell applies most of them always. I
  confirmed that in plutus tags 1.45.0.0 (none) and 1.63.0.0 (variants D and E).
- `Context.with_shipped_costs` is for tests. The chain prices four `Value` builtins lower (H-3B, added to `HISTORY.md`).
- `data` is measured before it is walked, and the walk stops at what the budget pays for: shared data can be
  exponentially larger than it is in memory.
- Differential tests pin the count of each explained disagreement with amaru, so a new one fails.

## Traps
- The conformance suite covers version 12 semantics only, and never runs `serialiseData`.
- `serialiseData` writes non-empty lists with indefinite length.
- A script's bytes are a CBOR byte string holding flat. Junk after it is allowed for V1 and V2, junk inside never.
- Printing a huge integer in decimal is slow in tests; compare without printing.
- Blood: `match try f(x) {` needs a binding first; string elements move out of tuples and arrays, so clone; `priv fn
  Type.method` is local to its file.
- Blockfrost sometimes answers 404 once for a block that exists. Ask again.

## Unverified
- Whether any transaction on chain depended on the version 11 limits or on the four repriced builtins.
- Unlifting before Vasil checked arguments one at a time. We always check them together, as today's Haskell does.
- Larger differential runs (45,150 programs, 60,000 damaged ones) had no unexplained difference, but the second ran
  before the version 11 limits were gated. Commands are in the README.
- `oracle/uplc/fetch_scripts.py` needs `chain.py`, which is not in git.
