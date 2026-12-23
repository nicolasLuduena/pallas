# Handoff: codec

Branch `wip/codec`. Owns `blood/pkg/codec/` except `flat/` and `scan.blood`, which are agent `flat`'s.

## State

- Last code commit: `b7ee54c`, rebased on `blood-rewrite` at `274df40`.
- `blood check`: passes on `b7ee54c`.
- Tests on `b7ee54c`: `blood test pkg/codec pkg/primitives pkg/network2 pkg/quirks pkg/kes pkg/vrf --skip-tag slow` gave
  picked=301 passed=301 failed=0 (159 from cache). The whole suite was not run on this commit: its landing was stopped by the freeze.
- Already on `blood-rewrite`: `utils.blood`, `fields.blood`, `derive.blood`, `tree.blood`, their tests, README, PORTING, DEVIATIONS.

## Ready to land

`c616050` and `b7ee54c`, together. **The `Decoder.skip` break fix has NOT landed.** It is in `c616050`.

Before it, `skip` steps over a CBOR break like minicbor, so `81 ff` and `a1 01 ff` pass as items. After it, `skip` takes exactly
the well-formed items of RFC 8949, and `Decoder.take_break` and `Decoder.break_code` read breaks.

Code that still relies on the old behaviour:

- `wip/network`, `pkg/network/wire.blood:34` (`at_break`): use `d.take_break(data)?`. Line 41 (`skip_item`) works either way;
  its guard and comment become redundant.
- Every other branch has the old `network2/wire.blood`, `network2/protocol/leiosfetch.blood`, `primitives/rational.blood` and
  `primitives/byron/wire.blood` only through their shared base. My commits fix those, so a rebase brings the fix.
  Expect conflicts in `leiosfetch.blood` (`wip/network2` moved the line to 195) and `byron/wire.blood` (`wip/byron` rewrote
  `list` with `ArrayFields`: keep theirs).
- I searched non-test files for this. Tests in other branches may skip a break too; they fail loudly.

## Broken or half done

- `scan.blood` against `skip`: the agreement test is written but not in the package, because `scan.blood` is only on `wip/flat`.
  It is `handoff/codec-scan-agree.txt`. It passed in a scratch copy with `wip/flat`'s scanner: all 331,776 four-byte strings
  over 24 initial bytes, and every well-formed input of `vectors/wire.txt`.

## Next steps

1. Land the two commits; run the full suite.
2. Fix `at_break` in `wip/network`.
3. Once `scan.blood` lands, append `handoff/codec-scan-agree.txt` to `pkg/codec/wire_tests.blood` (it uses `wire_lines`).
4. Merge `flat`'s `PORTING-flat-scan.md` and `DEVIATIONS-flat-scan.md` into the two package files.
5. Independent audit of `pkg/codec`; it has not had one.

## Decisions and why

- Decoders accept what any protocol version accepted and keep the evidence (`Set.form`, `has_duplicates`, `is_empty`,
  `PositiveCoin.is_zero`). Validators refuse by version. README has the tables.
- Record rules (exact array size, no unknown or repeated keys) are strict in the decoder: today's Haskell has no version gate
  on them, and it replays the chain from genesis.
- `Set` re-encodes in the form it came in; Pallas always writes tag 258. Equality ignores the form.
- Tuples accept both array forms, since the ledger does from version 12. Byron: `ArrayFields.open_definite`, or
  `@pallas.codec.Cbor(definite: true)`.
- `KeepRaw` fields are `priv`, so changes go through `set` and `edit`, which drop stale bytes. Reads work anywhere.
- The deriver refuses a type that contains itself, even through other types.

## Traps

- Drop is safe at any depth. `.clone()` and derived `Eq`, `Ord`, `Hash`, `Show` recurse for some shapes; dev builds crashed at
  16,384 levels for `Eq`. Use `tree.blood`.
- Call a generic trait as `TreeDecode.begin<T>(..)` with the result annotated, not `T.begin(..)`.
- Array literals passed to generic functions need the type written: `Set.from_vec<u64>([1])`.
- Names inside `quote { }` are renamed; use `std.meta.Step.Let` for locals shared between quotes.
- The `cbor` package refuses an array header longer than the input at once, so a short array may fail with `UnexpectedEof`.
- Do not edit the worktree while `land.sh` runs: it tests the working tree but lands the commit.

## Tools

- `blood/oracle/codec` writes `vectors/wire.txt` (12,001 inputs, 31 readers, plus an RFC 8949 check). Rerunning it gave the same file.
- `handoff/codec-mutate.py`: 31 of 32 mutations were killed; the survivor was a redundant check, since removed. Run on the code
  before `b7ee54c`. It has scratch paths to change and works on a copy.

## Unverified

- That no on-chain value nests past 16,384 levels rests on the mainnet `maxTxSize`; testnets were not checked.
- "Replays from genesis" is reasoning from the source, not a replay I ran.
- Deep `.clone()` was tested only on an 8 MiB main stack.
- The deriver was checked by hand for compile-time refusals; Blood tests cannot pin those.
