# Deviations

Pallas has no VRF, so there is nothing to deviate from there. Against cardano-base:

| What | cardano-base | Here | Test |
|---|---|---|---|
| Secret key whose public half does not belong to its seed | Accepted; the proofs it makes do not verify | `SecretKey.from_bytes` fails with `KeyMismatch` | "secret keys zero what they were read from and refuse a foreign public half" |
| Draft-13 proofs of 80 bytes, and batch verification | In the C code, not reachable from Haskell | Not implemented | |
| Reason for a refusal | None | `Error` tells a bad key, a malformed proof and a failed one apart | "errors tell a bad key from a bad proof" |

Where cardano-base itself departs from the IETF drafts, we follow it: see README.md.

## Historical behaviour

- TPraos (Shelley to Alonzo) and Praos (Babbage on) ask the VRF for different things: `praos.blood`, and the table in README.md.
- Nodes before 8.0.0 ran another libsodium, which accepts and refuses differently for proofs made on purpose with small-order
  components or a scalar of L or more: README.md, "Historical behaviour". We follow today's code for all of history, as today's
  nodes sync the whole chain with it. Pinned by "draft-03 verification agrees with cardano-base on every edge case".
