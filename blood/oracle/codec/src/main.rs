//! Writes `pkg/codec/vectors/wire.txt`: what Rust Pallas makes of a set of inputs, one a line.
//!
//! A line is the input in hex, then one column for each reader of `READERS`, then one for RFC 8949.
//! A column is `-` when the reader refuses the input. Otherwise it is the number of bytes read, and
//! after a `:` the hex of the value encoded again, or `=` when that is the bytes read.
//!
//! Run from this folder: `cargo run --release > ../../pkg/codec/vectors/wire.txt`.

use pallas_codec::minicbor::{self, Decode, Decoder, Encode, decode::Error};
use pallas_codec::utils::*;
use std::collections::BTreeSet;

#[derive(Encode, Decode)]
struct Record {
    #[n(0)]
    id: Bytes,
    #[n(1)]
    index: u64,
}

#[derive(Encode, Decode)]
#[cbor(map)]
struct Fields {
    #[n(0)]
    inputs: Vec<u64>,
    #[n(3)]
    ttl: Option<u64>,
}

#[derive(Encode, Decode)]
#[cbor(flat)]
enum Sum {
    #[n(0)]
    Stop,
    #[n(2)]
    Register(#[n(0)] u64, #[n(1)] u64),
}

/// `decode_array` over a required and an optional field.
struct Lenient(u64, Option<u64>);

impl<'b, C> Decode<'b, C> for Lenient {
    fn decode(d: &mut Decoder<'b>, ctx: &mut C) -> Result<Self, Error> {
        decode_array(d, |a| Ok(Lenient(a.decode_with(ctx)?, a.decode_with(ctx)?)))
    }
}

impl<C> Encode<C> for Lenient {
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        ctx: &mut C,
    ) -> Result<(), minicbor::encode::Error<W::Error>> {
        e.array(2)?.u64(self.0)?.encode_with(self.1, ctx)?.ok()
    }
}

/// Text in either length form.
struct Text(String);

impl<'b, C> Decode<'b, C> for Text {
    fn decode(d: &mut Decoder<'b>, ctx: &mut C) -> Result<Self, Error> {
        decode_text_def_or_indef(d, ctx).map(Text)
    }
}

impl<C> Encode<C> for Text {
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        _: &mut C,
    ) -> Result<(), minicbor::encode::Error<W::Error>> {
        e.str(&self.0)?.ok()
    }
}

fn column(input: &[u8], read: usize, again: &[u8]) -> String {
    if again == &input[..read] {
        format!("{read}:=")
    } else {
        format!("{read}:{}", hex::encode(again))
    }
}

fn outcome<T: for<'b> Decode<'b, ()> + Encode<()>>(input: &[u8]) -> String {
    let mut d = Decoder::new(input);
    match d.decode::<T>() {
        Ok(x) => column(input, d.position(), &minicbor::to_vec(x).unwrap()),
        Err(_) => "-".into(),
    }
}

/// `KeepRaw` borrows its input, so it does not fit `outcome`.
fn keep_raw(input: &[u8]) -> String {
    let mut d = Decoder::new(input);
    match d.decode::<KeepRaw<'_, Vec<u64>>>() {
        Ok(x) => column(input, d.position(), &minicbor::to_vec(x).unwrap()),
        Err(_) => "-".into(),
    }
}

