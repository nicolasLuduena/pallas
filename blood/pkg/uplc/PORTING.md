# Porting table

Source: `amaru-uplc` 0.1.0, the evaluator behind the `phase2` feature of Pallas v1.5.2. "Replaced" means the job is done
by something of another shape.

| Rust file | Public items | State |
|---|---|---|
| `lib.rs` | module list, `bumpalo` | replaced by the namespace |
| `arena.rs` | `Arena::{new, from_bump, alloc, alloc_integer, reset}` | replaced: `arena.blood`, tables instead of a bump allocator. No `reset`: make a new one |
| `binder/debruijn.rs` | `DeBruijn` | replaced by the index in `Term.Var` |
| `binder/mod.rs` | `Binder`, `Eval` | missing: there is one kind of variable |
| `binder/name.rs`, `binder/named_debruijn.rs` | `Name`, `NamedDeBruijn` | missing: the ledger never sees names. The parser resolves them |
| `bls.rs` | `Compressable`, `BlsError`, sizes, `SCALAR_PERIOD` | replaced by `pallas.bls12_381`; `GROUP_ORDER` in `bls.blood` |
| `builtin/default_function.rs` | `DefaultFunction`, `force_count`, `arity`, `is_available_in` | ported: `builtin.blood` (generated from the Haskell), `builtin_info.blood`; availability in `pallas.quirks` |
| `constant.rs` | `Constant` and its constructors, `type_of`, `unwrap_data` | ported: `Con` and `Arena.{integer, byte_string, string, array, pair, list_from}`; plain variants need no constructor |
| `data.rs` | `PlutusData`, constructors, `from_cbor`, `to_bytes`, `unwrap_*` | ported: the `Data*` variants of `Con`, `data.blood`; unwrapping is a `match` |
| `flat/builtin.rs` | `try_from_tag` | ported: `Builtin.from_tag` |
| `flat/data.rs` | CBOR of `data` | ported: `data.blood` |
| `flat/decode/decoder.rs` | `Decoder`, `Ctx` | replaced by `pallas.codec.flat.Decoder` |
| `flat/decode/error.rs`, `flat/encode/error.rs` | `FlatDecodeError`, `FlatEncodeError` | replaced by `pallas.codec.flat.Error` |
| `flat/decode/mod.rs` | `decode`, `decode_strict` | ported: `Program.from_flat`, always strict as the node is |
| `flat/encode/encoder.rs` | `Encoder` | replaced by `pallas.codec.flat.Encoder` |
| `flat/encode/mod.rs` | `encode` | ported: `Program.to_flat` |
| `flat/tag.rs` | tag constants | inline in `flat.blood`, where each is used once to read and once to write |
| `flat/zigzag.rs` | `ZigZag` | replaced by `pallas.codec.flat.zigzag_big` |
| `machine/cek.rs` | `Machine::{new, info, run, compute, return_compute}` | ported: `machine.blood`, private; `Program.eval` is the way in |
| `machine/context.rs` | `Context` | replaced by `Frame`, an explicit stack. Our `Context` is language, version and costs |
| `machine/cost_model/builtin_costs/*.rs` | `BuiltinCostModel`, `BuiltinCostsV1` to `V3` | replaced by `cost_tables.blood`, generated from the JSON files of plutus |
| `machine/cost_model/cost_map.rs` | `CostMap` | replaced by `CostModel.from_params` |
| `machine/cost_model/costing.rs` | the cost function shapes | ported: `Shape` and `CostFn.run`, with the shapes amaru lacks |
| `machine/cost_model/ex_budget.rs` | `ExBudget`, per-step constructors | ported: `ExBudget`; the steps are in `CostModel.step`. `max`, `machine`, `machine_max` are missing: a caller states its limit |
| `machine/cost_model/machine_costs.rs` | `MachineCosts` | ported: inside `CostModel` |
| `machine/cost_model/mod.rs` | `CostModel`, `StepKind` | ported: `CostModel`; the kinds are the `STEP_` constants |
| `machine/cost_model/value.rs` | `*_ex_mem`, `integer_log2` | ported: `measure.blood`, private |
| `machine/discharge.rs` | `value_as_term` | ported: `discharge.blood`, `Evaluation.into_program` |
| `machine/env.rs` | `Env` | replaced by `Env` nodes with skip pointers |
| `machine/error.rs` | `MachineError`, `RuntimeError` and constructors | ported: `MachineError`; the runtime errors are `Unlifting` and `BuiltinFailure` with a message |
| `machine/eval_result.rs`, `machine/info.rs` | `EvalResult`, `MachineInfo` | ported: `Evaluation` |
| `machine/runtime.rs` | `PlutusVersion`, `BuiltinSemantics`, `Runtime`, all builtins | ported: `runtime.blood`, `bits.blood`, `bls.blood`, `value.blood`, `int.blood`; versions are `pallas.quirks.PlutusLanguage` plus the protocol version |
| `machine/state.rs`, `machine/value.rs` | `MachineState`, `Value` | ported: `State`, `Val`, private |
| `program.rs` | `Program::{new, apply, eval, eval_version, eval_version_budget, eval_with_params}`, `Version` | ported: `Program.{new, apply, apply_con, eval}`. The four `eval` forms are one that takes a `Context`; the ones with a default version are left out on purpose. `Version.is_available_in` replaces `is_valid_version` |
| `syn/mod.rs` | `parse_program` | ported: `parse.blood` |
| `syn/mod.rs` | `parse_term`, `parse_constant`, `parse_data` | replaced by `parse_program` on `(program 1.1.0 ..)` around the text |
| `syn/{constant, data, program, term, typ, types, utils, version}.rs` | private | ported: `lex.blood`, `parse.blood` |
| `term.rs` | `Term`, its constructors, one per builtin | ported: `Term` with `Arena.push_term`, `constant`, `push_kids`. The 90-odd builtin helpers are `.Builtin(fun)` |
| `typ.rs` | `Type` | ported: `Ty`, interned |

