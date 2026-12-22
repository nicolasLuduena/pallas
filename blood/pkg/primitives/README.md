# pallas_primitives

Cardano ledger types with their CBOR codecs: the port of the Rust crate `pallas-primitives`.
Types every era shares are in `pallas.primitives`; each era has its own namespace below it,
`pallas.primitives.byron` and so on.

| File | Holds |
|---|---|
| `framework.blood` | `ExUnits`, `ExUnitPrices`, `NetworkId`, `Nonce`, `PlutusScript`, `PoolMetadata`, `ProtocolVersion`, `Relay`, `StakeCredential`, `TransactionInput`, `VrfCert` |
| `rational.blood` | `RationalNumber` |
| `big_int.blood` | `BigInt`, `BoundedBytes` |
| `byron/wire.blood` | Byron's `ByteVec` and `Attributes`, and the readers for its strict CBOR |
| `byron/tx.blood`, `ssc.blood`, `update.blood`, `block.blood` | the Byron ledger types |

`vectors/` is written by `oracle/primitives` from Rust Pallas and the ledger's golden files.

`PORTING.md` maps every Rust item and test to its place here. `DEVIATIONS.md` lists where we follow
the ledger and not Pallas.

## Names Rust has as aliases

Blood has no type aliases. Write the type on the right.

| Rust | Here |
|---|---|
| `AddrKeyhash`, `PolicyId`, `PoolKeyhash`, `ScriptHash` | `pallas.crypto.Hash28` |
| `DatumHash`, `VrfKeyhash` | `pallas.crypto.Hash32` |
| `AssetName`, `Genesishash`, `GenesisDelegateHash`, `IPv4`, `IPv6`, `PoolMetadataHash`, `RewardAccount` | `pallas.codec.Bytes` |
| `Coin`, `Epoch`, `MetadatumLabel` | `u64` |
| `TransactionIndex` | `u32` |
| `Port` | `u16` |
| `DnsName` | `str` |
| `CostModel` | `Vec<i64>` |
| `UnitInterval`, `PositiveInterval` | `RationalNumber` |
| `Metadata` | `pallas.codec.KeyValuePairs<u64, Metadatum>` |

## Decoding and validating

Decoders accept what some protocol version accepted, and refuse only what no version did. Limits
that changed over time, such as the length of a pool's URL, are left to the validator; the type's
doc says so.

## Byron

`Block` and `EbBlock` are the second element of what is stored: `[1, block]` and `[0, boundary block]`,
so decode `(u16, Block)`. A header's hash is over `[1, header]` or `[0, header]`, a transaction's id
over `TxPayload.transaction.raw_cbor()`.
