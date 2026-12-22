# pallas_bech32

Bech32 (BIP-173), Bech32m (BIP-350), the CIP-5 prefixes and CIP-14 asset fingerprints.
`decode` has no length limit, as CIP-19 asks; `decode_limited(text, BIP173_MAX_LEN)` restores 90.

See `PORTING.md` for what became of each Rust item and `DEVIATIONS.md` for differences. To
regenerate `vectors/*_diff.tsv`: `cargo run -- 2000 1 ../../pkg/bech32/vectors` in `oracle/bech32`.
`vectors/cip5_prefixes.txt` is the first column of the CIP-5 tables, without repeats.
