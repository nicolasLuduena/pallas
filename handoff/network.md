# Handoff: `blood/pkg/network` (port of `pallas-network`)

## State
Branch `wip/network`. The code is in the commit before this file's. Nothing has landed.
- `blood check`: ok.
- `blood test pkg/network/*_tests.blood`: 131 picked, 130 passed, **1 failed on purpose** (below).
- Not run: the full suite, `land.sh`, `--release`. `blood lint` ran before the last small commits: only
  advice, plus one warning in `scan_tmp.blood`.

| Protocol | Codec | State machine | Client | Server | Tests |
|---|---|---|---|---|---|
| handshake n2n, n2c | yes | yes | yes | yes | yes |
| chain-sync n2n, n2c, `RollbackBuffer` | yes | yes | yes | yes | yes |
| block-fetch | yes | yes | yes | yes | yes |
| keep-alive | yes | yes (and `Heartbeat`) | yes | yes | yes |
| peer-sharing | yes | yes | yes | yes | yes |
| tx-submission | yes | yes | yes | yes | yes |
| tx-monitor | yes | yes | yes | yes (Pallas has none) | yes |
| local state query | envelope | yes | yes | yes | envelope |
| local tx submission | envelope | yes | yes | yes | envelope |
| DMQ submission, notification | yes | yes | yes | yes | yes |

Also done: multiplexer, plexer, facades. `PORTING.md`, `DEVIATIONS.md` and `README.md` are written.

## Ready to land
None. The branch needs the codec changes first.

## Broken or half done
- `samples_tests.blood`, "every message is what its CDDL describes": fails because `AnyCbor` accepts a
  CBOR break as an item (seen in handshake version data). The fix is on `wip/codec` (`1690142`,
  `c0acdf9`). I expect that to be enough, but have not run it. Do not loosen the test.
- `scan_tmp.blood`: stand-in for the scanner on `wip/flat`.
- Mutation testing: 58 mutations in `oracle/network/mutate.py`; only two were run (both killed).
- Deferred, needs ledger types: `localstate/queries_v16/**`, the rejection types and 221 tests of
  `localtxsubmission`, `decode_depth_cap.rs`, `deep_recursive.rs`.

## Next steps
1. Land `wip/codec` and `wip/flat`, then rebase this branch.
2. Delete `scan_tmp.blood`. The real names are `pallas.codec.Scanner` and `pallas.codec.MAX_NESTING`
   (not `pallas.codec.scan.*`): change `multiplexer.blood`. The cap is `4 * MAX_DECODE_DEPTH`, so check
   "a message nested too deep is refused" and the 65,536 in README and DEVIATIONS.
3. In `wire.blood`, `at_break` must become `d.take_break(data)?`, because `d.skip` will refuse a break.
   `skip_item` can become `d.skip`.
4. Run all tests, then `mutate.py` (its header says how), and add tests for survivors.
5. Land. Then port the typed queries and rejections.

## Decisions and why
- One task owns a connection; every call takes `mut plexer` and moves bytes both ways. A `fork` cannot
  take a linear value from outside, so Pallas's muxer, demuxer and keep-alive tasks do not carry over.
  Keep-alive runs inside waits.
- `multiplexer.blood` and `session.blood` do no IO.
- A message is exactly one CBOR item, found by the scanner. Rust lets the decoder decide.
- Ingress, size and time limits are the Haskell node's, per protocol state. Pallas mostly has none.
- A segment for a protocol not yet subscribed is held, not refused (`Demuxer.stray`). A peer may speak
  as soon as it reads our handshake answer; refusing broke `PeerServer` intermittently.
- Point hashes and transaction ids must have 32 bytes and eras fit one byte, per `ouroboros-consensus`.

## Traps
- No type aliases. `D.read(..)` resolves only if `D` has a single bound, hence small helper functions.
- A `fork` body may raise one error type and cannot capture a field of a struct holding a linear value.
- `try f(x?)`: the inner `?` escapes the `try`.
- The Rust `cddl` crate works at 0.10.7; it refuses maps whose key is a choice of literals, so
  `schemas.py` rewrites those.
- `oracle/network/run.sh OUROBOROS BLUEPRINT CIPS` regenerates vectors. I used ouroboros-network
  `9ab0317` and cardano-blueprint `0460c5a`; `model.py` also follows ouroboros-consensus `d4cf4c9`.
- On a loaded machine tests look hung; they were only slow.

## Unverified
- IPv4 peer addresses are written little-endian, unlike Pallas. That comes from reading Haskell and
  gouroboros; no outside vector pins it.
- No live node was contacted.
- `README.md` examples type-checked once but are not compiled by any test.
- We do not refuse to send the immutable-tip or measures messages on versions too old for them.
- `PORTING.md` maps Rust tests to ours by reading; nobody has audited it.
- If our side closes with unread input, the kernel may reset the connection before the peer reads our
  last bytes. Blood has no `SO_LINGER`; the refusal test passes over loopback.
