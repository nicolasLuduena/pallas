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

`blood test pkg/math` compares against the node's results from `../pallas-math/tests/data`, with
279 of the 100,000 arithmetic rows. All of them take about 25 seconds:

```sh
PALLAS_FULL=1 blood test pkg/math -k "all 100,000" --release --show-output
```

`oracle/math` rebuilds the two files in `vectors/`.
