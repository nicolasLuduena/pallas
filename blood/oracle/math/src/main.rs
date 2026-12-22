//! Rows of `op, a, b, result` as raw 34-digit integers, from Rust Pallas. Left out: the powers
//! where Pallas and the ledger disagree (see `pkg/math/DEVIATIONS.md`).
use pallas_math::math::{FixedDecimal, FixedPrecision};

const ONE: &str = "10000000000000000000000000000000000";
const VALUES: [&str; 14] = [
    "0",
    "1",
    "-1",
    "3333333333333333333333333333333333",
    "-3333333333333333333333333333333334",
    "9999999999999999999999999999999999",
    ONE,
    "-10000000000000000000000000000000000",
    "15000000000000000000000000000000000",
    "-20000000000000000000000000000000000",
    "27182818284590452353602874043083282",
    "-71234567890123456789012345678901234",
    "250000000000000000000000000000000001",
    "-330000000000000000000000000000000000",
];

fn raw(s: &str) -> FixedDecimal {
    FixedDecimal::from_str(s, 34).unwrap()
}

fn digits(x: FixedDecimal) -> String {
    let text = x.to_string();
    let (sign, rest) = text.strip_prefix('-').map_or(("", text.as_str()), |r| ("-", r));
    let all = rest.replace('.', "");
    let kept = all.trim_start_matches('0');
    if kept.is_empty() { "0".into() } else { format!("{sign}{kept}") }
}

fn main() {
    for a in VALUES {
        let x = raw(a);
        println!("exp\t{a}\t0\t{}", digits(x.exp()));
        for (op, r) in [("round", x.round()), ("floor", x.floor()), ("ceil", x.ceil()), ("trunc", x.trunc())] {
            println!("{op}\t{a}\t0\t{}", digits(r));
        }
        if a != "0" && !a.starts_with('-') {
            println!("ln\t{a}\t0\t{}", digits(x.ln()));
        }
        for b in VALUES {
            let y = raw(b);
            println!("mul\t{a}\t{b}\t{}", digits(&x * &y));
            println!("add\t{a}\t{b}\t{}", digits(&x + &y));
            println!("sub\t{a}\t{b}\t{}", digits(&x - &y));
            if b != "0" {
                println!("div\t{a}\t{b}\t{}", digits(&x / &y));
            }
            let disagrees = (a == "0" && b.starts_with('-'))
                || (b == ONE && !a.starts_with('-') && a != "0" && a != ONE);
            if !disagrees {
                println!("pow\t{a}\t{b}\t{}", digits(x.pow(&y)));
            }
        }
    }
}