Without a Rust counterpart: `print.blood`, `script.blood` (from `Common/SerialisedScript.hs` and `Common/Eval.hs`),
the `value` type, builtins 92 to 105, `case` on constants, V4.

## Tests

| Rust test | Blood test |
|---|---|
| `flat/data.rs`: `encode_empty_record`, `encode_record`, `encode_record_integer`, `encode_cbor_data_bigint`, `encode_cbor_data_negative_bigint`, `encode_cbor_data_list`, `decode_cbor_data_negative_bigint`, `roundtrip_cbor_data_negative_bigint` | "Rust: data encodings" |
| `flat/decode/mod.rs`: `decode_program_big_constr_tag`, `decode_program_bigint`, `decode_program_list`; `flat/encode/mod.rs`: `roundtrip_program_*` | "Rust: flat programs" |
| `machine/cost_model/value.rs`: `integer_log2_oracle` | "integer sizes" |
| `machine/cost_model/builtin_costs/mod.rs`: `assert_default_cost_model_v1`, `_v2`, `_v3` | "Rust: default cost models" |
| `lib.rs`: `add_integer`, `fibonacci` | "Rust: addInteger and fibonacci" |
| `tests/conformance.rs` | "conformance: text programs", "conformance: flat programs", with newer cases |
| `pallas-validate/src/phase2/evaluator.rs`: its 6 tests | "Pallas: phase-2 evaluator" |

| Haskell test | Blood test |
|---|---|
| `Spec/Versions.hs`: `testLedgerLanguages`, `testLanguageVersions`, `testPermittedBuiltins`, `testRmdr` | the four "Haskell:" tests of `script_tests.blood` on these |
| `Spec/Versions.hs`: `testBuiltinAvailabilityCompatibility` | missing: it compares two tables of the Haskell with each other |
| `Spec/Eval.hs`: `testAPI`, `dataCaseRequiresCore120` | "Haskell: scripts with free variables", "Haskell: case on data needs version 12 and Plutus Core 1.2.0" |
| `Evaluation/FreeVars.hs`, `Evaluation/Regressions.hs` | "Haskell: evaluating open terms", "Haskell: a malformed Schnorr key fails" |

No test has the `slow` tag.
