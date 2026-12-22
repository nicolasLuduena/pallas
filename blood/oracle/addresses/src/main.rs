//! Differential vectors for `pkg/addresses`: Rust Pallas beside a transcription of the ledger.
//!
//! `cargo run -- <scale> <seed> <out-dir>`. The committed files are scale 1, seed 1.
//!
//! - `addr_diff.tsv`: bytes, Pallas `Address::from_bytes`, the ledger at versions 6, 8 and 9, the
//!   ledger's account decoder, and why Pallas and the ledger's version 6 or account rule differ.
//! - `text_diff.tsv`: text, Pallas `Address::from_str`, the same under the ledger and CIP-19, why.
//! - `pointer_diff.tsv`: bytes, Pallas `Pointer::parse_strict`, whether the port must differ.
//! - `base58_diff.tsv`: bytes in hex or `err`, and text.
//! - `byron_build.tsv`: spending data, path, magic, base58 built by Pallas.
//! - `goldens.txt` is an input: CIP-19, the Rust tests and the Byron ledger goldens, in that order.
//! - `parts.tsv`: header, two hashes, and Pallas's hex and bech32 for the address and its parts.

mod ledger;

use bech32_09::{u5, ToBase32, Variant};
use pallas_addresses::byron::*;
use pallas_addresses::*;
use pallas_codec::minicbor;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::str::FromStr;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

fn byron_text(p: &AddressPayload) -> String {
    let attrs: Vec<String> = p
        .attributes
        .iter()
        .map(|a| match a {
            AddrAttrProperty::AddrDistr(_) => "distr".into(),
            AddrAttrProperty::DerivationPath(b) => {
                match minicbor::decode::<minicbor::bytes::ByteVec>(b) {
                    Ok(x) => format!("path={}", hex::encode(&**x)),
                    Err(_) => "path?".into(),
                }
            }
            AddrAttrProperty::NetworkTag(b) => match minicbor::decode::<u32>(b) {
                Ok(x) => format!("magic={x}"),
                Err(_) => "magic?".into(),
            },
        })
        .collect();
    let kind = match p.addrtype {
        AddrType::PubKey => "vk",
        AddrType::Redeem => "redeem",
        _ => "other",
    };
    format!("B {} {} {kind}", hex::encode(p.root), attrs.join(","))
}

fn net(n: Network) -> String {
    match n {
        Network::Testnet => "0".into(),
        Network::Mainnet => "1".into(),
        Network::Other(x) => format!("?{x}"),
    }
}

/// `err` when refused; `B?` for a Byron address Pallas accepts without being able to decode it.
fn show(a: Result<Address, Error>) -> String {
    match a {
        Err(_) => "err".into(),
        Ok(Address::Byron(b)) => b.decode().map_or("B?".into(), |p| byron_text(&p)),
        Ok(Address::Shelley(s)) => {
            let pay = match s.payment() {
                ShelleyPaymentPart::Key(h) => format!("k{h}"),
                ShelleyPaymentPart::Script(h) => format!("s{h}"),
            };
            let stake = match s.delegation() {
                ShelleyDelegationPart::Key(h) => format!("k{h}"),
                ShelleyDelegationPart::Script(h) => format!("s{h}"),
                ShelleyDelegationPart::Pointer(p) => format!("p{}.{}.{}", p.slot(), p.tx_idx(), p.cert_idx()),
                ShelleyDelegationPart::Null => "-".into(),
            };
            format!("S{} {pay} {stake}", net(s.network()))
        }
        Ok(Address::Stake(s)) => {
            let h = s.payload().as_hash();
            format!("R{} {}{h}", net(s.network()), if s.is_script() { "s" } else { "k" })
        }
    }
}

fn pad(mut x: Vec<u8>, groups: usize) -> Vec<u8> {
    for _ in 0..groups {
        x.insert(0, 0x80);
    }
    x
}

fn varuint(mut n: u64) -> Vec<u8> {
    let mut out = vec![n as u8 & 0x7f];
    n >>= 7;
    while n > 0 {
        out.insert(0, n as u8 & 0x7f | 0x80);
        n >>= 7;
    }
    out
}

