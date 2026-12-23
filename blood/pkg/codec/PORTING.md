# Porting table

Source: `pallas-codec` of Pallas v1.5.2.

## `src/lib.rs`

| Item | State |
|---|---|
| re-export of `minicbor` | replaced by `core.blood` over Blood's `cbor` package |
| `Fragment` | replaced by the `Cbor` trait |
| `#[derive(Encode, Decode)]` of `minicbor-derive` | replaced by `@derive(pallas.codec.Cbor)`, `derive.blood`, with the ledger's rules |
| `codec_by_datatype!` | replaced: Blood has no macros. Write `match d.peek(data)?` by hand, as `Thing` in `utils_tests.blood` does |
| test `roundtrip_codec_by_datatype` | "a choice by datatype round-trips" |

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

| Item | State |
|---|---|
| `MAX_DECODE_DEPTH`, `Arity`, `TreeDecode`, `decode_tree`, `decode_tree_with_max_depth` | ported, `tree.blood`; the builder is a type parameter |
| `IndexedNode`, `fold_tree`, `walk_tree`, `eq_tree`, `cmp_tree` | ported |
| `Visit` | ported; `walk_tree` passes the node next to it |
| `map_tree` | ported; children are attached with a function, bottom up |
| `TreeNode` | replaced by `IndexedNode`, which covers it |
| `drop_children` | not needed: Blood drops nested values without recursion, tested |

| Rust test | Blood test |
|---|---|
| `decodes_mixed_definite_and_indefinite_lists` | "a tree decodes from definite and indefinite lists mixed" |
| `rejects_truncated_input` | "a truncated tree is refused at every byte" |
| `decodes_deep_nesting_on_a_small_stack`, `rejects_nesting_at_the_depth_cap`, `rejects_far_deeper_nesting_on_a_small_stack` | "nesting up to the cap decodes and one more level is refused" |
| `depth_cap_matches_the_mainnet_max_tx_size` | "the depth cap matches the mainnet max tx size" |
| `rejects_nesting_at_a_given_depth` | "nesting is refused at a given depth" |
| `decode_tree_has_no_depth_limit` | same name |
| `walks_mixed_shapes_in_order` | "a walk visits mixed shapes in order" |
| `walk_propagates_errors` | "a walk stops at the first failure" |
| `maps_mixed_shapes_positionally` | "a tree maps into another type by position" |
| `folds_children_in_order` | "a fold gets children in order" |
| `indexed_children_interleave_keys_and_values` | "indexed children give keys and values in turn" |
| `orders_like_a_derived_ord` | "trees order like a derived ord" |
| `compares_structure_and_node_data` | "trees compare by structure and node data" |
| `traverses_deep_nesting_on_a_small_stack` | the two tests "deep trees ..." and "deep maps ...": 400,000 levels on the normal stack, as Blood cannot set a thread's stack size |

## `src/scan.rs`, `src/flat/`

Ported by another agent; not covered by this table yet.
