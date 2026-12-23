# pallas_quirks

Where the chain did not follow the rule as it is written today: gates on the protocol version, decoder
strictness per era, and the cases a node hard-codes. `../../HISTORY.md` is the catalogue, with the
sources; every comment here names its entry (`H-nn`). There is no Rust crate behind this package.

```blood
let v = pallas.quirks.decoder_version(.Alonzo)            // 5
pallas.quirks.witnesses_refuse_duplicates(v)              // false
pallas.quirks.requires_disjoint_reference_inputs(10)      // true: versions 9 and 10 only
pallas.quirks.mainnet_major_at(39_916_800)                // 5
```

| File | Takes | Holds |
|---|---|---|
| `protocol.blood` | the major version in force | ledger and consensus rules |
| `decoder.blood` | `decoder_version(era)` | what CBOR decoders accept |
| `plutus.blood` | language and major version | builtins, semantics, limits, cost models |
| `pointer.blood` | bytes | pointer addresses that overflow |
| `networks.blood` | a slot | mainnet's hard forks |

Two versions are in play, and mixing them up is the easiest mistake to make. Blocks and transactions
are *decoded* at the first version of their era (H-02) and *validated* at the version in the ledger's
parameters. Neither is the version in a block's header (H-01).

Nothing marked unconfirmed in `HISTORY.md` is behaviour here. The predicates cover versions 0 to 12;
12 is Dijkstra as it stands in development.

`chain_tests.blood` checks the claims against blocks a network accepted, and `fetched_tests.blood`
against what we fetched into `vectors/`: `mainnet.tsv` and `preprod.tsv` have a transaction per line, with
slot, block hash, transaction hash and bytes, and `mainnet_forks.tsv` has the blocks around each hard
fork. The tests recompute every transaction hash; slots and block hashes come from an indexer. The rest of the tests pin the
tables to the Haskell source, by hand.

`oracle/quirks` runs Rust Pallas on the cases where it differs from the chain, with and without the
ledger's script contexts.
