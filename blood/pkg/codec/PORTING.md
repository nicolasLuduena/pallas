# Porting table

Source: `pallas-codec` of Pallas v1.5.2.

## `src/lib.rs`

| Item | State |
|---|---|
| re-export of `minicbor` | replaced by `core.blood` over Blood's `cbor` package |
| `Fragment` | replaced by the `Cbor` trait |
| `#[derive(Encode, Decode)]` of `minicbor-derive` | replaced by `@derive(pallas.codec.Cbor)`, `derive.blood`, with the ledger's rules |
| `codec_by_datatype!` | missing: Blood has no macros. Write `match d.peek(data)?` by hand |

## `src/utils.rs`

| Item | State |
|---|---|
| `SkipCbor<N>` | replaced by `Decoder.skip`: the Rust type prints a trace and its encoder is `todo!()` |
| `KeyValuePairs`, `NonEmptyKeyValuePairs`, `MaybeIndefArray`, `OrderPreservingProperties` | ported, `utils.blood` |
| `CborWrap`, `TagWrap`, `EmptyMap`, `ZeroOrOneArray` | ported, `utils.blood` |
| `Set`, `NonEmptySet`, `AnyUInt`, `PositiveCoin`, `NonZeroInt` | ported, `utils.blood` |
| `KeepRaw`, `AnyCbor`, `Nullable`, `Bytes`, `Int` | ported, `utils.blood` |
| `KeyValuePairs` to and from `HashMap` | missing: it loses order and duplicates. `get_view` looks a key up |
| `Nullable::map`, `Nullable::as_ref` | missing: a `match` does it. `into_option` and `from_option` are ported |
| `Int` to and from `i128` | missing: Blood has no `i128`. `from_i64`, `from_u64`, `to_i64`, `to_u64`, and `Show` over the full range |
| `decode_bytes_def_or_indef`, `decode_text_def_or_indef` | ported as `Decoder.bytes`, `Decoder.text` |
| `never_nil` | replaced: a hand-written codec writes every `Option` field, see README |
| `ArrayFields`, `decode_array`, `skip_array_rest` | ported as `ArrayFields`, `fields.blood`; `decode_by` is `step` |
| serde impls | missing: Blood has no serde |

| Rust test | Blood test |
|---|---|
| `decode_array_reads_either_length_form_to_its_end` | "the lenient reader stops at the end of the array" |
| `decode_array_refuses_an_array_without_a_required_field` | same |
| `a_never_nil_field_is_written_whether_or_not_it_holds_a_value` | "a nullable field is written whether or not it holds a value" |
| `a_never_nil_field_reads_as_none_when_the_array_ends_before_it` | "a nullable field reads as none when the array ends before it" |
| `decode_by_reads_the_next_element_with_the_given_decoder` | "a step guards an element read by hand" |
| `decode_by_refuses_an_array_without_its_element` | same |
| `keep_raw_retains_original`, doc example of `KeepRaw` | "keep raw retains original" |
| `keep_raw_fallbacks_to_encode` | "keep raw falls back to encode" |
| `keep_raw_clears_original_when_mutated` | "keep raw drops the original when changed" |
| `bytes_refuse_text_and_other_types` | "bytes refuse text and other types" |
| `bytes_decode_from_either_length_form` | "bytes decode from either length form" |
| `byte_string_reader_refuses_text_and_other_types` | "bytes refuse text and other types" |
| `text_string_reader_refuses_bytes_and_other_types` | "text refuses bytes and other types" |
| `length_form_readers_join_chunks` | "length form readers join chunks and stop at the end" |
| doc example of `AnyCbor` | "any cbor keeps one item for later" |

## `src/tree.rs`

In progress.

## `src/scan.rs`, `src/flat/`

Ported by another agent; not covered by this table yet.
