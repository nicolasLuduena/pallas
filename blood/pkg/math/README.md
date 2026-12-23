# pallas_math

Fixed-point decimals with 34 digits, and the `exp`, `ln`, `pow` and bounded `exp` comparison behind
the Praos leader check. A port of `pallas-math`, checked against the ledger's
`Cardano.Ledger.NonIntegral`.

```blood
let x = pallas.math.FixedDecimal.from_u64(2)
let y = x.ln()?  // 0.6931471805599453...
```

`from_str` reads the raw integer: `from_str("15", 34)` is 15 units of the last digit. `mul` and
`div` round toward negative infinity, like Haskell's `Data.Fixed`. Operands must share a precision;
anything else traps.

Two of the differences from Rust Pallas change results: see `DEVIATIONS.md`.

## Tests

`vectors/` holds the whole data set of `pallas-math/tests/data`, made by the Haskell node. The
default run takes 2,028 of its 100,000 arithmetic rows: every 50th, and all 29 whose comparison took
three iterations or more. The test tagged `slow` takes all of them, in about 20 seconds of CPU:

```sh
blood test pkg/math --tag slow --release --timeout 3600
```

`oracle/math` makes the two other files. `rust-ops.tsv` is Rust Pallas. `ledger-model.tsv` comes from
a Python transcription of `NonIntegral.hs`, not from GHC; `nonintegral.py check` compares that model
with the node's own rows. `PORTING.md` maps every Rust item and test.
