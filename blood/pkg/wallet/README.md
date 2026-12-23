# pallas_wallet

BIP-39 recovery phrases in English and the CIP-3 Icarus master key, which Pallas' docs list as
unfinished (`pallas-crypto` README: "BIP39 mnemonics"; the old `examples/wallet` crate).

```blood
let phrase = pallas.wallet.generate_phrase(24)?            // needs std.sys.Random
let entropy = pallas.wallet.phrase_to_entropy(phrase)?     // checksum verified
let again = pallas.wallet.entropy_to_phrase(entropy)?
let root = pallas.wallet.master_key(phrase, b"")?          // pallas.crypto.bip32.XPrv
let account = root.derive(1852 + pallas.crypto.bip32.HARDENED)
```

**Unaudited.** Lookups scan the whole word list. Timing shows how many words a phrase has, how long
they are and whether it parses, not which words they are. A code point above ASCII goes through a
binary search in the NFKD table, which timing can show. Reading a phrase copies no word to the heap,
and the buffers it uses are wiped. Phrases are `str`, which Blood cannot wipe, and the entropy is a
plain `Vec<u8>`: the caller owns both and should wipe the entropy. The master key is the linear
`XPrv` of `pallas_crypto`, which must end in `wipe`.

Reading a phrase follows the Rust `bip39` crate 2.2.2 that Pallas used:

- fold to NFKD, so a full-width, ligature or circled spelling of a word is that word;
- split at Unicode white space;
- check the word count (12, 15, 18, 21 or 24), then each word, then the checksum.

Instead of a full NFKD, `nfkd.blood` holds the 578 code points whose NFKD form is only the
letters a to z or holds white space, generated from `unicode-normalization` 0.1.26. Any other
code point above ASCII leaves its word unknown whether it is folded or not, so outcomes,
error positions included, are the crate's.

The master key is CIP-3's: PBKDF2-HMAC-SHA512, 4096 rounds, the entropy as salt and the password
as given (bytes, not normalized), then the Icarus bit tweaks. It is computed by
`pallas.crypto.bip32.XPrv.from_icarus`.

## Tests

- Trezor's 24 English vectors, both ways.
- `vectors/phrases.txt`, 789 phrases from `oracle/wallet`: 60 random phrases of every size, each
  with 11 spoilings (other words, cut, upper case, plural, a word too few, too many, swapped, odd
  spacing), NFKD spellings, combining marks, odd spaces, a code point above ASCII that overlaps the bytes of a word, and 0 to 30 copies of `abandon`. The crate
  accepts 145 and rejects 644 (WordCount, UnknownWord with its position, Checksum), and each
  outcome is matched.
- CIP-3's two Icarus vectors, and 15 master keys from the crates of Pallas' wallet example,
  with passwords of 0 to 300 bytes.
- Every listed word is found at its place; entropy of every length from 0 to 69 bytes;
  generated phrases of every length from 0 to 29 words; the NFKD table entry by entry.

## Mutants that survive

A mutation run over both files left two that no output can tell apart: dropping the wipe of
the entropy in `master_key`, and dropping the shortcut that skips the NFKD search below 0x80
(the table starts at 0x85).
