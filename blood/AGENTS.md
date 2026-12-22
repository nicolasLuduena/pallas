# Pallas in Blood: porting rules

A Blood port of Pallas v1.5.2 (the Rust crates one folder up). The Rust stays as the test oracle.

## Truth, in order

1. What the chain contains. A block or transaction a real network adopted is valid under the rules
   of its time, whatever a spec says.
2. What the Haskell node did at that protocol version, on that network, at that slot: ledger and
   consensus source, including bugs it preserves on purpose.
3. Official conformance and test vectors, then CDDL, CIPs and RFCs. CDDL describes the intended
   format of an era; decoders have accepted more, or less, than it says.
4. Pallas v1.5.2 behaviour, wherever all of the above are silent.

Where Pallas and the ledger disagree, follow the ledger and add an entry to that package's
`DEVIATIONS.md`: what Pallas does, what the ledger does (file and line), what we do, which test
pins it. Only record what you confirmed in the source. Note Blood-forced API differences there too.

## History matters

The rules changed over time, and not only at era boundaries. For every rule or decoder you port, ask:

- Does it depend on the **protocol version**? Look for `pvMajor`, `hardfork*`, `natVersion @n`,
  `ifDecoderVersionAtLeast`. Era alone is not enough: Conway spans versions 9, 10 and 11, and
  version 9 has bugs that must be reproduced. Take the protocol version as a parameter; never
  assume the latest.
- Is there an **exception for one block, slot, epoch, transaction or network**? It goes in
  `pkg/quirks`, once, with its source, never inline as a bare constant.
- Is the current source **stricter than the past**? A decoder that rejects something already on chain
  is wrong. Decoding is lenient where history needs it; strictness belongs to validation at a version.

`HISTORY.md` is the catalogue. Add what you find, with a source for every entry. Do not add one from
memory: an entry nobody can trace is marked `unconfirmed` and does not change behaviour.

## Layout

One package per crate: `pkg/<name>`, package `pallas_<name>`, namespace `pallas.<name>`.
Tests sit beside the code in `*_tests.blood`. Run every command from this folder; tests reach
the shared vectors at `../test_data/`.

## Conventions

- CBOR goes through `pallas.codec`: `Cbor` trait, `Decoder`, `Error`, `KeepRaw`. The wire form a
  value came from must survive (indefinite lengths, non-minimal integers, tag 258, duplicates).
- Input is hostile. No decoder may trap, recurse without a bound, or reserve memory from a length
  header. Failing is `fail`, never `assert`.
- Pure Blood: no FFI, no C. Check `std` and Blood's own packages before writing something new.
- Unaudited crypto: say so in the package README. Verification must be strict; secret-dependent
  branches and indexing are to be avoided and, where they remain, documented.
- Names follow the Rust ones in Blood style. No stubs that pretend to work: an unported item is
  listed in the package README, not faked.
- Port the Rust tests too. A test that only passes because its expectation was copied from our own
  output proves nothing; expectations come from the ledger, a spec, or Rust Pallas.
