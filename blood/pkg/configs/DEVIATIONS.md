# Deviations from Rust Pallas

Ledger paths are in `cardano-ledger`. `vectors/verdict-deviations.tsv` lists every edit of the
fixtures that Rust Pallas and this package judge differently, 1224 of 13,376, with the ledger's rule for
each. The test "13,376 edited genesis files are accepted and refused like Rust Pallas, but for the listed
rules" checks that the list is complete and has nothing stale.

## Values Rust Pallas gets wrong

| Case | Pallas | Ledger | Test |
|---|---|---|---|
| Relays | An untagged enum whose first case has only optional fields, so every relay reads as `SingleHostAddr` and a DNS name is lost | The key names the kind (`State/StakePool.hs`, `FromJSON StakePoolRelay`) | "the key says which relay it is, where Rust Pallas always reads an address" |
| Extra entropy | Looks for `hash`; a real file has `contents`, so the nonce is lost | `contents` (`Shelley/Genesis.hs`, `parseNonce`) | "extra entropy is read from `contents`, as the ledger writes it" |
| Rationals | `f32` or `f64`, some turned into a nearby ratio | Exact, at most 19 decimals, in the bounds of the field (`BaseTypes.hs`, `fromScientificBoundedRatioWord64`) | `json_tests.blood` |
| V3 parameter names 139 to 149 | `quotientInteger-memory-arguments-minimum` is missing and the ten after it are shifted | The order of `PlutusLedgerApi/V3/ParamName.hs` | "parameter names follow Plutus" |
| A cost model by name without a parameter, or with a value that is no integer | Puts 0 | Fails (`CostModels.hs`, `costModelFromMap`) | "a cost model by name must name every parameter and no other" |
| An array model shorter or longer than the names | Pads with 0 or cuts to 166 or 175 | Keeps it under `extraConfig`; refuses it at the top level | "a cost model keeps the length it was written with" |

## Accepted here, refused by the ledger

- Array cost models of any length, at the top level and in Conway too. Lengths changed over time and
  a file should be readable as it is; compare with `initial_parameter_count`.
- Files without the top-level Shelley fields that Pallas makes optional, a pool without `owners`, and a
  `staking` without `pools` or `stake`. The missing field reads as `.None` or empty.
- A `systemStart` that is no date, an `initialFunds` key that is no address, and a protocol version the
  current ledger does not know.
- Injections on mainnet, which the ledger refuses when it applies them.

## Refused here, accepted by the ledger

- An object that repeats a key. Aeson keeps the first; Rust Pallas refuses it or keeps the last.
- A key of Shelley's `extraConfig`, or of an injection, that nothing reads. As in Pallas.
- A model by name with names beyond the first 166, 175 or 251, which the ledger drops.

## Not read, like Pallas

- Conway's `delegs`, `initialDReps` and `extraConfig`, a pool's `blsKey` and Byron's `omega`.
  `conway.GenesisFile.skipped` names the first three when a file has them.
- Cost models of other languages than Plutus V1 to V3. `GenesisCostModels.skipped` names them.

## API

- Hashes, credentials, networks and Byron amounts are typed and checked, where Pallas keeps strings.
  Maps keep the order of the file.
- Fields take the ledger's width: `u64` for `epochLength`, `securityParam`, `updateQuorum`,
  `maxKESEvolutions`, `slotsPerKESPeriod`, `minFeeA` and `minFeeB`; `u16` for `nOpt`,
  `maxBlockHeaderSize`, `collateralPercentage`, `maxCollateralInputs` and `committeeMinSize`.
- `slot_length_micros` replaces `slot_length`: development networks use slots under a second.
- `get_names_for_version` also has the names that updates appended since: 351, 351 and 369.
- Pallas's conversions into `pallas_primitives` types are gone, because the fields have those types.

## Historical behaviour

Genesis files hold no history, and nothing here depends on a protocol version. The V1 to V3 parameter
counts grew after launch, which is why no length is enforced. The six V1 names with their Alonzo
spelling (`blake2b-*`, `verifySignature-*`) are kept from `plutusV1ParamNames`.
