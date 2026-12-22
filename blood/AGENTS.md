# Pallas in Blood: porting rules

A Blood port of Pallas v1.5.2 (the Rust crates one folder up). The Rust stays as the test oracle.

## Truth, in order

1. The Cardano ledger: CDDL and Haskell source, official conformance and test vectors, CIPs, RFCs.
2. Pallas v1.5.2 behaviour, wherever the ledger is silent.

Where Pallas and the ledger disagree, follow the ledger and add an entry to that package's
`DEVIATIONS.md`: what Pallas does, what the ledger does (file and line), what we do, which test
pins it. Only record what you confirmed in the source. Note Blood-forced API differences there too.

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
