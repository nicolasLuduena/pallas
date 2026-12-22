# Where this package differs from Pallas v1.5.2

Ledger paths are relative to `libs/` in `cardano-ledger` at `03f4706`, with `core/` for
`cardano-ledger-core/src/Cardano/Ledger/` and `binary/` for
`cardano-ledger-binary/src/Cardano/Ledger/Binary/`.

None of the ledger rules below depends on the protocol version, so they hold for old blocks too.

## Following the ledger

| Item | Pallas | Ledger | Here | Test |
|---|---|---|---|---|
| Every record and sum | extra elements skipped | refused, `binary/Decoding/Decoder.hs:640` `decodeRecordNamed`, `:656` `decodeRecordSum` | refused | "a credential reads either length form", and the same check on each type |
| `RationalNumber` tag | any | 30, `binary/Plain.hs:159` `decodeRationalWithTag`, from `core/BaseTypes.hs:399` | 30 | "a rational refuses what the ledger refuses" |
| `RationalNumber` length | reads two integers whatever the header says, even past a short array | exactly two, same function | exactly two | same |
| `RationalNumber` with denominator 0 | kept when both fit `u64` | refused, same function | refused | same |
| `ExUnits` | any `u64` | at most the largest `i64`, `core/Plutus/ExUnits.hs:217` | as the ledger | "execution units fit an i64" |
| `TransactionInput.index` | any `u64` | 16 bits, `core/BaseTypes.hs:925` `TxIx` | 16 bits; the field stays `u64` | "a transaction input holds a 16-bit index" |
| `Relay` port | 32 bits | 16 bits, `core/BaseTypes.hs:700` `Port` | `u16` | "a relay refuses ports, addresses and variants the ledger refuses" |
| `Relay` addresses | any length | 4 and 16 bytes, `binary/Decoding/DecCBOR.hs:245` | as the ledger | same |
| `Nonce` | `[0, hash]` and `[1]` are read | refused, `core/BaseTypes.hs:580` | refused | "a nonce is neutral or a hash" |

## Lenient like Pallas

- URLs, DNS names and byte strings are read in either length form. The ledger refused the indefinite
  one until 1.9.0 of `cardano-ledger-binary`, read it from protocol version 12 in 1.9.0 and 1.10.0,
  and refuses it again in 1.10.2.0 (its `CHANGELOG.md`). Transactions written that way are on a
  public testnet: `../test_data/dijkstra-indef-bytes1.tx`.
- The sizes of URLs, DNS names, pool metadata hashes and VRF results are not checked.

## API differences forced by Blood

- `PlutusScript<const VERSION>` is `PlutusScript<V>`, with the version as a type: `PlutusV1` to `PlutusV4`.
- `ProtocolVersion` is a struct with its own codec, not a pair with a `decode_with` module.
- `Nonce` is an enum. Rust has a variant tag beside an optional hash, which can disagree.
- `VrfCert` names its fields `output` and `proof`.
- Serde impls are not ported.
