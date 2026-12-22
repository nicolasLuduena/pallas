# pallas_digest

`ripemd160` and `keccak256` (original 0x01 padding, not SHA3-256), as the Plutus builtins
`ripemd_160` and `keccak_256`. The Keccak sponge is `std`'s.

**Unaudited.** `vectors/lengths.txt` comes from `oracle/digest`: both digests for every length up
to 300 bytes, from the Rust `ripemd` and `sha3` crates.