fn head(major: u8, n: u64, width: usize) -> Vec<u8> {
    let m = major << 5;
    let b = n.to_be_bytes();
    match width {
        0 if n < 24 => vec![m | n as u8],
        0 if n < 256 => head(major, n, 1),
        0 if n < 65536 => head(major, n, 2),
        0 if n < 1 << 32 => head(major, n, 4),
        0 => head(major, n, 8),
        1 => [&[m | 24], &b[7..]].concat(),
        2 => [&[m | 25], &b[6..]].concat(),
        4 => [&[m | 26], &b[4..]].concat(),
        _ => [&[m | 27], &b[..]].concat(),
    }
}

fn wrap(payload: &[u8]) -> Vec<u8> {
    let crc = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC).checksum(payload);
    [vec![0x82, 0xd8, 24], head(2, payload.len() as u64, 0), payload.to_vec(), head(0, crc as u64, 0)].concat()
}

/// A payload with chosen header widths: 0 is the shortest, 9 an indefinite byte string.
fn payload(rng: &mut Rng, odd: bool) -> Vec<u8> {
    let w = |rng: &mut Rng| if odd && rng.below(8) == 0 { [1, 2, 4, 8][rng.below(4)] } else { 0 };
    let bytes = |rng: &mut Rng, b: &[u8], width: usize| {
        if odd && rng.below(25) == 0 {
            [vec![0x5f], head(2, b.len() as u64, 0), b.to_vec(), vec![0xff]].concat()
        } else {
            [head(2, b.len() as u64, width), b.to_vec()].concat()
        }
    };
    let mut keys: Vec<u64> = (0..rng.below(4)).map(|_| [0, 1, 2, 3, 77, 255][rng.below(6)]).collect();
    if !odd || rng.below(3) != 0 {
        keys.sort();
        keys.dedup();
    }
    let root_len = if odd && rng.below(20) == 0 { 27 + 2 * rng.below(2) } else { 28 };
    let mut out = head(4, 3, w(rng));
    let root = rng.bytes(root_len);
    let width = w(rng);
    out.extend(bytes(rng, &root, width));
    out.extend(head(5, keys.len() as u64, w(rng)));
    for k in keys {
        out.extend(head(0, k, w(rng)));
        let value = match k {
            1 => {
                let n = rng.below(40);
                let path = rng.bytes(n);
                [head(2, n as u64, w(rng)), path].concat()
            }
            2 => {
                let magic = [1, 2, 23, 24, 1097911063, u32::MAX as u64, 1 << 32][rng.below(if odd { 7 } else { 6 })];
                head(0, magic, w(rng))
            }
            0 if rng.below(2) == 0 => vec![0x81, 1],
            _ => {
                let n = rng.below(12);
                rng.bytes(n)
            }
        };
        let value = if odd && rng.below(15) == 0 { [value, vec![0]].concat() } else { value };
        let width = w(rng);
        out.extend(bytes(rng, &value, width));
    }
    let kind = if odd && rng.below(8) == 0 { rng.below(30) as u64 } else { [0, 2][rng.below(2)] };
    out.extend(head(0, kind, w(rng)));
    if odd && rng.below(15) == 0 {
        out.push(0);
    }
    out
}

