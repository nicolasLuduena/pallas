//! What Rust Pallas's scanner reports for hostile input. One line per case:
//! `<input hex> <end offsets, or -> <none|malformed|deep> <position> <at_boundary>`.
use pallas_codec::scan::{ScanError, Scanner};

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

/// A head of any major type whose argument, in any width, is at most `arg`.
fn head(r: &mut Rng, major: u8, arg: u64, out: &mut Vec<u8>) {
    let arg = r.below(arg + 1);
    match r.below(12) {
        0 => out.extend([major << 5 | 24, arg as u8]),
        1 => out.extend([major << 5 | 25, 0, arg as u8]),
        2 => out.extend([major << 5 | 26, 0, 0, 0, arg as u8]),
        3 => out.extend([major << 5 | 27, 0, 0, 0, 0, 0, 0, 0, arg as u8]),
        _ => out.push(major << 5 | arg as u8),
    }
}

fn item(r: &mut Rng, depth: u64, out: &mut Vec<u8>) {
    let major = r.below(8) as u8;
    let major = if depth == 0 && (4..7).contains(&major) { 0 } else { major };
    match major {
        2 | 3 if r.below(4) == 0 => {
            out.push(major << 5 | 31);
            for _ in 0..r.below(3) {
                let len = r.below(4) as u8;
                out.push(major << 5 | len);
                out.extend((0..len).map(|_| b'a'));
            }
            out.push(0xff);
        }
        2 | 3 => {
            let len = r.below(6) as u8;
            if r.below(3) == 0 { out.extend([major << 5 | 24, len]) } else { out.push(major << 5 | len) }
            out.extend((0..len).map(|_| b'b'));
        }
        4 | 5 => {
            let n = r.below(4);
            let indefinite = r.below(2) == 0;
            out.push(major << 5 | if indefinite { 31 } else { n as u8 });
            for _ in 0..n * (major as u64 - 3) {
                item(r, depth - 1, out);
            }
            if indefinite {
                out.push(0xff);
            }
        }
        6 => { head(r, 6, 23, out); item(r, depth - 1, out); }
        7 => out.push([0xf4, 0xf5, 0xf6, 0xf7][r.below(4) as usize]),
        _ => head(r, major, 23, out),
    }
}

fn main() {
    let mut r = Rng(0x9e37_79b9);
    for case in 0..4000 {
        let mut data = vec![];
        for _ in 0..1 + r.below(3) {
            item(&mut r, 4, &mut data);
        }
        match case % 4 {
            0 => {}
            1 => data.truncate(1 + r.below(data.len() as u64) as usize),
            2 => for _ in 0..1 + r.below(3) {
                let at = r.below(data.len() as u64) as usize;
                data[at] ^= 1 << r.below(8);
            },
            _ => {
                let at = r.below(data.len() as u64 + 1) as usize;
                let odd = [0xff, 0x1c, 0x1f, 0x5f, 0x9f, 0xbf, 0x9b, 0xdf, 0xf8, 0xc0][r.below(10) as usize];
                data.insert(at, odd);
            }
        }
        let mut s = Scanner::default();
        let mut ends = vec![];
        let status = loop {
            match s.scan(&data) {
                Ok(Some(end)) => ends.push(end.to_string()),
                Ok(None) => break "none",
                Err(ScanError::Malformed) => break "malformed",
                Err(_) => break "deep",
            }
        };
        let input: String = data.iter().map(|b| format!("{b:02x}")).collect();
        let ends = if ends.is_empty() { "-".into() } else { ends.join(",") };
        println!("{input} {ends} {status} {} {}", s.position(), s.at_boundary(&data));
    }
}
