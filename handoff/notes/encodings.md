# Handoff: bech32, base58, addresses

Packages `blood/pkg/bech32` (`pallas.bech32`, `.cip5`, `.cip14`) and `blood/pkg/addresses`
(`pallas.addresses`, `.byron`, `.varuint`, `.base58`). Oracles: `blood/oracle/bech32`, `blood/oracle/addresses`.

## State
- All code is landed on `blood-rewrite`; the last landed commit is `c910265`. The commit after it on
  `wip/encodings` adds only this file, the oracle `Cargo.lock` files and `oracle/addresses/mutants.py`.
- At `c910265`, `land.sh` passed `blood check` and the whole suite: 589 passed, 0 failed, 0 refused.
  Mine are 57 tests in addresses and 20 in bech32. No slow tests.

## Ready to land
The commit holding this file (no `.blood` change). Nothing else.

## Broken or half done
Nothing known. Every Rust item and test is in each package's `PORTING.md`; none is missing.

## Next steps
1. Independent audit of both packages: it has not happened. Start at `payment_address` and
   `read_pointer` in `addresses.blood`, and the `Cbor` impls in `byron.blood`.
2. Repeat the long differential run (steps under Traps). It passed before the last refactor only.
3. Ask the owner of `HISTORY.md` to take two facts from the "Historical behaviour" section of
   `pkg/addresses/DEVIATIONS.md`: Conway accepts zero-padded pointers, and H-10 is on mainnet.
4. Callers (primitives, traverse, validate, txbuilder): use the decoders below.

## Decisions and why
- **Which decoder.** Outputs: `Address.from_output(bytes, pallas.quirks.decoder_version(era))`, the
  ledger's `fromCborBothAddr`. Below 7, trailing bytes are dropped and an out-of-range pointer becomes
  `0, 0, 0`; at 7 and 8 trailing bytes are refused; from 9 so are bad pointers. It refuses stake
  addresses. Snapshots: version 0. Withdrawals: `StakeAddress.from_bytes`, strict in every era.
  `Address.from_bytes` and `from_str` are the lenient rule plus stake addresses.
- Pass the era's decoder version, not the header's version, which can run ahead.
- `OutputAddress.raw` holds the original bytes; `address.to_vec()` is what the ledger stores.
  `ByronAddress` keeps its bytes and compares by them.
- `ByronAddress` cannot be built invalid: CRC, tag 24, key order, type and full consumption are checked.
- `Network` has two values, because the ledger refuses other header nibbles. `Pointer` is u32/u16/u16.
- `Address.network` is `.None` for Byron, as in Pallas; `ByronAddress.network` is the ledger's `getNetwork`.
- `from_bech32` does not compare prefix and network: CIP-19's own examples mismatch.
- Script hashes print as `script1...` (CIP-5), not Pallas's `addr_shared_vkh1...`.

## Traps
- Pallas's `varuint::read` stops in the middle of a number past 64 bits. Its bytes for such pointers
  are not evidence. `alonzo27.block` has one.
- Pallas's `TagWrap` ignores the tag number. Crate `base58` 0.2.0 reads at most 128 bytes; crate
  `bech32` 0.11.1 ignores padding bits.
- Base58 is quadratic: `ByronAddress.from_base58` caps its input, `base58.decode` does not.
- `x?` on an `Option` returns early and needs an `Option` return type; use `let .Some(v) = x else`.
- A free function and a method with the same name clash in a namespace (`argument_arity_mismatch`).
- Long run, from `blood/oracle/addresses`: `cargo run --bin oracle-addresses -- 12 99 DIR`, copy only
  `addr`, `text`, `pointer` and `base58` `_diff.tsv` over `pkg/addresses/vectors`, run
  `blood test pkg/addresses/diff_tests.blood --release`, then `git checkout` the vectors. The other
  two files have fixed row counts in their tests.
- The oracle stops with `panic` on any Pallas/ledger difference it has no reason for. Explain it from
  `Address.hs` before adding a label to `KNOWN`.

## Unverified
- No Haskell was run. The ledger columns come from `oracle/addresses/src/ledger.rs`, which I
  transcribed by hand; I also wrote the port, so a shared misreading is possible.
- The long run (39,865 byte and 18,000 text rows, seed 99) passed before the pointer code moved to
  `pkg/quirks`. After that only the committed rows ran (6,645 and 1,500).
- Mutation run: 43 of 44 mutants killed, the last one equivalent. Three were killed only after I added
  tests. `mutants.py` was edited for this commit and not rerun; its first three entries are stale.
- `chain.tsv` lacks blocks Pallas cannot decode, `conway8.block` and `dijkstra1.block` among them.
- `mainnet_extra_bytes_tx.txt`: the transaction id is checked by a test. Its slot, block and era come
  from Blockfrost as served by Dolos.
- `blood lint` was last run before the final edits; it had advice and `silent_catch` warnings in tests.
