# Porting record

There is no wallet crate in Pallas v1.5.2. Its README links an old `examples/wallet` crate
(1.0.0-alpha.1, not a workspace member, its source still in `examples/wallet/`), and
`pallas-crypto` lists BIP-39 as unfinished. This package does BIP-39 and the Icarus master key.
Derivation, XPrv and XPub belong to `pallas_crypto` (`bip32.blood`, agent `crypto`).

| Rust (`examples/wallet/src`) | Item | Status |
|---|---|---|
| `hd.rs` | `Bip32PrivateKey::from_bip39_mnenomic` | replaced by `master_key`, which reads the phrase (`phrase_to_entropy`) and calls `XPrv.from_icarus` |
| `hd.rs` | `Bip32PrivateKey::generate_with_mnemonic` | replaced by `generate_phrase` then `master_key`. Pallas always makes 24 words and draws 64 unused random bytes; `generate_phrase` takes the length |
| `hd.rs` | `Bip32PrivateKey::generate`, `from_bytes`, `as_bytes`, `derive`, `to_public`, `chain_code`, `to_ed25519_private_key` | in `pallas_crypto`'s `XPrv` (`from_slice`, `expose_bytes`, `derive`, `public`, `expose_chain_code`, `key`) |
| `hd.rs` | `Bip32PublicKey` | in `pallas_crypto`'s `XPub` |
| `hd.rs` | `to_bech32` / `from_bech32` (`xprv`, `xpub`) | missing: not in this task; `pallas_bech32` has the codec |
| `hd.rs` | test `mnemonic_roundtrip` | ported: "generated phrases have the asked length and give back the random bytes", plus the phrase and key vectors |
| `hd.rs` | test `bech32_roundtrip` | missing, with the bech32 functions |
| `lib.rs` | `Error` | replaced by `pallas.wallet.Error` for phrases; key errors are `pallas_crypto`'s |
| `lib.rs` | `PrivateKey` (normal or extended) | missing: not in this task; `pallas_crypto` has both key types |
| `wrapper.rs` | `encrypt_private_key`, `decrypt_private_key` (Argon2d, ChaCha20-Poly1305) and their test | missing: not in this task |
| `bip39` crate | `Mnemonic::to_seed` (BIP-39 seed, 2048 rounds, NFKD of the passphrase) | missing: Cardano does not use it, and it needs a full NFKD of arbitrary text |
| `bip39` crate | other languages | missing: English only, as Pallas builds the crate |
| CIP-3 | Byron (Daedalus) and Ledger/Trezor master keys | missing: not in this task |
