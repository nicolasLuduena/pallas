//! Writes `pkg/wallet/vectors/*.txt`, fields split by `|`:
//! - `bip39.txt`: entropy and phrase of Trezor's English vectors, each checked here
//! - `icarus.txt`: phrase, password in hex and master key
//! - `phrases.txt`: a phrase, good or spoiled, and what became of it
//! - `nfkd.txt`: each code point above ASCII whose NFKD form, in the crate `bip39` uses, is
//!   only letters a to z or holds white space, in hex, then that form in hex UTF-8. Any other
//!   such code point leaves its word unknown, normalized or not.
//!
//! Keys are made as in Pallas' `examples/wallet/src/hd.rs`, with the same two crates.
//!
//! cargo run -- <trezor python-mnemonic vectors.json> <out dir>

use bip39::{Error, Language, Mnemonic};
use cryptoxide::{digest::Digest, hmac::Hmac, pbkdf2::pbkdf2, sha2::{Sha256, Sha512}};
use ed25519_bip32::XPrv;
use std::{fs, path::Path};
use unicode_normalization::UnicodeNormalization;

struct Rng(u64);
impl Rng {
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        let mut out = vec![];
        while out.len() < n {
            self.0 += 1;
            let (mut h, mut b) = (Sha256::new(), [0; 32]);
            h.input(&self.0.to_be_bytes());
            h.result(&mut b);
            out.extend(b);
        }
        out.truncate(n);
        out
    }
    fn below(&mut self, n: usize) -> usize {
        u64::from_be_bytes(self.bytes(8).try_into().unwrap()) as usize % n
    }
}

fn outcome(phrase: &str) -> String {
    match Mnemonic::parse(phrase) {
        Ok(m) => hex::encode(m.to_entropy()),
        Err(Error::BadWordCount(n)) => format!("WordCount {n}"),
        Err(Error::UnknownWord(n)) => format!("UnknownWord {n}"),
        Err(Error::InvalidChecksum) => "Checksum".into(),
        Err(e) => panic!("{e}: {phrase}"),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let save = |name: &str, lines: Vec<String>| {
        println!("{name}: {}", lines.len());
        fs::write(Path::new(&a[2]).join(name), lines.join("\n") + "\n").unwrap();
    };

    let j: serde_json::Value = serde_json::from_slice(&fs::read(&a[1]).unwrap()).unwrap();
    save("bip39.txt", j["english"].as_array().unwrap().iter().map(|t| {
        let f = |i: usize| t[i].as_str().unwrap();
        assert_eq!(outcome(f(1)), f(0));
        format!("{}|{}", f(0), f(1))
    }).collect());

    let mut rng = Rng(0);
    let words = Language::English.word_list();
    let (mut keys, mut phrases) = (vec![], vec![]);
    for i in 0..60usize {
        let entropy = rng.bytes(16 + 4 * (i % 5));
        let m = Mnemonic::from_entropy(&entropy).unwrap();
        let phrase = m.to_string();
        if i < 15 {
            // Beyond 128 bytes HMAC hashes the key first.
            let password = rng.bytes([0, 1, 8, 127, 128, 129, 300][i % 7]);
            let mut out = [0; 96];
            pbkdf2(&mut Hmac::new(Sha512::new(), &password), &entropy, 4096, &mut out);
            let key = XPrv::normalize_bytes_force3rd(out);
            keys.push(format!("{phrase}|{}|{}", hex::encode(password), hex::encode(key.as_ref())));
        }
        phrases.push(phrase.clone());
        let list: Vec<&str> = phrase.split(' ').collect();
        let at = rng.below(list.len());
        let mut spoil = |word: String| {
            let mut l: Vec<String> = list.iter().map(|w| w.to_string()).collect();
            l[at] = word;
            phrases.push(l.join(" "));
        };
        spoil(words[rng.below(2048)].into());
        spoil(words[rng.below(2048)].into());
        spoil(list[at][..list[at].len() - 1].into());
        spoil(list[at].to_uppercase());
        spoil(format!("{}s", list[at]));
        spoil("abandonment".into());
        phrases.push(list[1..].join(" "));
        phrases.push(list[3..].join(" "));
        phrases.push(format!("{phrase} {}", list[at]));
        let mut l = list.clone();
        l.swap(at, (at + 1) % list.len());
        phrases.push(l.join(" "));
        phrases.push(format!("  {}\u{2003}", list.join(" \t ")));
    }
    // Spellings the crate folds to a word first, and spaces that split or join words.
    let words0 = ["abandon"; 11].join(" ") + " about";
    for (from, to) in [
        ("a", "\u{ff41}"), ("a", "\u{1d41a}"), ("a", "\u{24d0}"), ("a", "\u{aa}"), ("fi", "\u{fb01}"),
        ("a", "a\u{301}"), ("a", "\u{e1}"), (" ", "\u{a0}"), (" ", "\u{3000}"), (" ", "\u{2028}"),
        (" ", "\u{a8}"), (" ", "\u{1fed}"), ("b", "\u{2c7}"), (" ", "\u{200b}"), (" ", "\u{feff}"),
    ] {
        for at in [0usize, 3] {
            let mut n = 0;
            let p: String = words0.split("").map(|c| {
                if c == from.get(..1).unwrap_or("") && c != "" { n += 1; if n == at + 1 { return to.to_string() } }
                c.to_string()
            }).collect();
            phrases.push(p);
        }
    }
    phrases.push(format!("{}\u{a8}", words0));
    phrases.push(format!("\u{2c7}{}", words0));
    phrases.push("abandon\u{fb01}".replace("abandon", &words0));
    phrases.push(words0.replace("about", "\u{24d0}bout"));
    phrases.push(words0.replace(" about", "\u{a8}about"));
    // U+0162 overlaps the bytes of "ab" if a code point above ASCII were packed as it stands.
    phrases.push(words0.replacen("abandon", "a\u{162}andon", 1));
    phrases.push(words0.replace("about", "a\u{162}out"));
    phrases.push("".into());
    phrases.push(" ".into());
    for n in 1..=30 { phrases.push(vec!["abandon"; n].join(" ")) }
    let mut table = vec![];
    for c in (0x80..=0x10ffffu32).filter_map(char::from_u32) {
        let d: String = c.to_string().nfkd().collect();
        if d.chars().all(|x| x.is_ascii_lowercase()) || d.chars().any(char::is_whitespace) {
            table.push(format!("{:x}|{}", c as u32, hex::encode(d.as_bytes())));
        }
    }
    save("nfkd.txt", table);
    save("icarus.txt", keys);
    save("phrases.txt", phrases.into_iter().map(|p| format!("{p}|{}", outcome(&p))).collect());
}
