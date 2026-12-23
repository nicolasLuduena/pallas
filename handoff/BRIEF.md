# Brief for every porting agent

Goal: a pure-Blood port of Pallas v1.5.2. The user owns the fork; it is one long branch, `blood-rewrite`.
Correctness against the Cardano ledger matters more than speed or line count.

Read first: `blood/AGENTS.md` in your worktree (the porting rules), the `blood` skill at
`$PALLAS_ROOT/refs/blood/skills/blood/` (SKILL.md, references/language.md, references/traps.md), and
`blood/pkg/codec/core.blood` + `blood/pkg/crypto/hash.blood` (the shared interfaces).

## Where things are
- Your worktree: `$PALLAS_ROOT/wt/<your-name>`, branch `wip/<your-name>`. Rust source is in it (`pallas-*/`), the port goes in `blood/`. Work ONLY there. Never touch another worktree or `$PALLAS_ROOT/pallas`.
- `$PALLAS_ROOT/refs/`: `cardano-ledger`, `plutus`, `ouroboros-network`, `cardano-base`, `CIPs`, `spec` (UTxO RPC), `blood` (compiler, std, pkg sources), `crates/amaru-uplc-0.1.0`.
- ``blood` must be on PATH`; run `blood` from `<worktree>/blood`. Find std functions with `blood map --sig 'std.text.*'`.
- Rust oracle: cargo works. Put throwaway projects in `$PALLAS_ROOT/scratch/<your-name>/`, path-depend on the `pallas-*` crates in your worktree, and `export CARGO_TARGET_DIR=$PALLAS_ROOT/scratch/target`. Agents share the machine: keep builds modest (`cargo build -j2`). Commit generated vectors under `blood/pkg/<pkg>/vectors/` and the generator source under `blood/oracle/<pkg>/`.

## Blood facts learned already
- No const generics: write concrete sized types. No structs holding closures. No `/* */`.
- `match try f(x) { .. }` parses the brace as a closure: bind `let r = try f(x)` first.
- `e => fail wrap(e)` works in `catch`. In traits write `-> Self from {} fails { E }`.
- `priv fn` is shared across files of the same package and namespace, but `priv fn Type.method` is file-local.
- Integer overflow traps by default: hostile input must never reach an unchecked `+`, `*`, `-` or index. Use `checked_*` or a guard.
- Do not define a second top-level name in a namespace another agent owns.

## Landing
Commit on your branch in small working steps with conventional messages (`feat(blood/codec): ...`). Then run
`$PALLAS_ROOT/pallas/handoff/tools/land.sh` from the worktree: it rebases on `blood-rewrite`, runs check and all tests, and moves the local
branch. Land each usable piece early, since others build on it; to pick up others' work, `git rebase blood-rewrite`.
Only `blood/` may change. Never use `git stash`. Never force-move `blood-rewrite`, and NEVER push: the lead pushes.
Never weaken or delete someone else's test to land; if their code is wrong, fix it with a test and say so in your report.
Do not spawn subagents.

## Done means
The assigned files are ported with their Rust tests, tests pass, `blood check` is clean, and it is landed. If you run out of
road, land what works and list exactly what is missing.

## Report (under 250 words)
What landed; test counts; anything NOT done or not verified, stated plainly; ledger/Pallas disagreements found with sources;
interface notes the next agents need; Blood compiler bugs hit. Do not claim a check you did not run.

## No cut corners (from the user, explicitly)
- Port every item and every Rust test in your scope. Keep `blood/pkg/<pkg>/PORTING.md`: a table of each Rust file, its public items and tests, each marked ported, replaced (with what), or missing (with why). Missing items are allowed only if listed there and in your report.
- No shrunk test data, loosened assertion, skipped vector, swallowed error or `TODO` presented as done. If a full data set is too slow for the default run, commit it with a named slower test, run that at least once, and report the numbers.
- Every decoder gets negative tests: truncation at every byte of at least one real sample, wrong types, huge length headers, and deep nesting.
- Every codec with vectors gets a differential run against Rust Pallas, accept AND reject. Explain each mismatch from the ledger source.
- A separate reviewer who has not seen your work will audit each package against the Rust and the ledger, and will run mutations against your tests. Findings come back to you.
- It is fine to take longer. It is not fine to report something as verified that you did not run.

## History outranks the written spec (from the user, explicitly)
Reread "Truth, in order" and "History matters" in `blood/AGENTS.md` (rebase to get it). The CDDL and today's Haskell
describe rules; old blocks were accepted under what the node did then, bugs included. Check protocol-version gates, not just
eras. Agent `history` owns `blood/HISTORY.md` and `blood/pkg/quirks`; put your own findings in your package's
DEVIATIONS.md under a "Historical behaviour" heading, and in your report. Extra references now in `$PALLAS_ROOT/refs/`:
`ouroboros-consensus`, `dolos` (its `hacks` modules), `amaru`, `gouroboros`, `formal-ledger-specifications`. Dolos, Amaru
and gouroboros are hints about where to look, not proof: confirm in the Haskell or in chain data.

## Slow tests
A test over about 20 s in dev mode gets `@tag("slow")`. `land.sh` skips that tag; `$PALLAS_ROOT/pallas/handoff/tools/slow.sh [filter]` runs
it in release mode and logs the result with its commit. Rules: a slow test needs a quicker sibling in the default suite covering
the same code; run it yourself on the commit you land and put the logged line in your report; list slow tests in PORTING.md.
The lead reruns the whole slow suite before calling any package done. The tag is for real cost, not for flaky or failing tests.
No environment variable may change what a test covers, and a test's name must state what it really ran: a test called
"all 100,000 rows" that passes after 39 is a defect.
`land.sh` now also refuses to land with any refused or skipped test.

## Real chain data (mainnet and preprod)
`$PALLAS_ROOT/refs/venv/bin/python $PALLAS_ROOT/pallas/handoff/tools/chain.py [--net mainnet|preprod]` is read-only; run it without arguments for usage. `tx`, `block-txs` and
`blocks SLOT HASH N` return original transaction bytes with the hash checked: that is evidence, for every era. Everything else
from Blockfrost is computed by Dolos 2.0.0-beta.5, which is built on Pallas: a hint, never the expected value of a test. Ogmios
gives headers as JSON only, so header and whole-block bytes still come from `test_data` alone. `evaluateTransaction` gives
script budgets under current parameters.
**Small samples only.** The user said so explicitly: never sweep a range or an epoch. Take 5 to 20 blocks at a point that
matters (a hard fork, a catalogued exception, one spot per era), or single transactions. Under about 200 requests per agent;
stop on 429. Never submit a transaction. Never read, print, copy or commit the keys; use the script. Commit fetched bytes as
vectors with network, slot and hash.
Finding points: Shelley onward, `get /blocks/HEIGHT` gives slot and hash. Mainnet samples: height 4600000 Shelley, 5150000 Allegra,
5500000 Mary, 6500000 Alonzo, 8000000 Babbage, 11000000 and 14000000 Conway. Byron is not found by height: derive the point from
`test_data/byron*.block` (1 to 6 are mainnet), e.g. slot 4492794, or use `origin`.
Preprod protocol versions by epoch: Byron 0-3, Shelley 4, Allegra 5, Mary 6, Alonzo 7-11, Babbage 12-162, Conway pv9 163-180,
pv10 181-293, pv11 from 294 (current).
