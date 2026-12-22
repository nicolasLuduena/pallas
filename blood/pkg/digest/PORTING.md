# Porting record

Pallas has no RIPEMD-160 or Keccak-256 of its own: amaru-uplc 0.1.0 calls cryptoxide for the
Plutus builtins.

| Rust | Item | Status |
|---|---|---|
| amaru-uplc `src/machine/runtime.rs:2957` | `Ripemd_160` via `cryptoxide::ripemd160` | replaced by `ripemd160` |
| amaru-uplc `src/machine/runtime.rs:773` | `Keccak_256` via `cryptoxide::sha3::Keccak256` | replaced by `keccak256` |
| amaru-uplc | conformance tests for both builtins | ported in `digest_tests.blood` |
