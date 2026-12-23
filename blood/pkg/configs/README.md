# pallas_configs

Reads the genesis files of the Haskell node. A port of `pallas-configs`, with one namespace per era:
`pallas.configs.byron`, `.shelley`, `.alonzo` and `.conway`.

```blood
let g = pallas.configs.shelley.from_file("mainnet-shelley-genesis.json")?
```

`from_file` needs `std.sys.Fs`. `from_json` takes a document already parsed by
`pallas.configs.parse_json`, and refuses a genesis that names injection files.

**A genesis holds starting values.** Updates have changed most parameters since, the cost models
included, and some networks needed exceptions at given slots. Take the values in force at a slot from
the ledger state. Nothing here applies updates or exceptions, and the types say so: `GenesisFile`,
`GenesisProtocolParams`, `GenesisCostModels`.

- Rationals come from the text of the file, never through a float: 0.05 is exactly 1/20.
- Cost models keep the length and order they were written with.
- `DEVIATIONS.md` lists where this follows the ledger instead of Rust Pallas, and what the ledger
  reads that this does not. `PORTING.md` maps every Rust item and test.

`oracle/configs` makes `vectors/` from Rust Pallas and `cost_model_names.blood` from Plutus.
