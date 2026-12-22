# Deviations from Rust Pallas

Ledger paths are in `cardano-ledger`, `libs/non-integral/src/Cardano/Ledger/NonIntegral.hs`.

## Following the ledger

| Case | Pallas (`math_dashu.rs`, `ref_pow`) | Ledger (`***`, lines 24-30) | Test |
|---|---|---|---|
| `x^1` for positive `x` | returns `x` | has no such case, so `exp' (1 * ln' x)`, which can differ from `x` in the last digits | "power one goes through ln and exp, as in the ledger" |
| `0^y` for negative `y` | panics | `a == 0 = 0` | "powers of zero are zero, as in the ledger" |

The ledger's own code never calls `***` outside tests; the leader check uses `ln'` and
`taylorExpCmp`, where Pallas and the ledger agree on all the vectors.

A negative base is an `error` in the ledger. We keep what Pallas does: raise the absolute value and
negate it when the whole part of the exponent is odd.

## API

- `ln` of zero or less, division by zero and `exp` of a huge number fail with `Error`. Rust panics.
- `exp` fails above 1,048,576, whose result has 455,000 digits before the point. Rust tries anything
  that fits an `i64`. Below -1,048,576 the result is zero, as the full calculation would give.
- `mul`, `div`, `exp`, `ln`, `pow` and `exp_cmp` use the value's own precision, as `Data.Fixed`
  does. Rust always scales by 10^34, which is wrong for any other precision. No difference at 34.
- `round` at precision 0 returns the value. Rust adds one to it.
- `add`, `sub`, `mul`, `div`, `pow` and `exp_cmp` trap on operands of different precisions, and
  constructors trap above 10,000 digits. Rust mixes them silently.
- `ZERO`, `ONE` and `MINUS_ONE` are functions, and `from_str` accepts only ASCII digits.

## Historical behaviour

None found. The leader check has one formula since Shelley, and only its inputs changed: TPraos
passes the 64-byte VRF output and Praos (Babbage on) a 32-byte hash of it. `node-vectors.tsv` covers
both sizes. The caller picks the size.
