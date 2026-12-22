//! What Rust Pallas's Flat decoder does with hostile input, accepted or not. One line per case:
//! `<kind> <bits skipped> <input hex or -> <outcome>`, the outcome being `ok:<value>:<bit reached>`,
//! `err`, or `panic`.
use num_bigint::{BigInt, Sign};
use pallas_codec::flat::{decode, de::Decoder};
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 8) % n
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn big(i: BigInt) -> String {
    let sign = if i.sign() == Sign::Minus { '-' } else { '+' };
    format!("{sign}{}", i.magnitude().to_str_radix(16))
}

const KINDS: [&str; 14] = [
    "bool", "u8", "bits3", "bits9", "word", "int", "natural", "integer", "bytes", "utf8", "char",
    "string", "filler", "unflat",
];

fn run(kind: &str, skip: usize, data: &[u8]) -> Option<String> {
    let mut d = Decoder::new(data);
    // `bits8(0)` panics at the end of the input, so do not ask for it.
    if skip > 0 && kind != "unflat" {
        d.bits8(skip).ok()?;
    }
    let value = match kind {
        "bool" => d.bool().ok()?.to_string(),
        "u8" => d.u8().ok()?.to_string(),
        "bits3" => d.bits8(3).ok()?.to_string(),
        "bits9" => d.bits8(9).ok()?.to_string(),
        "word" => d.word().ok()?.to_string(),
        "int" => d.integer().ok()?.to_string(),
        "natural" => big(d.big_word().ok()?.into()),
        "integer" => big(d.big_integer().ok()?),
        "bytes" => hex(&d.bytes().ok()?),
        "utf8" => hex(d.utf8().ok()?.as_bytes()),
        "char" => (d.char().ok()? as u32).to_string(),
        "string" => hex(d.string().ok()?.as_bytes()),
        "filler" => { d.filler().ok()?; String::new() }
        // The whole input as one padded byte; `skip` does not apply.
        _ => return decode::<u8>(data).ok().map(|v| format!("ok:{v}:0")),
    };
    Some(format!("ok:{value}:{}", d.pos * 8 + d.used_bits as usize))
}

fn show(kind: &str, skip: usize, data: &[u8]) {
    let outcome = match catch_unwind(AssertUnwindSafe(|| run(kind, skip, data))) {
        Ok(Some(s)) => s,
        Ok(None) => "err".into(),
        Err(_) => "panic".into(),
    };
    let input = if data.is_empty() { "-".into() } else { hex(data) };
    println!("{kind} {skip} {input} {outcome}");
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // Words and characters at and past the end of their range.
    for tail in [0u8, 1, 2, 0x7f, 0x80, 0x81, 0xff] {
        for lead in [0x80u8, 0xff] {
            let mut data = vec![lead; 9];
            data.extend([tail, 0]);
            for kind in ["word", "int", "natural", "integer"] {
                show(kind, 0, &data);
            }
            show("char", 0, &[lead, lead, tail, 0]);
        }
    }
    // Both ends of the surrogates, and the last character.
    for c in [0xd7ffu32, 0xd800, 0xdfff, 0xe000, 0x10ffff, 0x110000] {
        let groups = [(c & 127) as u8 | 128, (c >> 7 & 127) as u8 | 128, (c >> 14) as u8];
        show("char", 0, &groups);
        let bits: Vec<u8> = groups.iter().map(|b| *b).collect();
        let mut listed = vec![128 | bits[0] >> 1];
        listed.push(bits[0] << 7 | bits[1] >> 1);
        listed.push(bits[1] << 7 | bits[2] >> 1);
        listed.push(bits[2] << 7);
        show("string", 0, &listed);
    }
    for data in [&[3u8, 1][..], &[3, 1, 0], &[3, 0x80], &[3, 0, 1], &[3, 0], &[3]] {
        show("unflat", 0, data);
    }
    let mut r = Rng(0x9e37_79b9);
    for case in 0..4000 {
        let len = r.below(16);
        let style = r.below(4);
        let data: Vec<u8> = (0..len)
            .map(|i| {
                let b = (r.next() >> 8) as u8;
                match style {
                    0 => b,
                    // Mostly continuation groups, short blocks and text.
                    1 => if r.below(4) == 0 { b & 127 } else { b | 128 },
                    2 => if i < 2 { r.below(5) as u8 } else { b & 3 },
                    _ => if i == 0 { 1 } else if i == 1 { r.below(len) as u8 } else if r.below(3) == 0 { 0 } else { b & 127 },
                }
            })
            .collect();
        show(KINDS[case % KINDS.len()], r.below(9) as usize, &data);
    }
    // Byte strings and text in odd blocks, then damaged or cut.
    let letters = ["a", "z", "\u{e9}", "\u{7ecf}", "\u{10348}"];
    for case in 0..800 {
        let skip = r.below(8);
        let mut data = vec![];
        if r.below(4) == 0 {
            data.push(0);
        }
        data.push(1);
        for _ in 0..r.below(4) {
            let mut block: Vec<u8> = vec![];
            for _ in 0..r.below(5) {
                block.extend(letters[r.below(5) as usize].as_bytes());
            }
            // An empty block here ends the string early.
            data.push(block.len() as u8);
            data.extend(block);
        }
        data.push(0);
        match r.below(4) {
            0 => {
                let at = r.below(data.len() as u64) as usize;
                data[at] ^= 1 << r.below(8);
            }
            1 => data.truncate(r.below(data.len() as u64 + 1) as usize),
            _ => {}
        }
        show(if case % 2 == 0 { "bytes" } else { "utf8" }, skip as usize, &data);
    }
}
