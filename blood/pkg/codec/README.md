# pallas_codec

CBOR for the other packages: the port of the Rust crate `pallas-codec`. Namespace `pallas.codec`.

| File | Holds |
|---|---|
| `core.blood` | `Decoder`, `Error`, the `Cbor` trait, `decode`, `decode_full`, `to_vec`, scalars, `Vec`, `Option`, tuples |
| `utils.blood` | the wrappers of `utils.rs`: `KeyValuePairs`, `Set`, `KeepRaw`, `Bytes`, `Int`, ... |
| `fields.blood` | `ArrayFields` and `MapFields`, for record codecs |
| `derive.blood` | `@derive(pallas.codec.Cbor)` |
| `tree.blood` | recursive types without recursion: `decode_tree`, `fold_tree`, `walk_tree`, `cmp_tree`, ... |
| `scan.blood` | `Scanner`: where an item ends in a buffer still growing |
| `flat/` | namespace `pallas.codec.flat`: the bit-level format of Plutus scripts |

`PORTING.md` maps every Rust item to its place here. `DEVIATIONS.md` lists where we follow the ledger and not Pallas.
Both have a sibling ending in `-flat-scan.md` for the last two rows.

## Choosing a type

- Byte strings are `Bytes`. `Vec<u8>` is a CBOR array of integers.
- `T / nil` is `Option<T>`: `null` only. `Nullable<T>` also takes `undefined`, which the ledger refuses.
- `{* k => v}` is `KeyValuePairs<K, V>`, also where Rust uses `BTreeMap`: it keeps order, duplicates and length form.
- `TagWrap<T, 258>` is `TagWrap<T, Tag258>`. For another tag, declare a type and give it `TagNumber`.
- Anything hashed is `KeepRaw<T>`. Change it with `set` or `edit`, which drop the stale bytes.

## Writing a record codec

### Derived

Most ledger records and sums need no hand-written codec:

```blood
/// An array: `[id, index]`.
@derive(Eq, Show, pallas.codec.Cbor)
pub struct Input {
    pub id: pallas.codec.Bytes
    pub index: u64
}

/// A map: `{0: inputs, ? 3: ttl}`. An `Option` field is left out when `.None`.
@derive(Eq, Show, pallas.codec.Cbor)
pub struct Body {
    @pallas.codec.Cbor(key: 0) pub inputs: pallas.codec.Set<Input>
    @pallas.codec.Cbor(key: 3) pub ttl: Option<u64>
}

/// A sum: `[0] / [2, input, u64]`.
@derive(Eq, Show, pallas.codec.Cbor)
pub enum Cert {
    @pallas.codec.Cbor(tag: 0) Stop
    @pallas.codec.Cbor(tag: 2) Register(Input, u64)
}

/// A bare number: `0 / 1`.
@derive(Copy, Eq, Show, pallas.codec.Cbor)
@pallas.codec.Cbor(plain: true)
pub enum Network {
    @pallas.codec.Cbor(tag: 0) Testnet
    @pallas.codec.Cbor(tag: 1) Mainnet
}
```

It applies the ledger's rules from the table below: exact arrays, `null` written for an absent
array element, no unknown and no repeated map keys. `@pallas.codec.Cbor(definite: true)` on the
type also refuses indefinite arrays: use it for Byron. A type that contains itself is refused at
compile time; decode it with `decode_tree`.

Write the codec by hand when an array has optional trailing elements, a tag, a choice by CBOR
type, or a rule that needs `skip_rest`.

### Array records: `[id, index]`

```blood
impl Cbor for Input {
    fn encode(x: Self, mut e: cbor.Encoder) {
        e.array(2)
        Cbor.encode(x.id, mut e)
        Cbor.encode(x.index, mut e)
    }
    fn decode(mut d: Decoder, data: [u8]) -> Self fails { Error } {
        let a = ArrayFields.open(mut d, data)?
        let id: Bytes = a.next(mut d, data)?
        let index: u64 = a.next(mut d, data)?
        a.close(mut d, data)?
        Input { id: move id, index }
    }
}
```

An enum with its index first (`#[cbor(flat)]`, `decode_flat_enum!`) is the same: read
`let tag: u64 = a.next(..)?`, `match` on it, read the variant's fields, and `close` once at the end.
An unknown tag must fail.

### Map records: `{0: inputs, ? 3: ttl}`

