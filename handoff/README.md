# Handoff: Pallas v1.5.2 in Blood

Written 2026-12-22 by the cloud session that ran this until now. Read this whole file, then `BRIEF.md`, then the note in
`notes/` for any package you touch. Notes were written per agent BEFORE the final merge: where a note says "land X" or names
`/home/claude/...`, this file wins.

## What the user asked for
- A pure-Blood port of all of Pallas **v1.5.2** (what Dolos `main` pins), including libraries Blood lacks. No FFI.
- The Plutus engine is ported too, not deferred.
- One long branch in their fork, `blood-rewrite`, Blood beside the Rust. No pull requests.
- "Don't cut corners." Correct against the Cardano ledger, also where Pallas is wrong.
- **History counts**: rules as written are not always what nodes did; some behaviour is tied to versions, blocks or networks.
- Chain data: **small samples only**, no sweeps of mainnet.
- Use as many subagents as useful.
- Ask before anything outside that: other branches, pull requests, issues, or contacting TxPipe about bugs found.

## Branches
| Branch | Content | State |
|---|---|---|
| `blood-rewrite` | 17 packages, merged | `blood check` clean, 1107/1107 fast tests, dev mode. slow suite 4/4 in release mode |
| `wip/alonzo` | on top of it: Shelley to Babbage types | check clean, 1112/1112, but only 5 tests are its own. NOT done |
| `wip/conway` | on top of `wip/alonzo`: Conway types | compiles, no tests of its own, never decoded real data. Dijkstra not started. NOT done |
| `wip/handoff` | this folder, never to be merged | |

The final merge was done by the lead: three conflicts, plus `network/wire.blood` moved to `take_break`.

## Packages on blood-rewrite
**No package has passed an independent audit yet.** None may be called done.

| Package | Port | Left to do |
|---|---|---|
| codec (CBOR, flat, scanner, tree, derive) | complete | audit; add `notes/codec-scan-agree.txt` to `wire_tests.blood`; merge the two PORTING and DEVIATIONS files |
| crypto (hashes, Ed25519, curve, BIP32, nonces) | complete | audit started, no verdict: 6,000 new C-library verdicts are committed but not compared with our code |
| kes, vrf | complete (VRF is an addition) | audit |
| bls12_381 | complete | audit half done: no bug found, 0 of 25 mutants run |
| secp256k1, digest | complete, verification only | audit |
| wallet (BIP-39, Icarus root) | addition, partial by design | audit |
| bech32, addresses | complete | audit; repeat the long differential run |
| math | complete | audit |
| configs | genesis UTxO functions missing | addresses has landed, so finish them: drafts in `blood/oracle/configs/` |
| primitives | shared types and Byron complete | audit; later eras on the wip branches |
| quirks + `HISTORY.md` | first full version | open lookups, wiring into callers |
| uplc | complete: conformance 1102/1102 results, 796/796 budgets (agent's run) | audit, mutation testing not started |
| network | protocols and facades | typed ledger queries and rejection types wait for Conway types; swap `scan_tmp.blood` for `pallas.codec.Scanner`; 56 of 58 mutants not run |
| network2 | complete | audit; interop run and lint to repeat |

Not started: traverse, validate (phase 1 and phase 2 glue), txbuilder, hardano, utxorpc, umbrella package, examples.

## Order of work
1. Finish `wip/alonzo` (its note lists the steps), land; then `wip/conway` with Dijkstra, land.
2. In parallel: audits of landed packages (`AUDIT.md`), configs UTxO functions, network scanner swap.
3. traverse; then validate, txbuilder, network's typed queries, hardano in parallel; then utxorpc, umbrella, examples.
4. validate must take the protocol version from the parameters, use `pkg/quirks`, and NOT port the Pallas bugs listed in
   `notes/history.md` ("Next steps", item 2).
5. Last: rerun everything in `--release`, all slow tests, sample real transactions per era through full validation, and write
   the final report with every known gap.

## Findings to keep
- **Pallas bugs**: Byron signature check refuses signatures the ledger accepts (`pallas-validate/src/phase1/byron.rs:146`;
  whether any is on chain is open); the phase-2 and size bugs in `notes/history.md`. Checked by agents, not reported upstream.
- **Dolos hacks**: none is a real chain exception. The cost model overrides equal on-chain governance actions and are dead code.
- Protocol version 9 bugs the ledger preserves must be reproduced (`HISTORY.md`).
- `Decoder.skip` refuses a CBOR break. End lists with `take_break`.
- Everything is unaudited cryptography on a pre-alpha language: the README must keep saying so.

## Setting up
`PALLAS_ROOT` is a work folder of about 20 GB free, holding `pallas/` (this clone), `refs/`, `wt/`, `scratch/`.
```sh
export PALLAS_ROOT=/path/to/folder
git clone -b wip/handoff https://github.com/nicolasLuduena/pallas $PALLAS_ROOT/pallas   # keep this checkout on wip/handoff
cd $PALLAS_ROOT/pallas && git fetch origin '+refs/heads/*:refs/remotes/origin/*'
for b in blood-rewrite wip/alonzo wip/conway; do git branch -f $b origin/$b; done
handoff/tools/setup.sh                       # reference sources at the exact commits used
git worktree add -b work/NAME $PALLAS_ROOT/wt/NAME blood-rewrite   # one per agent
```
- `blood` 0.0.19 must be on PATH, Clang 16+, Rust via cargo, Python 3. Copy `refs/blood/skills/blood` into the skills folder.
- `blood-rewrite` must not be checked out anywhere: `land.sh` moves it. Run `land.sh` from a worktree with everything committed;
  it rebases, checks, runs the fast suite and moves the local branch. Only `blood/` may change. The lead pushes.
- `slow.sh [filter]` runs `@tag("slow")` tests in release mode and logs them.

## Chain data keys
Not in git, never to be. The user has four Demeter keys. One file each in `~/.config/dmtr/` (folder 700, files 600), one line
`dmtr-api-key: KEY`: `blockfrost.hdr`, `ogmios.hdr` (preprod), `mainnet-blockfrost.hdr`, `mainnet-ogmios.hdr`. Ask the user to
create them. Then `refs/venv/bin/python handoff/tools/chain.py` (read-only, small samples enforced). The user should delete
the keys in Demeter when the project ends.

## Test record
- Slow suite, release mode, `b49fbb5` (cloud): 4 of 4 passed in 111 s, genesis block at every split point and all 100,000 math rows included.
- The setup steps above were followed from a fresh clone, landing included, and worked.
- Fast suite, `blood-rewrite` `b49fbb5` (cloud, 2 cores): 1107 passed, 0 failed, 0 skipped, 0 refused.
- Outside run by the user's laptop at `f59d7df`: see `external-runs.md`. The full suite has never been run in `--release`.