type Reader = (&'static str, fn(&[u8]) -> String);

const READERS: &[Reader] = &[
    ("u8", outcome::<u8>),
    ("u16", outcome::<u16>),
    ("u32", outcome::<u32>),
    ("u64", outcome::<u64>),
    ("i64", outcome::<i64>),
    ("int", outcome::<Int>),
    ("bool", outcome::<bool>),
    ("text", outcome::<Text>),
    ("bytes", outcome::<Bytes>),
    ("option", outcome::<Option<u64>>),
    ("nullable", outcome::<Nullable<u64>>),
    ("vec", outcome::<Vec<u64>>),
    ("pair", outcome::<(u64, u64)>),
    ("maybe_indef", outcome::<MaybeIndefArray<u64>>),
    ("pairs", outcome::<KeyValuePairs<u64, Bytes>>),
    ("ne_pairs", outcome::<NonEmptyKeyValuePairs<u64, Bytes>>),
    ("cbor_wrap", outcome::<CborWrap<u64>>),
    ("tag_wrap", outcome::<TagWrap<u64, 24>>),
    ("empty_map", outcome::<EmptyMap>),
    ("zero_or_one", outcome::<ZeroOrOneArray<u64>>),
    ("set", outcome::<Set<u64>>),
    ("ne_set", outcome::<NonEmptySet<u64>>),
    ("any_uint", outcome::<AnyUInt>),
    ("coin", outcome::<PositiveCoin>),
    ("non_zero", outcome::<NonZeroInt>),
    ("keep_raw", keep_raw),
    ("any_cbor", outcome::<AnyCbor>),
    ("lenient", outcome::<Lenient>),
    ("record", outcome::<Record>),
    ("fields", outcome::<Fields>),
    ("sum", outcome::<Sum>),
];

/// The end of the well-formed item at `at`: RFC 8949 appendix C, plus valid UTF-8 in every text
/// chunk, which section 3.1 asks of a valid item. A break is `Ok(None)`, only where `may_break`.
fn well_formed(b: &[u8], at: usize, may_break: bool, depth: usize) -> Result<Option<usize>, ()> {
    let head = *b.get(at).ok_or(())?;
    let (major, info) = (head >> 5, head & 31);
    let size = match info {
        24 => 1,
        25 => 2,
        26 => 4,
        27 => 8,
        _ => 0,
    };
    let body = at + 1 + size;
    let wide = b.get(at + 1..body).ok_or(())?;
    let n = match info {
        0..=23 => info as u64,
        24..=27 => wide.iter().fold(0, |n, x| n << 8 | *x as u64),
        28..=30 => return Err(()),
        _ => {
            return match major {
                2 | 3 => {
                    let mut at = at + 1;
                    while *b.get(at).ok_or(())? != 0xff {
                        if b[at] >> 5 != major || b[at] & 31 == 31 {
                            return Err(());
                        }
                        at = well_formed(b, at, false, depth)?.ok_or(())?;
                    }
                    Ok(Some(at + 1))
                }
                4 | 5 => {
                    let mut at = at + 1;
                    loop {
                        match well_formed(b, at, true, depth + 1)? {
                            None => return Ok(Some(at + 1)),
                            Some(next) => at = next,
                        }
                        if major == 5 {
                            at = well_formed(b, at, false, depth + 1)?.ok_or(())?;
                        }
                    }
                }
                7 if may_break => Ok(None),
                _ => Err(()),
            };
        }
    };
    let items = |count: u128| {
        let mut at = body;
        // Each item takes a byte, so a larger count cannot be met.
        if count > b.len() as u128 {
            return Err(());
        }
        for _ in 0..count {
            at = well_formed(b, at, false, depth + 1)?.ok_or(())?;
        }
        Ok(Some(at))
    };
    match major {
        0 | 1 => Ok(Some(body)),
        2 | 3 => {
            let end = body
                .checked_add(usize::try_from(n).map_err(|_| ())?)
                .ok_or(())?;
            let text = b.get(body..end).ok_or(())?;
            if major == 3 && std::str::from_utf8(text).is_err() {
                return Err(());
            }
            Ok(Some(end))
        }
        4 => items(n as u128),
        5 => items(n as u128 * 2),
        6 => items(1),
        _ if info == 24 && n < 32 => Err(()),
        _ => Ok(Some(body)),
    }
}

struct Rng(u64);

impl Rng {
    /// SplitMix64.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A header in a random width, minimal or not.
fn head(r: &mut Rng, out: &mut Vec<u8>, major: u8, n: u64) {
    let least = match n {
        0..24 => 0,
        24..=0xff => 1,
        0x100..=0xffff => 2,
        0x10000..=0xffffffff => 3,
        _ => 4,
    };
    let width = if r.below(3) == 0 {
        least + r.below(5 - least)
    } else {
        least
    };
    match width {
        0 => out.push(major << 5 | n as u8),
        w => {
            out.push(major << 5 | (23 + w as u8));
            out.extend_from_slice(&n.to_be_bytes()[8 - (1 << (w - 1))..]);
        }
    }
}

fn number(r: &mut Rng) -> u64 {
    match r.below(12) {
        0 => u64::MAX,
        1 => i64::MAX as u64 + r.below(2),
        2 => r.next(),
        3 => 23 + r.below(2),
        4 => 255 + r.below(2),
        5 => 65535 + r.below(2),
        6 => u32::MAX as u64 + r.below(2),
        _ => r.below(4),
    }
}

/// A random item in the shapes the readers look for.
fn item(r: &mut Rng, out: &mut Vec<u8>, depth: u64) {
    let kinds = if depth == 0 { 6 } else { 13 };
    match r.below(kinds) {
        0..=2 => {
            let n = number(r);
            head(r, out, 0, n)
        }
        3 => {
            let n = number(r);
            head(r, out, 1, n)
        }
        4 => string(r, out),
        5 => match r.below(8) {
            0 => out.extend([0xf9, r.next() as u8, r.next() as u8]),
            1 => {
                out.push(0xfa);
                out.extend(&r.next().to_be_bytes()[..4]);
            }
            2 => {
                out.push(0xfb);
                out.extend(r.next().to_be_bytes());
            }
            3 => out.extend([0xf8, r.next() as u8]),
            4 => out.push(0xe0 + r.below(20) as u8),
            _ => out.push(0xf4 + r.below(4) as u8),
        },
        6 | 7 => {
            let tag = [2, 24, 24, 24, 30, 121, 258, 258, 258, 259][r.below(10) as usize];
            head(r, out, 6, tag);
            if tag == 24 && r.below(4) != 0 {
                let mut inner = Vec::new();
                item(r, &mut inner, depth - 1);
                if r.below(6) == 0 {
                    inner.push(0);
                }
                head(r, out, 2, inner.len() as u64);
                out.extend(inner);
            } else {
                item(r, out, depth - 1);
            }
        }
        k => {
            let map = k >= 11;
            let major = if map { 5 } else { 4 };
            let n = r.below(4);
            let indefinite = r.below(3) == 0;
            if indefinite {
                out.push(major << 5 | 31);
            } else {
                head(r, out, major, n);
            }
            let plain = r.below(3) != 0;
            for _ in 0..n {
                if map {
                    let key = [0, 0, 1, 3, 3, 4][r.below(6) as usize];
                    head(r, out, 0, key);
                    if plain && key == 0 {
                        list(r, out)
                    } else {
                        field(r, out, plain, depth)
                    }
                } else {
                    field(r, out, plain, depth)
                }
            }
            if indefinite {
                out.push(0xff);
            }
        }
    }
}

fn field(r: &mut Rng, out: &mut Vec<u8>, plain: bool, depth: u64) {
    match r.below(5) {
        0 if plain => string(r, out),
        1 if plain => out.push(0xf6),
        _ if plain => {
            let n = number(r);
            head(r, out, 0, n)
        }
        _ => item(r, out, depth - 1),
    }
}

fn list(r: &mut Rng, out: &mut Vec<u8>) {
    let n = r.below(3);
    head(r, out, 4, n);
    for _ in 0..n {
        let x = number(r);
        head(r, out, 0, x);
    }
}

fn string(r: &mut Rng, out: &mut Vec<u8>) {
    let major = 2 + r.below(2) as u8;
    let indefinite = r.below(3) == 0;
    let chunks = if indefinite { r.below(4) } else { 1 };
    if indefinite {
        out.push(major << 5 | 31);
    }
    for _ in 0..chunks {
        let text = [
            "",
            "a",
            "abc",
            "\u{e9}",
            "\u{1f600}",
            "twenty-four bytes of text",
        ][r.below(6) as usize];
        head(r, out, major, text.len() as u64);
        out.extend(text.bytes());
    }
    if indefinite {
        out.push(0xff);
    }
}

/// An array or map of `n` entries, in either length form.
fn container(
    r: &mut Rng,
    out: &mut Vec<u8>,
    map: bool,
    n: u64,
    mut entry: impl FnMut(&mut Rng, &mut Vec<u8>, u64),
) {
    let major = if map { 5 } else { 4 };
    let indefinite = r.below(3) == 0;
    if indefinite {
        out.push(major << 5 | 31)
    } else {
        head(r, out, major, n)
    }
    for i in 0..n {
        entry(r, out, i);
    }
    if indefinite {
        out.push(0xff);
    }
}

fn bytes(r: &mut Rng, out: &mut Vec<u8>) {
    let indefinite = r.below(3) == 0;
    let chunks = if indefinite { r.below(3) } else { 1 };
    if indefinite {
        out.push(0x5f);
    }
    for _ in 0..chunks {
        let n = [0, 1, 3, 25][r.below(4) as usize];
        head(r, out, 2, n);
        out.extend((0..n).map(|_| r.next() as u8));
    }
    if indefinite {
        out.push(0xff);
    }
}

fn uint(r: &mut Rng, out: &mut Vec<u8>) {
    let n = number(r);
    head(r, out, 0, n)
}

/// An input for the readers `item` seldom hits.
fn typed(r: &mut Rng, out: &mut Vec<u8>) {
    match r.below(5) {
        0 => {
            let n = r.below(4);
            container(r, out, true, n, |r, out, _| {
                uint(r, out);
                bytes(r, out)
            })
        }
        1 => {
            let n = if r.below(6) == 0 { r.below(4) } else { 2 };
            container(r, out, false, n, |r, out, i| {
                if i == 0 { bytes(r, out) } else { uint(r, out) }
            })
        }
        2 => {
            let mut inner = Vec::new();
            uint(r, &mut inner);
            if r.below(6) == 0 {
                uint(r, &mut inner);
            }
            let tag = if r.below(6) == 0 { 258 } else { 24 };
            head(r, out, 6, tag);
            head(r, out, 2, inner.len() as u64);
            out.extend(inner);
        }
        3 => {
            let n = if r.below(6) == 0 { r.below(5) } else { 3 };
            container(r, out, false, n, |r, out, i| {
                if i == 0 {
                    head(r, out, 0, 2)
                } else {
                    uint(r, out)
                }
            })
        }
        _ => string(r, out),
    }
}

/// One small change: a bit, a byte, a cut, an insertion or a removal.
fn mutate(r: &mut Rng, x: &mut Vec<u8>) {
    if x.is_empty() {
        return;
    }
    let at = r.below(x.len() as u64) as usize;
    match r.below(6) {
        0 => x[at] ^= 1 << r.below(8),
        1 => {
            x[at] = [
                0x00, 0x1b, 0x1c, 0x5f, 0x7f, 0x9f, 0xbf, 0xdf, 0xf6, 0xf7, 0xf8, 0xff,
            ][r.below(12) as usize]
        }
        2 => x[at] = r.next() as u8,
        3 => x.truncate(at),
        4 => x.insert(at, [0xff, 0x00, 0x9f, 0xf6][r.below(4) as usize]),
        _ => {
            x.remove(at);
        }
    }
}

fn main() {
    let mut inputs = BTreeSet::new();
    inputs.insert(Vec::new());
    for a in 0..=255u8 {
        inputs.insert(vec![a]);
        for b in [
            0x00, 0x05, 0x17, 0x18, 0x1f, 0x20, 0x41, 0x61, 0x80, 0x9f, 0xa0, 0xc0, 0xf6, 0xff,
        ] {
            inputs.insert(vec![a, b]);
        }
        // Eight bytes of argument, all ones, and something after them.
        inputs.insert([&[a], &[0xff; 8][..], &[0, 0]].concat());
    }
    let mut r = Rng(0x5061_6c6c_6173);
    while inputs.len() < 12_000 {
        let mut x = Vec::new();
        if r.below(3) == 0 {
            typed(&mut r, &mut x)
        } else {
            item(&mut r, &mut x, 3)
        }
        if x.len() > 80 {
            continue;
        }
        inputs.insert(x.clone());
        for _ in 0..2 {
            mutate(&mut r, &mut x);
            inputs.insert(x.clone());
        }
    }
    let names: Vec<_> = READERS.iter().map(|(name, _)| *name).collect();
    println!("input {} rfc", names.join(" "));
    for x in &inputs {
        let columns: Vec<_> = READERS.iter().map(|(_, read)| read(x)).collect();
        let rfc = match well_formed(x, 0, false, 0) {
            Ok(Some(end)) => end.to_string(),
            _ => "-".into(),
        };
        println!("{} {} {rfc}", hex::encode(x), columns.join(" "));
    }
}
