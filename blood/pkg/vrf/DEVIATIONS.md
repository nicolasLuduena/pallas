# Deviations

Pallas has no VRF, so there is nothing to deviate from there. Against cardano-base:

| What | cardano-base | Here | Test |
|---|---|---|---|
| Secret key whose public half does not belong to its seed | Accepted; the proofs it makes do not verify | `SecretKey.from_bytes` fails with `KeyMismatch` | "secret keys zero what they were read from and refuse a foreign public half" |
| Draft-13 proofs of 80 bytes, and batch verification | In the C code, not reachable from Haskell | Not implemented | |
| Reason for a refusal | None | `Error` tells a bad key, a malformed proof and a failed one apart | "errors tell a bad key from a bad proof" |

Where cardano-base itself departs from the IETF drafts, we follow it: see README.md.
