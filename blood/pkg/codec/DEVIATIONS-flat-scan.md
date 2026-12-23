# Deviations: Flat and the scanner

The reference for Flat is the library vendored in Plutus, `plutus-core/flat/src/PlutusCore/Flat`
(paths below start there). The test that pins the first five is `accepts and refuses what Rust
Pallas does, but for five faults`, next to the one named.

| | Rust Pallas 1.5.2 | Haskell | Here |
|---|---|---|---|
| Input after the final filler | `flat::decode` ignores it | `strictDecoder` fails with `tooMuchSpace` (`Decoder/Run.hs`); the ledger's `decodeViaFlatWith` goes through it | `Decoder.finish` fails; `a value must end exactly at the end of the input` |
| `word`/`int` over 64 bits | drops the high bits, or panics when the shift overflows in a debug build | `lastStep` fails (`Decoder/Strict.hs`). The conformance suite expects this of `constr-08` | fails with `IntegerOverflow`; `words fit 64 bits or fail`, `Haskell programs survive a round trip` |
| `char` over 21 bits or 0x10ffff | cut to 32 bits, any number of groups | `lastCharStep` fails (`Decoder/Strict.hs`) | fails with `BadChar`; `characters out of range` |
| `char` that is a surrogate | refused | accepted, a Haskell `Char` may be one | accepted by `char`; refused by `string`, whose `str` cannot hold it. Scripts use neither |
| `bool` at the end of the input | panics | fails | fails |
| `bits8(0)` at the end of the input | panics | reads nothing | reads nothing; `bits at every offset` |

Not from the reference: `natural` and `integer` stop at 8,388,608 groups (8 MiB). Haskell has no
limit. It is far above the size of any block, let alone a script.

## Scanner

It finds boundaries and does not validate, as in Rust: `5f 01 ff`, `bf 01 ff` and `9f c0 ff` have an
end, and the decoder behind it must refuse them. `scan` given a shorter buffer than before returns
`.None`; Rust underflows in the middle of a string. An array head that declares
2^64 - 1 items is Rust's own marker for an indefinite array, so there a break closes it and
`9b ff×8 ff` counts as a whole item; here the break is malformed (`scan waits on huge declared
counts`). `remove_prefix` beyond `position` traps, as in
Rust: it is the caller's own arithmetic, never the peer's input.

## Historical behaviour

- De Bruijn indices were read as a `Natural` and later as a `Word64`; Plutus 1.9.0.0 (2023-07-21)
  says so in `plutus-core/CHANGELOG.md`, and Note [DeBruijn Index serialization] in
  `PlutusCore/FlatInstances.hs` adds that a custom `Word64` reader stood in between, because of a bug
  in `flat` before 0.5.2. The Note holds that nodes did not change behaviour. The two differ on an
  index padded with zeros to more than ten groups, which a `Natural` reader takes. `unconfirmed`:
  the old source is not at hand, and no such script is known. We read as today's
  source does; that every script on chain passes it is not tested here.
- No rule here depends on the protocol version. Which builtins and terms a version allows is for the
  script decoder.