/// Every reason Pallas may differ from the ledger; anything else stops the run.
const KNOWN: &[&str] = &[
    "header-bits",
    "trailing",
    "pointer-range",
    "pointer-overflow",
    "byron-crc",
    "byron-tag",
    "byron-root-length",
    "byron-trailing",
    "byron-indefinite",
    "byron-non-canonical",
    "byron-key-order",
    "byron-type",
    "byron-cbor",
    "byron-array-length",
    "byron-unknown-attribute",
    "bech32m",
    "padding",
    "byron-in-bech32",
    "base58-over-128-bytes",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: usize = args[1].parse().unwrap();
    let mut rng = Rng(args[2].parse().unwrap());
    let dir = &args[3];
    let save = |name: &str, text: String| std::fs::write(format!("{dir}/{name}"), text).unwrap();

    let goldens: Vec<Vec<u8>> = include_str!("../../../pkg/addresses/vectors/goldens.txt")
        .lines()
        .map(|l| match Address::from_str(l) {
            Ok(a) => a.to_vec(),
            Err(e) => panic!("{l}: {e}"),
        })
        .collect();

    // Bytes.
    let mut inputs: Vec<Vec<u8>> = vec![vec![]];
    for header in 0..=255u8 {
        for len in [0, 27, 28, 29, 31, 55, 56, 57] {
            let mut tail = rng.bytes(len);
            if len == 31 {
                tail[28..].copy_from_slice(&[5, 6, 7]);
            }
            inputs.push([vec![header], tail].concat());
        }
    }
    let edges = [0, 1, 127, 128, 16383, 16384, 65535, 65536, 2097151, 2097152, 4294967295, 4294967296, u64::MAX];
    for _ in 0..700 * scale {
        let header = [0x40, 0x41, 0x50, 0x51][rng.below(4)];
        let mut a = [vec![header], rng.bytes(28)].concat();
        for part in 0..3 {
            let n = match rng.below(4) {
                0 => edges[rng.below(edges.len())],
                1 => rng.next() >> rng.below(64),
                _ => rng.below(if part == 0 { 1 << 32 } else { 1 << 16 }) as u64,
            };
            let groups = if rng.below(3) == 0 { rng.below(5) } else { 0 };
            a.extend(match rng.below(20) {
                0 => {
                    // More than 64 bits.
                    let n = 9 + rng.below(8);
                    let mut x: Vec<u8> = rng.bytes(n).iter().map(|b| b | 0x80).collect();
                    x.push(rng.below(128) as u8);
                    x
                }
                _ => pad(varuint(n), groups),
            });
        }
        match rng.below(6) {
            0 => a.extend([0, 0x80, 9]),
            1 => a.truncate(29 + rng.below(a.len() - 28)),
            _ => {}
        }
        inputs.push(a);
    }
    for g in &goldens {
        for n in 0..g.len() {
            inputs.push(g[..n].to_vec());
        }
        inputs.push(g.clone());
        inputs.push([g.clone(), vec![0]].concat());
        for _ in 0..20 * scale {
            let mut x = g.clone();
            for _ in 0..1 + rng.below(2) {
                let at = rng.below(x.len());
                x[at] = rng.next() as u8;
            }
            inputs.push(x);
        }
    }
    for _ in 0..500 * scale {
        inputs.push(wrap(&payload(&mut rng, false)));
    }
    for _ in 0..1200 * scale {
        let p = payload(&mut rng, true);
        let mut a = wrap(&p);
        match rng.below(12) {
            0 => {
                // Damage the payload under a matching CRC, past the root three times in four.
                let mut p = p;
                let from = if rng.below(4) == 0 || p.len() < 32 { 0 } else { 31 };
                let at = from + rng.below(p.len() - from);
                p[at] = rng.next() as u8;
                a = wrap(&p);
            }
            1 => a.push(rng.next() as u8),
            2 => a[0] = 0x80 | rng.below(16) as u8,
            3 => a[2] = rng.next() as u8,
            _ => {}
        }
        inputs.push(a);
    }

    // Arrays of the wrong length, at both layers.
    for (first, extra) in [(0x82, vec![]), (0x84, vec![0]), (0x9f, vec![0xff])] {
        let mut p = payload(&mut rng, false);
        p[0] = first;
        p.extend(&extra);
        inputs.push(wrap(&p));
        let mut a = wrap(&payload(&mut rng, false));
        a[0] = first;
        a.extend(&extra);
        inputs.push(a);
    }

    let mut tally = BTreeMap::<String, usize>::new();
    let mut count = |key: &str| *tally.entry(key.to_string()).or_default() += 1;
    let mut out = String::new();
    let text = |r: &ledger::Res<String>| r.clone().unwrap_or("err".into());
    for a in &inputs {
        let pallas = show(Address::from_bytes(a));
        let v6 = ledger::output_addr(a, 6);
        let v8 = ledger::output_addr(a, 8);
        let v9 = ledger::output_addr(a, 9);
        let account = ledger::account(a);
        let is_account = a.first().is_some_and(|h| h & 0xe0 == 0xe0);
        let rule = if is_account { &account } else { &v6 };
        let why = if pallas == text(rule) {
            "-"
        } else {
            match rule {
                // Pallas stops reading an integer once it passes 64 bits, so it needs fewer bytes.
                Err("short") if pallas.contains(&u64::MAX.to_string()) => "pointer-overflow",
                Err(reason) => reason,
                Ok(s) if s.contains(" p0.0.0") => "pointer-range",
                Ok(s) if s.contains(" p") && pallas.contains(&format!(" p{}", u64::MAX)) => "pointer-range",
                Ok(s) if s.contains(" p") && pallas.contains(&u64::MAX.to_string()) => "pointer-range",
                Ok(s) if s.starts_with('B') && pallas == "B?" => "byron-unknown-attribute",
                Ok(s) => panic!("unexplained: {} {pallas} {s}", hex::encode(a)),
            }
        };
        assert!(why == "-" || KNOWN.contains(&why), "{why}: {} {pallas}", hex::encode(a));
        count(why);
        count(if rule.is_ok() { "accepted" } else { "refused" });
        // `=` repeats the column before it.
        let (t6, t8, t9) = (text(&v6), text(&v8), text(&v9));
        let same = |a: &String, b: &String| if a == b { "=".to_string() } else { b.clone() };
        writeln!(
            out,
            "{}\t{pallas}\t{}\t{}\t{}\t{}\t{why}",
            hex::encode(a),
            same(&pallas, &t6),
            same(&t6, &t8),
            same(&t8, &t9),
            text(&account),
        )
        .unwrap();
    }
    save("addr_diff.tsv", out);
    eprintln!("bytes {tally:?}");

    // Text.
    let mut tally = BTreeMap::<String, usize>::new();
    let mut out = String::new();
    for i in 0..1500 * scale {
        let bytes = if rng.below(3) == 0 {
            inputs[rng.below(inputs.len())].clone()
        } else {
            goldens[rng.below(goldens.len())].clone()
        };
        let hrp = ["addr", "addr_test", "stake", "stake_test", "other"][rng.below(5)];
        let mut s = match i % 5 {
            0 | 1 => {
                let mut words = bytes.to_base32();
                if rng.below(6) == 0 {
                    // Spare bits or a spare group.
                    if rng.below(2) == 0 || words.is_empty() {
                        words.push(u5::try_from_u8(rng.below(4) as u8).unwrap());
                    } else {
                        let last = words.len() - 1;
                        words[last] = u5::try_from_u8(words[last].to_u8() | 1).unwrap();
                    }
                }
                let variant = if rng.below(6) == 0 { Variant::Bech32m } else { Variant::Bech32 };
                bech32_09::encode(hrp, words, variant).unwrap()
            }
            2 | 3 => base58::ToBase58::to_base58(bytes.as_slice()),
            _ => hex::encode(&bytes),
        };
        match rng.below(6) {
            0 => {
                let mut raw = s.into_bytes();
                if !raw.is_empty() {
                    let at = rng.below(raw.len());
                    raw[at] = (33 + rng.below(94)) as u8;
                }
                s = String::from_utf8(raw).unwrap();
            }
            1 => s = s.to_uppercase(),
            _ => {}
        }
        let (rule, mut why) = text_rule(&s);
        let pallas = show(Address::from_str(&s));
        if pallas == rule {
            why = "-";
        } else if why == "short" && pallas.contains(&u64::MAX.to_string()) {
            why = "pointer-overflow";
        }
        assert!(pallas == rule || KNOWN.contains(&why), "{why}: {s} {pallas} {rule}");
        *tally.entry(why.to_string()).or_default() += 1;
        *tally.entry(if rule == "err" { "refused" } else { "accepted" }.to_string()).or_default() += 1;
        let same = if pallas == rule { "=" } else { &rule };
        writeln!(out, "{s}\t{pallas}\t{same}\t{why}").unwrap();
    }
    save("text_diff.tsv", out);
    eprintln!("text {tally:?}");

    // Strict pointers.
    let mut out = String::new();
    for _ in 0..500 * scale {
        let mut a = vec![];
        for part in 0..3 {
            let n = match rng.below(5) {
                0 => edges[rng.below(edges.len())],
                _ => rng.below(if part == 0 { 1 << 32 } else { 1 << 16 }) as u64,
            };
            let groups = if rng.below(8) == 0 { 1 + rng.below(9) } else { 0 };
            a.extend(pad(varuint(n), groups));
        }
        match rng.below(8) {
            0 => a.push(rng.next() as u8),
            1 => a.truncate(rng.below(a.len())),
            _ => {}
        }
        let (text, wide) = match Pointer::parse_strict(&a) {
            Ok(p) => (
                format!("p{}.{}.{}", p.slot(), p.tx_idx(), p.cert_idx()),
                p.slot() > u32::MAX as u64 || p.tx_idx() > 65535 || p.cert_idx() > 65535,
            ),
            Err(PointerStrictError::TrailingBytes) => ("trailing".into(), false),
            Err(PointerStrictError::VarUintError(varuint::StrictError::NonCanonical)) => ("non-canonical".into(), false),
            Err(PointerStrictError::VarUintError(varuint::StrictError::UnexpectedEof)) => ("eof".into(), false),
            Err(PointerStrictError::VarUintError(varuint::StrictError::VarUintOverflow)) => ("overflow".into(), false),
        };
        writeln!(out, "{}\t{text}\t{}", hex::encode(a), if wide { "pointer-range" } else { "-" }).unwrap();
    }
    save("pointer_diff.tsv", out);

    // Base58, within the crate's 128 bytes.
    let mut out = String::new();
    for i in 0..500 * scale {
        let n = i % 129;
        let mut data = rng.bytes(n);
        for b in data.iter_mut().take(rng.below(4)) {
            *b = 0;
        }
        let s = base58::ToBase58::to_base58(data.as_slice());
        writeln!(out, "{}\t{s}", hex::encode(&data)).unwrap();
        let mut raw = s.into_bytes();
        if !raw.is_empty() {
            let at = rng.below(raw.len());
            raw[at] = (33 + rng.below(94)) as u8;
            let s = String::from_utf8(raw).unwrap();
            match base58::FromBase58::from_base58(s.as_str()) {
                Ok(b) => writeln!(out, "{}\t{s}", hex::encode(b)).unwrap(),
                Err(base58::FromBase58Error::InvalidBase58Character(..)) => writeln!(out, "err\t{s}").unwrap(),
                // Changing the first digit can pass the crate's 132-byte buffer.
                Err(base58::FromBase58Error::InvalidBase58Length) => {}
            }
        }
    }
    save("base58_diff.tsv", out);

    // Addresses built from spending data.
    let mut out = String::new();
    for i in 0..200 * scale {
        let redeem = i % 2 == 1;
        let key = rng.bytes(if redeem { 32 } else { 64 });
        let path = (rng.below(2) == 0).then(|| {
            let n = rng.below(40);
            rng.bytes(n)
        });
        let magic = (rng.below(2) == 0).then(|| [1, 24, 1097911063, u32::MAX][rng.below(4)]);
        let mut attrs = vec![];
        if let Some(p) = &path {
            let inner = minicbor::to_vec(minicbor::bytes::ByteVec::from(p.clone())).unwrap();
            attrs.push(AddrAttrProperty::DerivationPath(inner.into()));
        }
        if let Some(m) = magic {
            attrs.push(AddrAttrProperty::NetworkTag(minicbor::to_vec(m).unwrap().into()));
        }
        let addr: ByronAddress = if redeem {
            AddressPayload::new(AddrType::Redeem, SpendingData::Redeem(key.clone().into()), attrs.into()).into()
        } else {
            AddressPayload::new(AddrType::PubKey, SpendingData::PubKey(key.clone().into()), attrs.into()).into()
        };
        writeln!(
            out,
            "{}\t{}\t{}\t{}",
            hex::encode(key),
            path.map_or("-".into(), |p| format!("x{}", hex::encode(p))),
            magic.map_or("-".into(), |m| m.to_string()),
            addr.to_base58()
        )
        .unwrap();
    }
    save("byron_build.tsv", out);

    // Addresses built from parts, and every text form of the parts.
    let mut out = String::new();
    for i in 0..160 * scale {
        let hash = |b: Vec<u8>| -> pallas_crypto::hash::Hash<28> { b.as_slice().into() };
        let (h1, h2) = (hash(rng.bytes(28)), hash(rng.bytes(28)));
        let network = if i % 2 == 0 { Network::Testnet } else { Network::Mainnet };
        let pay = if i / 2 % 2 == 0 { ShelleyPaymentPart::Key(h1) } else { ShelleyPaymentPart::Script(h1) };
        let ptr = Pointer::new(rng.next() >> 32, rng.next() >> 48, rng.next() >> 48);
        let stake = match i / 4 % 4 {
            0 => ShelleyDelegationPart::Key(h2),
            1 => ShelleyDelegationPart::Script(h2),
            2 => ShelleyDelegationPart::Pointer(ptr.clone()),
            _ => ShelleyDelegationPart::Null,
        };
        let a = ShelleyAddress::new(network, pay.clone(), stake.clone());
        let account = StakeAddress::try_from(a.clone());
        writeln!(
            out,
            "{i}\t{h1}\t{h2}\t{}.{}.{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            ptr.slot(),
            ptr.tx_idx(),
            ptr.cert_idx(),
            a.to_hex(),
            a.to_bech32().unwrap(),
            a.typeid(),
            a.has_script(),
            pay.to_bech32(),
            stake.to_bech32().unwrap_or("err".into()),
            stake.to_hex(),
            account.as_ref().map_or("err".into(), |s| s.to_bech32().unwrap()),
            account.as_ref().map_or("err".into(), |s| s.to_hex()),
        )
        .unwrap();
    }
    save("parts.tsv", out);
}

