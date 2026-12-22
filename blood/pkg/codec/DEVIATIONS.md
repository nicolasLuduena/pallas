# Where this package differs from Pallas v1.5.2

Ledger paths are relative to `libs/cardano-ledger-binary/src/Cardano/Ledger/Binary/` in
`cardano-ledger` at `03f4706`, unless they say otherwise.

## Following the ledger

| Item | Pallas | Ledger | Here | Test |
|---|---|---|---|---|
| Map records, repeated key | last one wins (minicbor derive) | refused, `Decoding/Coders.hs:565` `applyField` | `MapFields.next_key` refuses | "a map record refuses repeated, unknown and missing keys" |
| Map records, unknown key | skipped (minicbor derive) | refused, `Decoding/Coders.hs:158` `invalidField` | the codec's `_` arm refuses | same |
| Array records, extra elements | skipped | refused, `Decoding/Decoder.hs:640` `decodeRecordNamed` | `ArrayFields.close` refuses; `skip_rest` keeps the Pallas rule | "an array record must hold exactly its fields" |
| `CborWrap` | any tag; trailing inner bytes ignored | tag 24, whole string read: `decodeNestedCbor` in cardano-base `cardano-binary/src/Cardano/Binary/Deserialize.hs` | as the ledger | "cbor wrap reads tag 24 around exactly one item" |
| `TagWrap` | any tag | the tag is checked, `Decoding/Decoder.hs:892` `decodeSetTag` | the tag must match | "tag wrap reads the tag its type names and no other" |
| Tuples | definite arrays | either form from protocol version 12, `Decoding/DecCBOR.hs:298` `decodeTuple` | either form | "tuples are arrays of their exact size" |

## Keeping the wire form

| Item | Pallas | Here | Test |
|---|---|---|---|
| `Set`, `NonEmptySet` | always re-encode as tag 258 and a definite array | re-encode in the form they came in; `form` tells which; equality ignores it | "a set keeps its tag, length form and duplicates" |
| `AnyUInt` | `18 05` reads as `MajorByte(5)` and re-encodes as `05` | reads as `U8(5)` | "any uint keeps its width" |
| `OrderPreservingProperties` | an indefinite map reads as empty, and its entries are left unread | both forms are read; re-encodes as definite | "order preserving properties keep the order of a map" |

## Historical behaviour

Rules gated by protocol version are not applied when decoding; the README table "Decoding and
validating are separate" lists them with their sources. Where Pallas is lenient we are as lenient:

- `NonEmptySet` and `NonEmptyKeyValuePairs` keep an empty collection. Empty witness sets were valid
  below version 9 (`eras/alonzo/impl/src/Cardano/Ledger/Alonzo/TxWits.hs`, `setOrListWitsDecoder`).
- `PositiveCoin` keeps zero. Zero amounts were valid, and dropped, below version 9
  (`eras/mary/impl/src/Cardano/Ledger/Mary/Value.hs:347`, `decodeMultiAsset`).
- `NonZeroInt` refuses zero, as Pallas does. It is only for Conway and later, which start at version
  9; earlier eras mint with `i64`.
- `Bytes` and `str` read indefinite strings, as Pallas does. The ledger takes those only in
  metadata (`decodeMetadatum`) and Plutus data; `Decoder.definite_bytes` refuses them.

## API differences forced by Blood

- `Decoder` does not hold its input: every method takes the same `data`.
- `TagWrap<I, const T: u64>` is `TagWrap<T, N>`, with the tag number as a type (`Tag258`).
- Nothing derefs. Read `inner`, `items`, or the views `pairs()` and `items()`.
- `KeepRaw` owns its bytes instead of borrowing them, and changes only through `set` and `edit`.
- No serde impls.
