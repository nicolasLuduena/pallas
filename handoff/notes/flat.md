# Handoff: `flat` (Flat codec and CBOR scanner, package `pallas_codec`)

## State
- Branch `wip/flat`, rebased on `blood-rewrite` 274df40. The last code commit is 940b500; this file is the commit after it.
- On 940b500: `blood check` passes; `blood test pkg/codec --skip-tag slow` gives picked=112 passed=112 failed=0
  (35 executed, 77 cached). It covers the whole codec package, not only my part.
- Slow tests (3, `@tag("slow")`): **not run on 940b500**. Results seen on earlier states of the same scanner code:
  - `slow.sh pallas.codec`: `2617441+dirty exit=0 secs=655 picked=3 executed=3 passed=3`. Dirty tree in mid-rebase, so
    it does not count as the run on the landed commit.
  - every split point of 71 blocks: 70 s release, 317 s dev, on a shared, loaded 2-core machine.
  - every split point of the genesis block (648,087 bytes, 21,617 heads): 326 s release, passed.
- A first Flat version is already in `blood-rewrite` (dbd20e4).

## Is the scanner quadratic?
No, the test is. It scans the block afresh for each of 648,088 cuts, some 14e9 steps. The scanner reads each byte once:
`scan is linear in the input` feeds 1 MiB one byte at a time in 285 ms (dev), and three chunks of 3.1 MB in all take 740 ms.

## Ready to land
All commits on the branch, in order. My last `land.sh` was stopped during its test run, so the full workspace suite has
**not** been seen to pass on this branch.

## Broken or half done
Nothing known.

## Next steps
1. Land the branch.
2. Run `blood test --all-reaching --tag slow --release --timeout 3600 -k pallas.codec` on the landed commit; record it.
3. The independent audit with mutations has not happened.
4. The Plutus engine should use `pallas.codec.flat`: `natural` for version numbers, `word` for indices and constr tags,
   `bits8` for tags, `finish` at the end. Bounding term depth is the engine's job.

## Decisions and why
- Every `Decoder` method takes `data`, like `core.blood`; the cursor is a `Copy` bit offset.
- `list` needs its types named: `d.list<u8, Error>(data) { mut d => .. }`. A closure type can only forward `fails E`.
- `natural`/`integer` stop at 8,388,608 groups; Haskell has no limit. Numbers go through hex because that is the only linear
  way into `std.bigint.BigInt`.
- `Encoder.bits8` fails on a value too wide; Haskell stops, Rust corrupts neighbours.
- `scan` does not validate, as in Rust. `remove_prefix` past `position` traps, as in Rust.
- Rust items replaced or missing are in `PORTING-flat-scan.md`: the traits and the `Filler` type are replaced,
  `decode_list_with_debug` is missing.

## Disagreements with Pallas (`DEVIATIONS-flat-scan.md`)
- Pallas ignores input after the final filler; Haskell's `strictDecoder` refuses it.
- Pallas drops high bits of a word over 64 bits, or panics; Haskell refuses. Conformance `constr-08` pins it.
- Pallas panics on `bool` and `bits8(0)` at the end of input, and takes characters that are too wide.
- Pallas's scanner takes an array head of 2^64-1 items for an indefinite one, so a break ends it. Confirmed by running it
  (`oracle/codec_flat/src/bin/marker.rs`).

## Traps
- `land.sh | tail` hides its exit code. Read the log for `landed`.
- A test title shares the namespace: `test "zigzag"` clashes with `fn zigzag`.
- The type is `std.bigint.BigInt`; `std.BigInt` does not exist.
- `try` on a call with several failure types needs `try { .. } catch`, not `try f()`.
- No Blood compiler bug met.

## Evidence
1,840 programs written by the Haskell tools (89 mainnet validators): 1,838 come back byte for byte, the other two must be
refused and are. Rust differential: 389 encodings, 4,888 decodings, 4,000 scans. I tried 26 mutants of my own; two survivors
led to new tests, one is equivalent (`major == 7 &&` in `Scanner.scan`).

## Unverified
- The old `flat` `Word64` bug (before 0.5.2) and the `Natural` index reader: known from Plutus's changelog and notes only.
- That every script on chain passes the strict trailing-input rule: the 89 validators do, nothing wider was tried.
