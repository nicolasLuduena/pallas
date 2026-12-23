# Where this package differs from amaru-uplc 0.1.0 and Pallas v1.5.2

"Pallas" is `pallas-validate/src/phase2/evaluator.rs`, "amaru" the crate it calls. Haskell paths are in `plutus` at
ec30ff5: `Builtins.hs` is `plutus-core/plutus-core/src/PlutusCore/Default/Builtins.hs`, `Common/` is
`plutus-ledger-api/src/PlutusLedgerApi/Common/`. Releases 1.45.0.0 (version 10) and 1.63.0.0 (version 11) were read where
noted.

## The protocol version

amaru takes a protocol version when decoding only, and uses it for the availability of builtins only. Its evaluation always
behaves as version 10. Pallas hands it no cost model either.

| Item | Pallas and amaru | The node | Test |
|---|---|---|---|
| Cost model | `eval_version` with built-in numbers, `evaluator.rs:67` | the chain's parameters, `Common/ParamName.hs:88` | "the cost models voted in on preprod" |
| V2 at version 10 | `integerToByteString` and `byteStringToInteger` are allowed but have no price in V2's table | priced by parameters 176 to 185; an older list prices them out | "Rust: default cost models" |
| Cost functions, versions 5 to 8 | as version 9 | `multiplyInteger` priced by the sum of the sizes, `verifyEd25519Signature` by the signature: `cost-model/data/builtinCostModelA.json` | "two builtins were priced by other sizes before version 9" |
| Cost functions from version 11 | as version 10 | variants D to G, files `D` and `E` | "every builtin and step is priced as the Plutus cost model files say" |
| Size of strings from version 11 | characters | UTF-8 bytes over four, `Builtins.hs:1429` | "strings are measured in characters, and from version 11 in bytes over four" |
| Limits on arguments from version 11 | none | H-39 in `HISTORY.md` | "byte strings beyond 65536 bytes", "integers beyond 2^262143 at version 11", and the ones after them |
| `case` on constants, versions 11 and 12 | always an error | `Common/Eval.hs:149` | "Haskell: case on data needs version 12 and Plutus Core 1.2.0" |
| Plutus Core version of the script | never checked | checked when the script runs, `Common/Eval.hs:122` | "Haskell: Plutus Core versions" |
| Free variables | never checked up front | checked before the run; inside `constr` and `case` from version 12 only, `Common/Eval.hs:131` | "Haskell: scripts with free variables", "free variables inside constr and case" |
| Bytes after a V3 script | ignored, `evaluator.rs:43` decodes one item | refused, `Common/SerialisedScript.hs:260` | "Haskell: bytes after a script" |
| Language not available yet | not checked | refused, `Common/SerialisedScript.hs:254` | "Haskell: ledger languages" |
| Builtins with tags 92 to 105, type `value`, V4 | missing | versions 11 and 12 | conformance, "Haskell: builtins per language and protocol version" |

## Decoding

| Item | amaru | The node | Test |
|---|---|---|---|
| Bytes after the padding of the program | `decode`, which Pallas calls, ignores them; `decode_strict` refuses | refused in every language | "Haskell: bytes after a script" |
| `constr` and `case` in a 1.0.0 program | accepted | refused, `Core/Instance/Flat.hs:213`, `:227` | "Haskell: Plutus Core versions" |
| Type with tags to spare, such as `[integer, integer]` | the rest is ignored | refused, `Universe/Core.hs:479` | "malformed terms and types are refused" |
| Types made with BLS12-381 | refused | read; only an element itself has no binary form | same |
| Variables and tags above 64 bits | wrap, or stop the program | refused | "numbers in flat programs" |
| Types above 32 tags, `constr` above 1024 fields | accepted | refused at every version, `SerialisedScript.hs:205`, `:225` | "the ledger's limits on types and constructors" |
| Byte string chunks above 64 bytes in `data` | accepted | refused, `PlutusCore/Data.hs:220` | "data decoding refuses what the node refuses" |
| Indefinite pair under tag 102 | refused | accepted, `PlutusCore/Data.hs` | "data decoding accepts every form the node does" |

## Evaluating

| Item | amaru | The node | Test |
|---|---|---|---|
| `consByteString` with a negative integer, V1 and V2 | panics | modulo 256, `Builtins.hs:1287` | "consByteString in every variant" |
| `shiftByteString`, `rotateByteString` by more than 64 bits, version 10 | panics | any integer | "shifts and rotations by integers beyond 64 bits" |
| `constrData` with a tag outside 64 bits, versions 5 to 10 | panics | accepted; fails from version 11 | "constrData tags beyond 64 bits" |
| `indexByteString` with a huge index | panics | fails | "amaru-uplc agrees at protocol version 10, .." |
| `sliceByteString`, `indexByteString`, `readBit` with an integer beyond 64 bits | accepted if a machine word takes it | fails: the argument is an `Int` | "shifts and rotations by integers beyond 64 bits" |
| `serialiseData` of -2^64 | `c348ffffffffffffffff` | `3bffffffffffffffff`, `PlutusCore/Data.hs:175` | "data encodings at the edges of encodeData" |
| Variables inside `constr` and `case` of a returned closure | left as they are | replaced, `Cek/Internal.hs:723` | "amaru-uplc agrees at protocol version 10, .." |
| Size of a list, which prices `listToArray` | the sum of its elements | its length, `ExMemoryUsage.hs` | "every builtin ..", conformance |
| Writing a program with nested `data` lists to flat | `todo!()`, `flat/encode/mod.rs:240` | works | "conformance: flat programs" |

amaru's panics take the whole process down in Pallas; a script anyone can submit triggers them.

## Historical behaviour

- The gates come from `pallas.quirks`. I checked H-39 on my own: the builtin signatures of 1.45.0.0 have none of the
  limits, those of 1.63.0.0 have them for variants D and E beside the old ones.
- **The chain's numbers are not the sources' numbers.** The V1, V2 and V3 cost models voted in for version 11 equal those of
  plutus 1.63.0.0. The sources have since raised `insertCoin`, `unionValue`, `unValueData` and `scaleValue`
  (`cost-model/data/builtinCostModel{D,E}.json`), and the conformance suite uses the raised ones.
- Variant A also has cheaper and dearer machine steps than B in the sources. On chain the steps are parameters, so nothing
  depends on it.
- Before Vasil a builtin checked each argument as it came instead of all at once, so an ill-typed partial application
  failed earlier. The Haskell dropped that because no script on chain depended on it (comment in
  `plutus-ledger-api/test/Spec/Eval.hs`). We follow today's rule at every version.
- **Unconfirmed:** whether the four `Value` builtins, or the limits of version 11, ever decided a transaction on chain.

## API differences

- Everything in Rust that borrows from an `Arena` is an index into one here. See the README.
- Variables are de Bruijn indices only. The textual parser refuses free variables, which have no spelling.
- A version number above 64 bits reads as 2^64 - 1. Neither is a released version.
- A failed builtin says why in `MachineError`. The Haskell also adds that text to the log.
- Costs saturate at the bounds of `i64`, as `SatInt` does.