```blood
impl Cbor for Body {
    fn encode(x: Self, mut e: cbor.Encoder) {
        e.map(1 + present(x.ttl))
        encode_field(mut e, 0, x.inputs)
        encode_optional(mut e, 3, x.ttl)
    }
    fn decode(mut d: Decoder, data: [u8]) -> Self fails { Error } {
        let inputs: Option<Set<Input>> = .None
        let ttl: Option<u64> = .None
        let m = MapFields.open(mut d, data)?
        while m.next_key(mut d, data)? is .Some(key) {
            match key {
                0 => { inputs = .Some(Cbor.decode(mut d, data)?) }
                3 => { ttl = .Some(Cbor.decode(mut d, data)?) }
                _ => fail d.unknown_key(key)
            }
        }
        Body { inputs: d.require(move inputs, "inputs")?, ttl }
    }
}
```

From another package, qualify the names: `pallas.codec.Cbor`, `pallas.codec.ArrayFields`.
`fields_tests.blood` holds both examples with their tests.

### Which rule applies

| | minicbor derive (Pallas) | Ledger | Here |
|---|---|---|---|
| Array form | definite or indefinite | same; Byron definite only | `open`; `open_definite` for Byron |
| Elements left over | skipped | refused | `close` refuses, `skip_rest` skips |
| Optional element absent | `None` | refused, `null` is written | `next<Option<T>>` refuses, `next_or_none` reads `.None` |
| Unknown map key | skipped | refused | the `_` arm: `fail d.unknown_key(key)`, or `d.skip(data)?` |
| Repeated map key | last one wins | refused | `next_key` refuses |
| Required field absent | refused | refused | `require` refuses |
| Tuple `(A, B)` | definite | definite; either form from protocol version 12 | either form |

The ledger rules in this table have no version gate in today's source (`cardano-ledger-binary`,
`Decoding/Coders.hs`: `decodeSparse`, `applyField`; `Decoding/Decoder.hs`: `decodeRecordNamed`,
`decodeRecordSum`), and today's node replays the chain from genesis with it. So they hold for old
blocks as well, and a decoder may apply them. Check that the type you port really goes through these
helpers. Use the lenient rule for types the ledger does not define, such as mini-protocol messages,
where a newer node may add fields.

## Decoding and validating are separate

Many ledger rules depend on the protocol version, and a `Decoder` does not know it. So:

- **The decoder accepts whatever some protocol version accepted**, and keeps what tells the versions apart.
- **The validator refuses**, given the version and the field.

Rejecting in a decoder is only right when no version ever accepted the input. What a validator can ask:

| Evidence | Ask |
|---|---|
| Tag 258 written, array indefinite | `Set.form`, `NonEmptySet.form` |
| Repeated items or keys | `has_duplicates` on `Set`, `NonEmptySet`, `KeyValuePairs`, `NonEmptyKeyValuePairs` |
| Empty although "non-empty" | `is_empty` |
| Zero although "positive" | `PositiveCoin.is_zero` |
| Anything else about the bytes | `KeepRaw.raw_cbor` |

The rules themselves, by protocol version (`decodeSet`, `decodeMapByKey` in `Decoding/Decoder.hs`):

| Version | Tag 258 | Repeated set items | Repeated map keys | Order and form |
|---|---|---|---|---|
| 1 | required | refused | refused | strictly ascending, definite |
| 2 to 8 | refused | dropped | last one wins | any |
| 9 and up | optional | refused | refused | any |

Not every field follows that table. In Alonzo's `TxWits.hs`:

| Witness field | 2 to 8 | 9 to 11 | 12 and up |
|---|---|---|---|
| vkeys, bootstrap, native scripts, datums | untagged, may be empty, repeats dropped | tag optional, not empty, repeats dropped | tag optional, not empty, repeats refused |
| Plutus scripts | untagged, may be empty, repeats dropped | tag optional, not empty, repeats refused | same |
| redeemers | array, may be empty | array or map, not empty, last repeat wins | map only, not empty, repeats refused |

## Hostile input

No decoder reserves memory from a length header. `Decoder.skip` is iterative and stops at 65,536
levels. It refuses a break: read an indefinite array by hand with `while !d.take_break(data)? { .. }`.

### Recursive types

Native scripts, Plutus data and metadata nest as deep as the input says. For such a type:

- **Decode** with `decode_tree_with_max_depth(mut d, data, MAX_DECODE_DEPTH)`, implementing
  `TreeDecode<B>`. `B` is the partly built node; it can be the type itself.
- **Encode** with `walk_tree`, implementing `IndexedNode`.
- **Compare** by writing `Eq` and `Ord` with `eq_tree` and `cmp_tree`. Do not derive them, nor `Hash`
  and `Show`: derived code recurses once a level when children sit in pairs or behind another struct,
  and crashes in a dev build well before 16,384 levels.
- **Copy** with `fold_tree`. `.clone()` cannot be replaced and recurses; at 16,384 levels it fits in an
  8 MiB stack (tested), but not in a thread with a small one.
- **Drop** needs nothing: Blood frees nested values without recursion (tested at 400,000 levels).

`tree_tests.blood` has a complete example of each.
