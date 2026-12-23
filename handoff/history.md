# history: what the chain really did

Owns `blood/HISTORY.md` (the catalogue, entries `H-nn`) and `blood/pkg/quirks` (`pallas.quirks`).

## State
- `84bec1b` landed earlier. `fa0fa75` (chain evidence, oracle) did not land: stopped while waiting for the lock.
- On the final tree: `blood check` passes for the whole workspace; `blood test 'pallas.quirks.*'` 29 of 29 (14 of them cached). Lint of `pkg/quirks`: 0 findings, run just before `fa0fa75`. All-package tests since `84bec1b`: not run.
- `oracle/quirks` built and ran against Pallas 1.5.2.

## Ready to land
Everything on `wip/history` after `84bec1b`: `fa0fa75` and the handoff commit.

## Broken or half done
Nothing broken.

## Evidence per entry
- **Chain bytes, tested in Blood**: H-01, 03 (mainnet; preprod votes only), 10, 11, 20, 22, 23, 24 (list form), 25, 28, 90 (preview block).
- **Chain bytes, by running patched Pallas**: H-33 (`c9628b37`: memory equals the transaction's only with a closed bound), H-60 at PV 10 (deposit present).
- **Chain bytes, by Python only**: H-04, 15, 29, 47, 48.
- **Haskell source or errata only**: the rest, notably H-60 at PV 9, 30 to 32, 34, 35, 39, 40 to 46, 61 to 71.
- **Unconfirmed**: section 12. None of it is behaviour.

## Dolos
No item is a real chain exception. Table in section 9.
- Derivable: `pointers`, `pre_conway_updates`, `pv9_drep_delegs`, `roll/hacks` cost models, era table, AVVM deletion, UTxO cost.
- API only: `minibf` genesis block and transactions, `null_active_stake`.
- Checked: all 7 mainnet and preprod pointers with a credential; the cost models against mainnet `b2a591ac` and preprod `b52f0228`; 6 update rows. `roll/hacks` is dead code. Not checked: preview pointers, 57 `pv9_drep_delegs` rows, other update rows.

## Next steps
1. Land.
2. validate: use the `quirks` predicates; they take the version from the parameters. Fix, not port, these Pallas bugs:
   - `to_plutus_data.rs:716,732` deposit always omitted; `:885` upper-only bound always open
   - `phase1/{alonzo,babbage,conway}.rs` `check_tx_ex_units` adds up duplicate redeemers
   - `utils.rs` `get_babbage_tx_size`, `get_conway_tx_size` one byte too many, `get_alonzo_comp_tx_size` one or two too few
   - `script_context.rs:960` panics on a zero quantity
   - no context for the redeemer of certificate 7; phase 2 ignores the cost models in the parameters
3. uplc: H-39 limits at PV 11, H-35 cost shapes per variant, H-28 missing parameters. `amaru-uplc` 0.1.0 lacks the limits.
4. addresses: `read_legacy_pointer_part`, `normalize_pointer`, trailing bytes before Babbage.
5. Lookups still open: section 11. First, a PV 9 V3 transaction with certificate 7 or 8. Ledger issue 4863 names block `b289955269c5e3eec0d8d0e0f2a59ceec0ff97856a190dced351a299f10f8663`; our indexer does not know it. Read the issue directly. Preview was never reachable.

## Decisions and why
- Decoder gates take `decoder_version(era)`, rules take the version in force: the node does the same (H-02).
- PV 11 argument limits start at 11 although today's source applies most of them always: older nodes had none.
- No testnet fork table, no `pv9_drep_delegs` table, no known-EBB table: unverified, or not needed by the port.
- `mainnet_major_at` exists for tests and tools; validation should be given the version.

## Traps
- The version in a header runs ahead of the ledger. `ifDecoderVersionAtLeast 10` or `11` never fires on a block.
- Dolos and its Blockfrost API are built on Pallas: hints. Only bytes that hash correctly are evidence.
- Several fixtures come from the retired testnet, which Haskell replays do not cover.
- `assert .Some(x) == y` parses as a method on `assert`: put the call first. A function cannot return a view of a const.
- Mainnet's cost vote uses an indefinite list: `Decoder.array` gives `.None`.

## Unverified
- Slots and block hashes in `vectors/*.tsv` come from the indexer; transaction hashes are recomputed.
- Epochs of PV 6 and 8 on preprod, everything on preview.
- The Pallas claims not listed under the oracle were read, not run.
- `cardano-sl` was not read.
