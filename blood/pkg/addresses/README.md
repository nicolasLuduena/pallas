# pallas_addresses

Cardano addresses of every kind: Byron, Shelley payment and stake addresses, in bytes, bech32,
base58 and hex.

```blood
let a = pallas.addresses.Address.from_str("addr1vx2fxv2umyhttkxyxp8x0dlpdt3k6cwng5pxj3jhsydzers66hrl8")?
let v = pallas.quirks.decoder_version(.Babbage)
let out = pallas.addresses.Address.from_output(bytes, v)?
```

## Which decoder

The ledger has changed what it accepts, and the chain holds addresses it would refuse today.

| Reading | Call | Ledger counterpart |
|---|---|---|
| an output of a transaction or block | `Address.from_output(bytes, pallas.quirks.decoder_version(era))` | `fromCborBothAddr` |
| an output in a UTxO snapshot, any era | `Address.from_output(bytes, 0)` | `fromCborBackwardsBothAddr`, from `decShareCBOR` of `BabbageTxOut` |
| a new address, by today's rule | `Address.from_output(bytes, 9)` | `decodeAddr` |
| a withdrawal or reward account, any era | `StakeAddress.from_bytes(bytes)` | `decodeAccountAddress` |
| bytes or text of unknown age and kind | `Address.from_bytes`, `Address.from_str` | the version 0 rule, plus accounts |

Take the version from the era: a header may claim a later one (`HISTORY.md`, H-01 and H-02).
`from_output` by version, from `Cardano/Ledger/Address.hs` lines 466-500:

| Version | Eras | Bytes after the address | Pointer out of range |
|---|---|---|---|
| below 7 | up to Alonzo | dropped | becomes `0, 0, 0` |
| 7, 8 | Babbage | refused | becomes `0, 0, 0` |
| 9 and up | Conway on | refused | refused |

`OutputAddress.raw` and `ByronAddress.to_vec` hold the bytes as they came. For a Shelley address,
`to_vec` is what the ledger keeps: without the dropped bytes, with the rewritten pointer.
Pointers are never resolved to a stake credential here.

`base58` takes quadratic time. `ByronAddress.from_base58` stops at `MAX_BASE58_LEN`; bound other
untrusted input yourself.

See `PORTING.md` for what became of each Rust item and `DEVIATIONS.md` for the differences.

## Vectors

`oracle/addresses` writes all of `vectors/` except `goldens.txt`, which is its input. From there:

```sh
cargo run --bin oracle-addresses -- 1 1 ../../pkg/addresses/vectors
cargo run --bin chain -- ../../../test_data ../../pkg/addresses/vectors/chain.tsv
```

`mainnet_extra_bytes_tx.txt` was fetched from mainnet; the test checks its transaction id.
The first two arguments of the first command are a scale and a seed: raise them for a longer run.
