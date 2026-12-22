# pallas_codec

CBOR for the other packages: the port of the Rust crate `pallas-codec`. Namespace `pallas.codec`.

| File | Holds |
|---|---|
| `core.blood` | `Decoder`, `Error`, the `Cbor` trait, `decode`, `decode_full`, `to_vec`, scalars, `Vec`, `Option`, tuples |
| `utils.blood` | the wrappers of `utils.rs`: `KeyValuePairs`, `Set`, `KeepRaw`, `Bytes`, `Int`, ... |
| `fields.blood` | `ArrayFields` and `MapFields`, for record codecs |

`PORTING.md` maps every Rust item to its place here. `DEVIATIONS.md` lists where we follow the ledger and not Pallas.

## Choosing a type

- Byte strings are `Bytes`. `Vec<u8>` is a CBOR array of integers.
- `T / nil` is `Option<T>`: `null` only. `Nullable<T>` also takes `undefined`, which the ledger refuses.
- `{* k => v}` is `KeyValuePairs<K, V>`, also where Rust uses `BTreeMap`: it keeps order, duplicates and length form.
- `TagWrap<T, 258>` is `TagWrap<T, Tag258>`. For another tag, declare a type and give it `TagNumber`.
- Anything hashed is `KeepRaw<T>`. Change it with `set` or `edit`, which drop the stale bytes.

## Writing a record codec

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
| Array form | definite or indefinite | same | same |
| Elements left over | skipped | refused | `close` refuses, `skip_rest` skips |
| Optional element absent | `None` | refused, `null` is written | `next<Option<T>>` refuses, `next_or_none` reads `.None` |
| Unknown map key | skipped | refused | the `_` arm: `fail d.unknown_key(key)`, or `d.skip(data)?` |
| Repeated map key | last one wins | refused | `next_key` refuses |
| Required field absent | refused | refused | `require` refuses |
| Tuple `(A, B)` | definite, exact size | same below protocol version 12 | same |

Use the ledger's rule for ledger types. Use the lenient one only for types the ledger does not
define, such as mini-protocol messages, where a newer node may add fields. Ledger sources:
`cardano-ledger-binary`, `Decoding/Coders.hs` (`decodeSparse`, `applyField`) and
`Decoding/Decoder.hs` (`decodeRecordNamed`, `decodeRecordSum`, `matchSize`).

## Sets and duplicates

Decoders do not know the protocol version, so `Set` keeps what was written, duplicates included,
and the caller applies the rule for its era:

| Protocol version | Tag 258 | Duplicates in a set | Duplicate map keys |
|---|---|---|---|
| 2 to 8 | refused | dropped | last one wins |
| 9 and up | optional | refused | refused |

(`decodeSet` and `decodeMap` in `Decoding/Decoder.hs`.) Exceptions, all in Alonzo's `TxWits.hs`:
from version 9 to 11 the witness sets of vkeys, bootstrap witnesses, native scripts and datums
still allow duplicates, and a duplicate redeemer key overwrites; from 12 these are refused too.

- `Set.decode_unique` and `NonEmptySet.decode_unique` refuse duplicates: transaction body fields from Conway on.
- `Set.has_duplicates`, `KeyValuePairs.has_duplicates`: to check after decoding.
- Before Conway, check `form.tagged` if tag 258 must be refused.

## Hostile input

No decoder reserves memory from a length header. `Decoder.skip` is iterative and stops at 65,536
levels. A recursive type must not decode itself through plain recursion.
