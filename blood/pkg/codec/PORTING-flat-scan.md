# Porting: `scan.rs` and `flat/`

Source: `pallas-codec` v1.5.2. Tests are named as in Rust or by what they check.

## `src/scan.rs` → `scan.blood`

| Rust | Status | Blood |
|---|---|---|
| `MAX_NESTING` | ported | `MAX_NESTING` (65,536, `4 * MAX_DECODE_DEPTH`) |
| `ScanError` | ported | `ScanError` |
| `Scanner`, `scan`, `position`, `at_boundary`, `remove_prefix`, `shrink_to_fit`, `capacity` | ported | same names; `Scanner.new()` for `default()` |
| `Scanner: Clone` | ported | built in |

All 17 tests are ported in `scan_tests.blood`. `scanning_is_linear_in_the_input` has no clock: a
quadratic scanner would need some 5e11 steps there and hang. Added: `waits on huge declared counts`
covers all four major types and the doubling of map counts, `given less than before waits`, 4,000 hostile inputs
against Rust (`vectors/scan.txt`), byte-by-byte over all 72 blocks and three immutable-database
chunks, every split point of every block.

## `src/flat/` → `flat/`

| Rust | Status | Blood |
|---|---|---|
| `mod.rs`: `encode`, `decode`, `Flat` | replaced | `Encoder.new` … `Encoder.finish`, `Decoder.new` … `Decoder.finish`; the caller names the type's own reader and writer |
| `en::Encode`, `de::Decode` and their impls (`bool`, `u8`, `isize`, `usize`, `char`, `BigInt`, strings, bytes, `Box`, `Filler`) | replaced | one method per type below |
| `filler::Filler`, `length`, `into_next` | replaced | `Decoder.filler`, `Encoder.filler`. The Rust value carries nothing: it always decodes to `FillerEnd` and encodes the same whatever its length |
| `zigzag::ZigZag` for `isize`/`usize` | ported | `zigzag`, `unzigzag` |
| `zigzag::ZigZag` for `BigInt`/`BigUint` | ported | `zigzag_big`, `unzigzag_big` |
| `Decoder::{new, bool, u8, bytes, char, string, utf8, filler, word, bits8}` | ported | same names; `data` is passed to each |
| `Decoder::{integer, big_integer, big_word}` | ported | `int`, `integer`, `natural` |
| `Decoder::decode_list_with` | ported | `list` |
| `Decoder::decode_list_with_debug` | missing | collects a log for debugging; nothing in Pallas calls it. `list` with a closure that logs does the same |
| `Decoder` fields `buffer`, `used_bits`, `pos` | replaced | `at_bit`, `remaining` |
| `Encoder::{new, u8, bool, bytes, char, string, utf8, word}` | ported | same names |
| `Encoder::{integer, big_integer, big_word}` | ported | `int`, `integer`, `natural` |
| `Encoder::bits` | ported | `bits8`; fails on a value too wide, where Rust writes over its neighbours |
| `Encoder::encode_list_with` | ported | `list` |
| `Encoder::byte_array` | replaced | `bytes`, which aligns first; without that it could only fail |
| `Encoder::buffer` | replaced | `finish` |
| `de::Error`, `en::Error` | replaced | one `Error { at_bit, fault }`; `UnknownTermConstructor` is a `Message` from the type being read |

| Rust test | Blood test (`flat/flat_tests.blood`) |
|---|---|
| `big_word_matches_the_reference_encoding` | `naturals match the reference encoding`, all 4,023 numbers at all 4 offsets |
| `big_word_decodes_trailing_zero_groups` | `redundant zero groups` |
| `deep_filler_length_and_into_next` | not ported, with the type it tests; a long filler is in `byte string blocks` |
| `encode_bool`, `encode_u8`, `encode_filler` | `bool, byte and filler` |
| `encode_isize`, `encode_usize`, `encode_char`, `encode_string`, `encode_vec_u8`, `encode_big_vec_u8`, `encode_arr_u8`, `encode_big_arr_u8`, `encode_boxed`, `encode_bigint` | `values survive a round trip` |
| `zigzag`, `zagzig` | `zigzag both ways and against big integers` |

Beyond Rust: the Haskell library's own vectors, 389 encodings and 4,888 decodings, accepted or
refused, by Rust Pallas (`oracle/codec_flat`), and 1,840 programs written by the Haskell tools,
among them 89 mainnet validators, read and written back to the same bytes (`corpus_tests.blood`).

## Slow tests

`@tag("slow")`; each has a quicker sibling in the default run.

| Test | Sibling |
|---|---|
| `scan every split point of every block` | `scan every split point of small blocks`, `scan finds the end of every block` |
| `scan every split point of the genesis block` | the same |
| `large Haskell programs cut at every byte are refused` | `Haskell programs cut at every byte are refused` |
