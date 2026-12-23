# Porting table: `pallas-math` 1.5.2

Tests without a file are in `fixed_tests.blood`.

## `src/math.rs`

| Rust | Status | Blood |
|---|---|---|
| `FixedDecimal`, trait `FixedPrecision` | replaced | one struct with methods; there is one implementation |
| `ZERO`, `ONE`, `MINUS_ONE` | ported | functions `zero()`, `one()`, `minus_one()` |
| `DEFAULT_PRECISION` | ported | same name |
| `Error::RegexFailure` | replaced | `Error.NotDigits` |
| `Error::NulFailure` | missing | nothing in Pallas returns it; no C strings here |
| `new`, `from_str`, `precision`, `exp`, `ln`, `pow`, `exp_cmp`, `round`, `floor`, `ceil`, `trunc` | ported | same names; `ln`, `exp`, `pow` can fail |
| `ExpOrdering`, `ExpCmpOrdering` | ported | same names |
| `From<&str> for ExpOrdering` | missing | only read test fixtures; the tests here have their own reader |
| `test_fixed_precision`, `_eq` | ported | "a new decimal is zero with its precision" |
| `test_fixed_precision_from_str` | ported | "from_str reads the raw integer" |
| `test_fixed_precision_exp` | ported | "exp of one is e" |
| `test_fixed_precision_mul`, `_div`, `_sub` | ported | "mul, div and sub match the Rust tests" |
| `test_fixed_precision_round`, `_floor`, `_ceil`, `_trunc` | ported | "rounding matches the Rust tests on both signs" |
| `golden_tests` | ported | `node_parity_tests.blood`: "full node arithmetic: all 100,000 rows", tagged `slow`; by default "node arithmetic sample: 2,028 of the 100,000 rows, ..."; "the C corpus is the pinned one" |
| `ln_of_0_should_be_undefined`, `ln_of_negative_should_be_undefined` | ported | "ln of zero or less fails" |
| `pow_of_zero_to_any_positive_power_should_be_zero` | ported | "powers of zero are zero, as in the ledger", 8 seeds |
| `pow_of_zero_to_neg_power_should_be_undefined` | replaced | same test: the ledger answers zero |
| `pow_of_any_to_power_0_should_be_1` | ported | "any power zero is one, and a negative base survives power one", 8 values instead of random ones |
| `pow_of_any_to_power_1_should_be_same` | replaced | negative bases there; positive ones follow the ledger in "power one goes through ln and exp, as in the ledger" |
| `pow_to_positive_times_pow_to_negative_should_be_1` | ported | "a power times its reciprocal is near one", all 250 pairs instead of random ones |

## `src/math_dashu.rs`

| Rust | Status | Blood |
|---|---|---|
| `Decimal` | ported | `FixedDecimal` |
| `PartialEq` | ported | `==` |
| `PartialOrd` | replaced | `partial_cmp`, `.None` across precisions; `<` needs a total order in Blood |
| `Display` | ported | `to_str` and `Show` |
| `From<u64>`, `From<i64>`, `From<&[u8]>` | ported | `from_u64`, `from_i64`, `from_be_bytes` |
| `From<IBig>`, `From<UBig>` and by reference | ported | `from_big_int` |
| `Neg`, `Abs`, `Add`, `Sub`, `Mul`, `Div`, owned and borrowed | replaced | methods; Blood has no operator overloading |
| `AddAssign`, `SubAssign`, `MulAssign`, `DivAssign` | replaced | `x = x.add(y)` |
| `div` on `IBig` | replaced | private `div_fixed`; use `FixedDecimal.div` |
| private `ref_*`, `mp_*`, `ipow`, `find_e`, `scale` | ported | `nonintegral.blood`, after the Haskell |

## `tests/node_parity.rs`

| Rust | Status | Blood |
|---|---|---|
| `signed_raw_division_floors_instead_of_truncating`, `signed_integral_ratios_floor_at_e34_precision`, `signed_multiplication_preserves_already_correct_flooring` | ported | `differential_tests.blood`: "signed tables of node_parity.rs" |
| `every_direct_node_comparison_matches_ordering_and_iterations` | ported | "node comparisons: ordering and iterations" |
| `pinned_node_primitive_rows_match_all_operator_forms` | ported | "node primitives: ..."; one operator form exists |
| `comparator_unknown_means_exact_budget_exhaustion` | ported | "an exhausted comparison says so" |
| `primitive_division_by_zero_remains_a_panic` | replaced | "division by zero fails" |
| `extra_node_arithmetic_matches_signed_and_log_scaling_cases` | ported | "node extra arithmetic: ..." |

## Added

- "node leader checks": all 648 rows of `node-vectors.tsv`, which no Rust test reads.
- "Rust Pallas: every operation ...": 32,136 rows from `oracle/math`, accepting and refusing.
- "the ledger's algorithm: ...": 17,875 rows from `oracle/math/nonintegral.py`.

## Slow tests

| Test | Tag | Quicker sibling |
|---|---|---|
| "full node arithmetic: all 100,000 rows" | `slow` | "node arithmetic sample: 2,028 of the 100,000 rows, every 50th and all 29 deep ones" |
