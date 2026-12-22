# pallas_digest

`ripemd160` and `keccak256` (original 0x01 padding, not SHA3-256's 0x06), as the Plutus builtins
`ripemd_160` and `keccak_256`. RIPEMD-160 is written here; the Keccak-f[1600] sponge is `std`'s
public `std.crypto.keccak256`.

**Unaudited.** RIPEMD-160 has no secret-dependent branches or table indexes; its round tables
are indexed by the round number only.

Tests: the RIPEMD-160 authors' vectors (including a million `a`s), Plutus conformance cases for
both, the Keccak team's empty-input answer, and `vectors/lengths.txt` from `oracle/digest`, both
digests for every length 0 to 300, computed by RustCrypto and by cryptoxide (what amaru-uplc
uses), which agree.
