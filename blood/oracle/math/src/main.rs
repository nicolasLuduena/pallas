//! Rows of `op, precision, a, b, result` from Rust Pallas, operands as raw integers:
//! `cargo run > ../../pkg/math/vectors/rust-ops.tsv`. A panic is a row too. Operations that scale
//! use precision 34 only, because Pallas always scales by 10^34.
use pallas_math::math::{ExpOrdering, FixedDecimal, FixedPrecision};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Edges around the rounding points, signed below.
const EDGES: [&str; 16] = [
    "0",
    "1",
    "2",
    "3333333333333333333333333333333333",
    "3333333333333333333333333333333334",
    "4999999999999999999999999999999999",
    "5000000000000000000000000000000000",
    "5000000000000000000000000000000001",
    "9999999999999999999999999999999999",
    "10000000000000000000000000000000000",
    "10000000000000000000000000000000001",
    "15000000000000000000000000000000000",
    "20000000000000000000000000000000000",
    "27182818284590452353602874043083282",
    "30000000000000000000000000000000000",
    "783333333333333333333333333333333333",
];

fn raw(s: &str, precision: u64) -> FixedDecimal {
    FixedDecimal::from_str(s, precision).unwrap()
}

/// SplitMix64, so the rows are the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    /// Up to `max` digits, either sign, no leading zero.
    fn number(&mut self, max: u64) -> String {
        let len = 1 + self.next() % max;
        let digits: String = (0..len).map(|_| char::from(b'0' + (self.next() % 10) as u8)).collect();
        let digits = digits.trim_start_matches('0');
        match (digits, self.next() % 2) {
            ("", _) => "0".into(),
            (d, 0) => d.into(),
            (d, _) => format!("-{d}"),
        }
    }
}

fn row(op: &str, precision: u64, a: &str, b: &str, f: impl FnOnce() -> String) {
    let result = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| "PANIC".into());
    println!("{op}\t{precision}\t{a}\t{b}\t{result}");
}

fn unary(precision: u64, a: &str) {
    let x = raw(a, precision);
    row("show", precision, a, "0", || x.to_string());
    row("neg", precision, a, "0", || (-&x).to_string());
    row("round", precision, a, "0", || x.round().to_string());
    row("floor", precision, a, "0", || x.floor().to_string());
    row("ceil", precision, a, "0", || x.ceil().to_string());
    row("trunc", precision, a, "0", || x.trunc().to_string());
}

fn binary(a: &str, b: &str) {
    let (x, y) = (raw(a, 34), raw(b, 34));
    row("add", 34, a, b, || (&x + &y).to_string());
    row("sub", 34, a, b, || (&x - &y).to_string());
    row("mul", 34, a, b, || (&x * &y).to_string());
    row("div", 34, a, b, || (&x / &y).to_string());
}

fn transcendental(a: &str) {
    let x = raw(a, 34);
    row("exp", 34, a, "0", || x.exp().to_string());
    row("ln", 34, a, "0", || x.ln().to_string());
}

fn pow(a: &str, b: &str) {
    row("pow", 34, a, b, || raw(a, 34).pow(&raw(b, 34)).to_string());
}

fn compare(max_n: u64, bound: i64, a: &str, b: &str) {
    row(&format!("cmp {max_n} {bound}"), 34, a, b, || {
        let r = raw(a, 34).exp_cmp(max_n, bound, &raw(b, 34));
        let name = match r.estimation {
            ExpOrdering::GT => "GT",
            ExpOrdering::LT => "LT",
            ExpOrdering::UNKNOWN => "Unknown",
        };
        format!("{name} {} {}", r.iterations, r.approx)
    });
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(152);
    let mut edges: Vec<String> = EDGES.iter().map(|e| e.to_string()).collect();
    edges.extend(EDGES[1..].iter().map(|e| format!("-{e}")));

    for a in &edges {
        unary(34, a);
        transcendental(a);
        for b in &edges {
            binary(a, b);
            pow(a, b);
            for bound in [3, 1, -2] {
                compare(1000, bound, a, b);
            }
        }
    }
    // Every last digit and half at a precision small enough to list.
    for n in -45..=45 {
        for precision in [1, 2, 3, 30] {
            unary(precision, &n.to_string());
        }
    }
    for _ in 0..2000 {
        unary(34, &rng.number(60));
        binary(&rng.number(70), &rng.number(70));
    }
    for _ in 0..500 {
        transcendental(&rng.number(36));
        pow(&rng.number(36), &rng.number(35));
        compare(1 + rng.next() % 12, 3, &rng.number(36), &rng.number(36));
    }
    for s in ["", "-", "+1", "1.0", " 1", "1 ", "1\n", "1e3", "--1", "1-", "1_0", "0x1", "a", "00", "-0", "007"] {
        let read = FixedDecimal::from_str(s, 34).map_or("ERROR".into(), |x| x.to_string());
        println!("from_str\t34\t{s:?}\t0\t{read}");
    }
}
