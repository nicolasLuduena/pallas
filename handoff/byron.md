# Handoff: byron (shared types and Byron, `blood/pkg/primitives`)

## State
- Branch `wip/byron`, rebased on `274df40`, which was the head of `blood-rewrite` at 00:37 UTC on 2026-12-23.
- Landed on `blood-rewrite`: `2926323` (rationals, credentials, relays, prices) and `e47b558` (Byron).
- **Metadatum, NativeScript and PlutusData have NOT landed.** `a594849` holds them (`a66f18d` before
  the rebase). `land.sh` had begun on it at the freeze and was stopped.
- On `403180a`, the code commit after it, `blood check` passes, and `blood test pkg/primitives` gave 107
  picked, 107 passed. The whole-workspace suite was not run on it.

## Ready to land
`a594849`, then `403180a`. Later eras (alonzo, babbage,
conway, dijkstra) wait on these.

## Broken or half done
Nothing known. The second mutation run was stopped after 21 of 49 mutants.

## Next steps
1. Rebase on `blood-rewrite`, run `blood check` and the full suite, land.
2. The codec is due to make `Decoder.skip` refuse a CBOR break. `rational.blood` ends its indefinite array
   with `peek` and `skip`: take the codec commit's version of that file if it conflicts, otherwise end the
   array with `take_break`. `byron/wire.blood` (`list`) and `plutus_data.blood` (`ConstrHead`) already go
   through `ArrayFields.close` and need nothing.
3. On a clean tree run `python3 blood/oracle/primitives/mutate.py LOG` (49 mutants; it edits sources in
   place and restores them, but not if killed). An earlier full run left four survivors: the tag 3 check
   and `vote`, `min_thd` got tests; the overflow guard in `map_arity` could not fail and was removed.
4. Eras use these types as they are; the README table says what each Rust alias stands for. Rust tests of
   `tests/stable_codec.rs` for later types belong to their eras.

## Decisions and why
- **Decoders take what some node version took**; validators ask `Metadatum.sizes_are_limited`,
  `plutus_data_is_bounded`, `Relay.addresses_are_exact`, `NativeScript.uses_time_locks`, `uses_guards`.
  See "Historical behaviour" in `DEVIATIONS.md`.
- **Byron is strict**: records definite and exact, lists indefinite, witness lists and maps definite.
  Today's node replays all of Byron with those rules. List forms are fixed, so fields are plain `Vec`s.
- Byron fields the node drops unread are `ByteVec`, of any length. `ssc_payload`, `dlg_payload` and
  `upd_payload` are `KeepRaw`, because header proofs hash them.
- **One `NativeScript` for every era**, guard included, instead of Rust's macro and two types.
- `Metadatum` keeps list length forms, and orders as the Haskell type does, not as Rust.
- Integers under tag 3 compare by value (`3(h'00')` is -1); Pallas has them off by one.
- Relay addresses with extra bytes are kept: nodes ignored them before Conway (HISTORY.md H-27).

## Traps
- No type aliases in Blood. Tuples need commas even at line ends. `copy` and `test` are reserved words.
- `priv fn Type.method` is visible in its own file only; use a free `priv fn` across files.
- To return `view Self` from an `IndexedNode`, match down to the `Vec` (`.Array(.Def(xs)) => xs[i]`);
  through a helper such as `items()` the checker reports `view_escapes`.
- `.clone()` recurses on deep values: use `deep_clone`.
- Byron seed certificates are `[key, epoch, signature, key]`; `byron.cddl` has another order.
- The oracle (`blood/oracle/primitives`) needs a cardano-ledger checkout for its golden files:
  `cargo run -- <cardano-ledger> ../../pkg/primitives/vectors`. It does not write
  `byron_mainnet_txs.txt`, which came from Ogmios (mainnet, 11 transactions, ids checked).
- `cardano-ledger` line numbers in `DEVIATIONS.md` are for commit `03f4706`.

## Unverified
- Deep values ran only on the default stack; Rust tests them on 128 KiB.
- The JSON of a Dijkstra guard script is our own invention.
- `Twit.ScriptWitness`, `BlockSig.Signature`, `BlockSig.LwdlgSig` and the `Other` forms follow the CDDL;
  the node refuses them, and no real sample exists. A validator must refuse them.
- Real update proposals and delegation payloads: only the ledger's golden files, plus empty payloads in
  the fixtures. Mainnet slots 73493 and 73494 hold Byron update data, but Ogmios gives no raw bytes for it.
- No independent audit has looked at this package yet.
