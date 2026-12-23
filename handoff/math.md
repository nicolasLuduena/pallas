# Handoff: `pallas_math` and `pallas_configs`

Branch `wip/math`. Both packages are on `blood-rewrite` already; the commits below are not.
Read `PORTING.md` and `DEVIATIONS.md` in `blood/pkg/math` and `blood/pkg/configs` first.

## State

- Last code commit: `119f90a`, on top of `274df40`. The commit with this file adds only this file and two drafts.
- `blood check` on the whole workspace passes with the drafts in place.
- Tests run on this code: `pkg/math` 24 passed and `pkg/configs` 51 passed, both with `--skip-tag slow`, some from
  cache. The slow test passed: `blood test pkg/math --tag slow --release`, all 100,000 rows, 1 of 1.
- The **`PALLAS_FULL` replacement is done** in `119f90a`: the full corpus is tagged `slow` and no test reads the environment.
  `slow.sh` was never run on it, so `slow.log` has no line.

## Ready to land

`119f90a` only. `land.sh` refuses changes outside `blood/`, so it will not take the handoff commit. `119f90a` was waiting for the landing lock when landing was frozen, so
the full workspace test suite has not run on it.

## Broken or half done

Nothing is broken. One part of `pallas-configs` is missing because it needs `pallas_addresses`, which was not on
`blood-rewrite`: `genesis_avvm_utxos`, `genesis_non_avvm_utxos`, `genesis_utxos`, `shelley_utxos`, and the Rust tests
`test_preview_non_avvm_utxos`, `test_mainnet_avvm_utxos`, `calc_address_txid` and the UTxO halves of three more.
Drafts, never compiled: `blood/oracle/configs/byron_utxos.blood.txt` and `shelley_utxos.blood.txt`.

## Next steps

1. Land `119f90a`. Then run the slow test on the landed commit and record the line.
2. When `pkg/addresses` is there (branch `wip/encodings`): add `Dep { name: "pallas_addresses" }` to
   `pkg/configs/package.blood`, move the drafts to `pkg/configs/`, and make them compile. I read the address functions in
   unlanded code, so check their names.
3. Test them against `pkg/configs/vectors/utxos.tsv`, made by Rust Pallas. Columns: file, transaction id, address
   (base58 for Byron, hex for Shelley), lovelace. For mainnet Byron one row holds the count, 14,505, and the Blake2b-256 of all
   rows, sorted, each `id\taddress\tlovelace\n`. Port the tests above, with their known transactions.
4. Delete the drafts. Update `PORTING.md` and `DEVIATIONS.md` of configs, which still call these functions missing.
5. Hand both packages to the independent audit.

## Decisions and why

- `x^1` runs through `ln` and `exp`, and `0^negative` is 0, as in Haskell. Rust differs in both.
- The committed data of `pallas-math/tests/data` is copied byte for byte, so Git stores it once.
- `ledger-model.tsv` comes from a Python transcription of `NonIntegral.hs`. There was no GHC.
- `GenesisProtocolParams` and `GenesisCostModels` are named so nobody takes them for current values. Cost model arrays
  keep any length. Slot-specific overrides belong to `pkg/quirks`.
- `vectors/verdict-deviations.tsv` was made by a throwaway script from the differences I observed, with a reason attached by
  rule. The test fails on an unlisted difference and on a stale row. Change it only with a ledger source.
- The drafts take `network_tag` for vouchers. The ledger adds the magic when the node configuration says `RequiresMagic`
  (`NetworkMagic.hs`); Rust never does. Mainnet passes `.None`.

## Traps

- Type names: `std.bigint.BigInt`, not `std.BigInt`. `K.read_key(..)` on a type parameter is not built yet: write
  `let k: K = Key.read_key(..)?`. Functions take no `where` clause.
- A serde_json feature in the configs oracle, such as `arbitrary_precision`, changes how Pallas itself parses. Keep it bare.
- Aeson reads `7e0` as an integer and keeps the first of two equal keys. Byron's canonical JSON takes no exponents.
- Rust Pallas bugs found: every relay reads as `SingleHostAddr`; extra entropy is looked up under `hash` instead of
  `contents`; V3 cost model names 139 to 149 are wrong.

## Unverified

- Two mutations survive in `nonintegral.blood`: the 1000-iteration limits of `taylor_exp` and `ln_fraction` moved by one. I
  believe they change no result, because both series stop earlier. Not proved.
- No Haskell was run for `pow`, for precisions other than 34, or for any genesis file.
- That mainnet accepts `.None` as the voucher tag rests on the Rust test's known transaction, not yet run here.
- `systemStart`, address keys of `initialFunds` and the range of protocol versions are not checked, unlike the ledger.
