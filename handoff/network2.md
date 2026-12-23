# Handoff: network2 (`blood/pkg/network2`, branch `wip/network2`)

Port of `pallas-network2`. The porting work is finished; it waits for one file from another branch.

## State

- Codecs landed earlier (`de65194`). Behaviours, emulation, framing, TCP and docs are on this branch.
- `blood check` **fails on this branch alone**: `pallas.codec.Scanner` and `MAX_NESTING` are missing.
  They are in `blood/pkg/codec/scan.blood` on `wip/flat` (`940b500`).
- With that file copied in: `blood check` ok, `blood test pkg/network2` 275 picked, 275 executed, 275 passed.
- Interop with a Rust Pallas node over loopback passed in both directions
  (`blood/oracle/network2/interop/run.sh`), before the last rebase.

Every Rust behaviour test is ported; **none is missing**. A script matched all names; ten are renamed
or merged, listed in `PORTING.md`.

| Behaviour | Ported Rust tests |
|---|---|
| initiator (`mod.rs`) | 42 of 42 |
| connection, promotion, handshake, discovery | 9, 9, 5, 4: all |
| keepalive, blockfetch, chainsync | 2, 6, 8: all |
| leiosnotify, leiosfetch | 2, 4: all |
| responder (`mod.rs`) | 10 of 10 |
| responder connection, handshake, txsubmission | 4, 4, 4: all |
| other responder services, unsent, emulation | ported; Rust has no tests for them, new ones added |

Not ported, with reasons in `PORTING.md`: `SendTx`/`TxRequested` (unimplemented in Rust), named pipes,
`into_split`, the `conforms!` macro (13 tests replaced by byte equality with Rust), benches, telemetry.

## Ready to land

None now. All commits are ready once `scan.blood` is on `blood-rewrite`. Remove `handoff/` first:
`land.sh` accepts changes under `blood/` only.

## Broken or half done

- `framing.blood`, `framing_tests.blood`: do not load without the scanner. Nothing else is known broken.
- Mutation testing barely started: 9 mutants, 9 killed, of 1,046 possible.

## Next steps

1. Land `wip/flat`, then rebase this branch on `blood-rewrite`.
2. A codec change was announced: `Decoder.skip` will refuse a CBOR break. That commit edits `wire.blood`
   and `protocol/leiosfetch.blood`; in a conflict keep its lines. No other file here skips a break.
3. `blood check`, `blood test pkg/network2`, `blood lint pkg/network2`, then `interop/run.sh`
   (its header says how; the Rust node is `src/bin/node.rs`).
4. If the counts in "damaged messages: agree with Rust..." (527, 271, 4) move after step 2, explain each
   new mismatch before changing them.
5. Continue mutation testing: `blood/oracle/network2/mutate.py 7 9 250 COPY`. Add a test per survivor.
6. Independent audit, then land.

## Decisions and why

- Pure behaviours, polled queues, time as an argument: Blood cannot store closures and its traits
  cannot do I/O. `TcpInterface.turn` is the only place that touches sockets.
- `Interface` is implemented for `AnyMessage` only: the generic version fails Blood's escape check.
- Where Pallas and the node disagree we follow the node. Sources and tests: `DEVIATIONS.md`.
- Accepted peers are called `unknown-N` unless the program provides `PeerAddress`: asking the system
  needs C. Limits and bans by address do nothing until then.

## Traps

- Node-to-node version 15 means SRV records in the node, Leios in Pallas and the prototype.
- Node IPv4 addresses in peer sharing are little-endian. `pallas-network` (v1) has the same bug as
  network2, so the `network` port must decide too.
- The node speaks versions 14 to 17; stock Pallas offers 13 and is refused.
- Blood: `match try f()` does not parse, bind first; some generic calls inside `.Some(.X(..)?)` infer a
  wrong type, write the type arguments; symbolic links under `pkg/` are refused.
- Tests read `../test_data/leios-rc-2026w42`, so a copy of `blood/` alone fails 4 tests.

## Unverified

- The interop run and lint were not repeated after the rebase.
- No contact with a real Cardano node; only Rust Pallas, blueprint vectors and node source.
- "About 15 times" for decoding memory of a 16 MB Leios message is an estimate.
- Size limits are per channel; the node's are per state. Not compared state by state.
- `pkg/network2` was never run with `--release`.
