# pallas-bech32, item by item

| Rust | Item | Status |
|---|---|---|
| `src/lib.rs` | modules `cip5`, `cip14` | ported: namespaces `pallas.bech32.cip5`, `pallas.bech32.cip14` |
| `src/cip5.rs` | `Keys`, `KEYS` | replaced: constants in `cip5.blood` (the Rust fields are private) |
| | `Hashes`, `HASHES` | replaced: same |
| | `Miscellaneous`, `MISCELLANEOUS` | replaced: same |
| | test `hashes_prefix_is_properly_set` | ported: `Pallas prefix tests` |
| | test `keys_prefix_is_properly_set` | ported: `Pallas prefix tests` |
| | test `asset_prefix_is_properly_set` | ported: `Pallas prefix tests` |
| `src/cip14.rs` | `AssetFingerprint` | ported |
| | `AssetFingerprint::from_parts` | ported; `AssetFingerprint.new` takes raw bytes |
| | `AssetFingerprint::finger_print` | ported |
| | tests `finger_print_test1`, `finger_print_test2` | ported: rows of `CIP-14 vectors` |
| crates `bech32` 0.9 and 0.11.1 | `encode`, `decode`, `ToBase32`, `FromBase32`, `Variant` | replaced: `bech32.blood` |

Nothing is missing.