/// `Address.from_str` as the port must answer: CIP-19's encodings over the ledger's lenient bytes.
/// The reason names what separates it from Pallas when they differ.
fn text_rule(s: &str) -> (String, &'static str) {
    let from_bytes = |b: &[u8]| {
        if b.first().is_some_and(|h| h & 0xe0 == 0xe0) {
            ledger::account(b)
        } else {
            ledger::output_addr(b, 6)
        }
    };
    let mut why = "-";
    if let Ok((_, words, variant)) = bech32_09::decode(s) {
        let spare = words.len() * 5 % 8;
        let last = words.last().map_or(0, |w| w.to_u8());
        let clean = spare < 5 && last & ((1u16 << spare) - 1) as u8 == 0;
        let bits: Vec<u8> = words.iter().flat_map(|w| (0..5).rev().map(move |i| w.to_u8() >> i & 1)).collect();
        let bytes: Vec<u8> = bits.chunks_exact(8).map(|c| c.iter().fold(0, |a, b| a << 1 | b)).collect();
        if variant != Variant::Bech32 {
            why = "bech32m";
        } else if !clean {
            why = "padding";
        } else if bytes.first() == Some(&0x82) {
            why = "byron-in-bech32";
        } else {
            match from_bytes(&bytes) {
                Ok(x) => return (x, "pointer-range"),
                Err(e) => why = e,
            }
        }
    }
    if let Ok(bytes) = bs58_decode(s) {
        match ledger::byron(&bytes) {
            Ok(x) if bytes.len() > 128 => return (x, "base58-over-128-bytes"),
            Ok(x) => return (x, "byron-unknown-attribute"),
            Err(e) if why == "-" => why = e,
            Err(_) => {}
        }
    }
    if let Ok(bytes) = hex::decode(s) {
        match from_bytes(&bytes) {
            Ok(x) if x.starts_with('B') => return (x, "byron-unknown-attribute"),
            Ok(x) => return (x, "pointer-range"),
            Err(e) => why = e,
        }
    }
    ("err".into(), why)
}

/// Schoolbook base58, because the crate stops at 128 bytes.
fn bs58_decode(s: &str) -> Result<Vec<u8>, ()> {
    const ALPHABET: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let zeros = s.bytes().take_while(|b| *b == b'1').count();
    let mut out: Vec<u8> = vec![];
    for c in s.chars() {
        let mut carry = ALPHABET.find(c).ok_or(())? as u32;
        for b in out.iter_mut() {
            carry += *b as u32 * 58;
            *b = carry as u8;
            carry >>= 8;
        }
        while carry > 0 {
            out.push(carry as u8);
            carry >>= 8;
        }
    }
    out.extend(std::iter::repeat_n(0, zeros));
    out.reverse();
    Ok(out)
}
