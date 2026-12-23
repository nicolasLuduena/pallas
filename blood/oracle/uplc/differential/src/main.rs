//! Differential vectors against amaru-uplc 0.1.0.
//!
//! usage: uplc-oracle <seed> <builtin calls per builtin and language> <random terms per language>
//!        uplc-oracle flat <seed> <conformance.txt> <number of cases>
//!
//! The first form prints one evaluation per line, tab separated:
//!
//!     <language 1|2|3> <ok|fail|panic> <cpu> <mem> <program text> <flat hex of the result, or ->
//!
//! `-` stands for a result amaru cannot write as flat. Programs run on amaru's default cost models
//! under a budget too large to run out. `panic` means that amaru did.
//!
//! The second form damages the flat programs of the conformance suite and prints what amaru's strict
//! decoder makes of each, for Plutus V3 at protocol version 11:
//!
//!     <flat hex> <ok|err|panic> <flat hex of the decoded program, or ->
use amaru_uplc::{
    arena::Arena,
    binder::DeBruijn,
    flat,
    machine::{ExBudget, PlutusVersion},
    syn::parse_program,
};

/// xorshift64*
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 8) % n
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len() as u64) as usize]
    }
}

/// Argument kinds, by the builtins' signatures.
#[derive(Clone, Copy, PartialEq)]
enum K { Int, Small, Byte, Bytes, Str, Bool, Unit, Data, ListAny, ListData, ListPair, ListInt, Pair, Any, Key, Sig, Msg32 }
use K::*;

const BUILTINS: &[(&str, usize, &[K])] = &[
    ("addInteger", 0, &[Int, Int]), ("subtractInteger", 0, &[Int, Int]), ("multiplyInteger", 0, &[Int, Int]),
    ("divideInteger", 0, &[Int, Int]), ("quotientInteger", 0, &[Int, Int]), ("remainderInteger", 0, &[Int, Int]),
    ("modInteger", 0, &[Int, Int]), ("equalsInteger", 0, &[Int, Int]), ("lessThanInteger", 0, &[Int, Int]),
    ("lessThanEqualsInteger", 0, &[Int, Int]),
    ("appendByteString", 0, &[Bytes, Bytes]), ("consByteString", 0, &[Byte, Bytes]),
    ("sliceByteString", 0, &[Small, Small, Bytes]), ("lengthOfByteString", 0, &[Bytes]),
    ("indexByteString", 0, &[Bytes, Small]), ("equalsByteString", 0, &[Bytes, Bytes]),
    ("lessThanByteString", 0, &[Bytes, Bytes]), ("lessThanEqualsByteString", 0, &[Bytes, Bytes]),
    ("sha2_256", 0, &[Bytes]), ("sha3_256", 0, &[Bytes]), ("blake2b_256", 0, &[Bytes]),
    ("verifyEd25519Signature", 0, &[Key, Bytes, Sig]), ("appendString", 0, &[Str, Str]),
    ("equalsString", 0, &[Str, Str]), ("encodeUtf8", 0, &[Str]), ("decodeUtf8", 0, &[Bytes]),
    ("ifThenElse", 1, &[Bool, Any, Any]), ("chooseUnit", 1, &[Unit, Any]), ("trace", 1, &[Str, Any]),
    ("fstPair", 2, &[Pair]), ("sndPair", 2, &[Pair]), ("chooseList", 2, &[ListAny, Any, Any]),
    ("mkCons", 1, &[Int, ListInt]), ("mkCons", 1, &[Data, ListData]), ("mkCons", 1, &[Any, ListAny]),
    ("headList", 1, &[ListAny]), ("tailList", 1, &[ListAny]), ("nullList", 1, &[ListAny]),
    ("chooseData", 1, &[Data, Any, Any, Any, Any, Any]), ("constrData", 0, &[Small, ListData]),
    ("mapData", 0, &[ListPair]), ("listData", 0, &[ListData]), ("iData", 0, &[Int]), ("bData", 0, &[Bytes]),
    ("unConstrData", 0, &[Data]), ("unMapData", 0, &[Data]), ("unListData", 0, &[Data]),
    ("unIData", 0, &[Data]), ("unBData", 0, &[Data]), ("equalsData", 0, &[Data, Data]),
    ("serialiseData", 0, &[Data]), ("mkPairData", 0, &[Data, Data]), ("mkNilData", 0, &[Unit]),
    ("mkNilPairData", 0, &[Unit]), ("verifyEcdsaSecp256k1Signature", 0, &[Bytes, Msg32, Sig]),
    ("verifySchnorrSecp256k1Signature", 0, &[Key, Bytes, Sig]), ("keccak_256", 0, &[Bytes]),
    ("blake2b_224", 0, &[Bytes]), ("integerToByteString", 0, &[Bool, Small, Int]),
    ("byteStringToInteger", 0, &[Bool, Bytes]), ("andByteString", 0, &[Bool, Bytes, Bytes]),
    ("orByteString", 0, &[Bool, Bytes, Bytes]), ("xorByteString", 0, &[Bool, Bytes, Bytes]),
    ("complementByteString", 0, &[Bytes]), ("readBit", 0, &[Bytes, Small]),
    ("writeBits", 0, &[Bytes, ListInt, Bool]), ("replicateByte", 0, &[Small, Byte]),
    ("shiftByteString", 0, &[Bytes, Small]), ("rotateByteString", 0, &[Bytes, Small]),
    ("countSetBits", 0, &[Bytes]), ("findFirstSetBit", 0, &[Bytes]), ("ripemd_160", 0, &[Bytes]),
];

/// Whether scripts could use a builtin at protocol version 10, the newest amaru models: it fails or
/// misprices the others. V2 did have the integer conversions then, but without cost parameters.
fn available(name: &str, lang: u8) -> bool {
    let at = BUILTINS.iter().position(|b| b.0 == name).unwrap();
    let first = |n: &str| BUILTINS.iter().position(|b| b.0 == n).unwrap();
    let batch1 = name != "serialiseData" && at < first("verifyEcdsaSecp256k1Signature");
    let batch23 = name == "serialiseData" || (!batch1 && at < first("keccak_256"));
    lang == 3 || batch1 || (lang == 2 && batch23)
}

fn int(r: &mut Rng) -> String {
    const EDGES: &[&str] = &[
        "0", "1", "-1", "2", "-2", "7", "255", "256", "-256", "257", "9223372036854775807",
        "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "18446744073709551615",
        "18446744073709551616", "-18446744073709551615", "-18446744073709551616", "-18446744073709551617",
        "340282366920938463463374607431768211455", "340282366920938463463374607431768211456",
        "-340282366920938463463374607431768211456",
    ];
    match r.below(4) {
        0 => r.pick(EDGES).to_string(),
        1 => format!("{}{}", if r.below(2) == 0 { "" } else { "-" }, r.next()),
        2 => {
            let mut s = String::from(if r.below(2) == 0 { "" } else { "-" });
            s.push((b'1' + r.below(9) as u8) as char);
            for _ in 0..r.below(120) { s.push((b'0' + r.below(10) as u8) as char) }
            s
        }
        _ => (r.below(41) as i64 - 20).to_string(),
    }
}
fn small(r: &mut Rng) -> String {
    match r.below(12) { 0 => int(r), 1 => "8192".into(), 2 => "8193".into(), _ => (r.below(300) as i64 - 60).to_string() }
}
fn hex_of(r: &mut Rng, n: u64) -> String {
    let fill = r.below(6);
    (0..n).map(|_| format!("{:02x}", match fill { 0 => 0, 1 => 0xff, 2 => 0x41 + r.below(20), _ => r.below(256) })).collect()
}
fn bytes(r: &mut Rng) -> String {
    let n = match r.below(4) { 0 => r.below(3), 1 => r.below(200), _ => r.below(34) };
    format!("#{}", hex_of(r, n))
}
fn string(r: &mut Rng) -> String {
    let n = r.below(24);
    let mut s = String::from("\"");
    for _ in 0..n {
        s.push(match r.below(8) { 0 => 'é', 1 => '𝔘', 2 => '€', _ => (b'a' + r.below(26) as u8) as char })
    }
    s + "\""
}
fn data(r: &mut Rng, depth: u64) -> String {
    let many = |r: &mut Rng, f: &dyn Fn(&mut Rng) -> String| -> String {
        let n = r.below(4);
        (0..n).map(|_| f(r)).collect::<Vec<_>>().join(", ")
    };
    match r.below(if depth == 0 { 2 } else { 5 }) {
        0 => format!("I {}", int(r)),
        1 => format!("B {}", bytes(r)),
        2 => { let t = *r.pick(&[0, 1, 6, 7, 127, 128, 1000]); format!("Constr {} [{}]", t, many(r, &|r| data(r, depth - 1))) }
        3 => format!("List [{}]", many(r, &|r| data(r, depth - 1))),
        _ => format!("Map [{}]", many(r, &|r| format!("({}, {})", data(r, depth - 1), data(r, depth - 1)))),
    }
}
/// A type and a value of it, written as inside a list or pair.
fn typed(r: &mut Rng, depth: u64) -> (String, String) {
    match r.below(if depth == 0 { 6 } else { 9 }) {
        0 => ("integer".into(), int(r)),
        1 => ("bytestring".into(), bytes(r)),
        2 => ("string".into(), string(r)),
        3 => ("bool".into(), if r.below(2) == 0 { "True" } else { "False" }.into()),
        4 => ("unit".into(), "()".into()),
        5 => ("data".into(), data(r, 1)),
        6 | 7 => list(r, depth - 1),
        _ => { let (a, x) = typed(r, depth - 1); let (b, y) = typed(r, depth - 1); (format!("(pair {a} {b})"), format!("({x}, {y})")) }
    }
}
fn like(r: &mut Rng, ty: &str) -> String {
    loop { let (t, v) = typed(r, 0); if t == ty { return v } }
}
fn list(r: &mut Rng, depth: u64) -> (String, String) {
    let (t, v) = typed(r, depth.min(1));
    let n = r.below(5);
    let mut items = vec![v];
    if !t.starts_with('(') { for _ in 1..n.max(1) { items.push(like(r, &t)) } }
    if n == 0 { items.clear() }
    (format!("(list {t})"), format!("[{}]", items.join(", ")))
}
fn con((t, v): (String, String)) -> String {
    if t == "data" { format!("(con data ({v}))") } else { format!("(con {t} {v})") }
}
fn arg(r: &mut Rng, k: K) -> String {
    // One in thirty has whatever type it likes.
    let k = if r.below(30) == 0 { Any } else { k };
    match k {
        Int => format!("(con integer {})", int(r)),
        Small => format!("(con integer {})", small(r)),
        Byte => format!("(con integer {})", if r.below(3) == 0 { int(r) } else { r.below(256).to_string() }),
        Bytes => format!("(con bytestring {})", bytes(r)),
        Key => format!("(con bytestring #{})", { let n = if r.below(9) == 0 { 31 } else { 32 }; hex_of(r, n) }),
        Msg32 => format!("(con bytestring #{})", { let n = if r.below(9) == 0 { 33 } else { 32 }; hex_of(r, n) }),
        Sig => format!("(con bytestring #{})", { let n = if r.below(9) == 0 { 65 } else { 64 }; hex_of(r, n) }),
        Str => format!("(con string {})", string(r)),
        Bool => format!("(con bool {})", if r.below(2) == 0 { "True" } else { "False" }),
        Unit => "(con unit ())".into(),
        Data => format!("(con data ({}))", data(r, 3)),
        ListAny => con(list(r, 1)),
        ListData => { let n = r.below(4); format!("(con (list data) [{}])", (0..n).map(|_| data(r, 2)).collect::<Vec<_>>().join(", ")) }
        ListPair => { let n = r.below(4); format!("(con (list (pair data data)) [{}])", (0..n).map(|_| format!("({}, {})", data(r, 1), data(r, 1))).collect::<Vec<_>>().join(", ")) }
        ListInt => { let n = r.below(6); format!("(con (list integer) [{}])", (0..n).map(|_| if r.below(9) == 0 { int(r) } else { r.below(90).to_string() }).collect::<Vec<_>>().join(", ")) }
        Pair => { let (a, x) = typed(r, 1); let (b, y) = typed(r, 1); con((format!("(pair {a} {b})"), format!("({x}, {y})"))) }
        Any => if r.below(6) == 0 { "(lam x x)".into() } else { con(typed(r, 1)) },
    }
}

/// A random closed term; `vars` binders are in scope.
fn term(r: &mut Rng, size: u64, vars: u64, core11: bool) -> String {
    if size <= 1 {
        return match r.below(6) {
            0..=2 if vars > 0 => format!("v{}", r.below(vars)),
            3 => format!("(constr {})", r.below(3)).replace("(constr", if core11 { "(constr" } else { "(con integer" }),
            4 => "(builtin addInteger)".into(),
            5 if r.below(4) == 0 => "(error)".into(),
            _ => format!("(con integer {})", r.below(5)),
        };
    }
    let left = 1 + r.below(size - 1);
    let right = (size - left).max(1);
    match r.below(if core11 { 11 } else { 8 }) {
        0 | 1 => format!("(lam v{} {})", vars, term(r, size - 1, vars + 1, core11)),
        2 | 3 => format!("[(lam v{} {}) {}]", vars, term(r, left, vars + 1, core11), term(r, right, vars, core11)),
        4 => format!("[{} {}]", term(r, left, vars, core11), term(r, right, vars, core11)),
        5 => format!("(force (delay {}))", term(r, size - 1, vars, core11)),
        6 => format!("(delay {})", term(r, size - 1, vars, core11)),
        7 => format!("[(builtin addInteger) {} {}]", term(r, left, vars, core11), term(r, right, vars, core11)),
        8 => format!("(constr {} {} {})", r.below(4), term(r, left, vars, core11), term(r, right, vars, core11)),
        _ => {
            let n = 1 + r.below(3);
            let branches: Vec<_> = (0..n).map(|_| {
                let k = r.below(3);
                let mut body = term(r, right, vars + k, core11);
                for i in (0..k).rev() { body = format!("(lam v{} {})", vars + i, body) }
                body
            }).collect();
            let m = r.below(3);
            let fields: Vec<_> = (0..m).map(|_| term(r, 1 + left / 3, vars, core11)).collect();
            format!("(case (constr {} {}) {})", r.below(n + 1), fields.join(" "), branches.join(" "))
        }
    }
}

fn run(lang: u8, text: &str) {
    let text2 = text.to_string();
    let out = std::panic::catch_unwind(move || {
        let arena = Arena::new();
        let program = parse_program(&arena, &text2).into_result().unwrap_or_else(|e| panic!("{e:?}: {text2}"));
        let version = match lang { 1 => PlutusVersion::V1, 2 => PlutusVersion::V2, _ => PlutusVersion::V3 };
        let r = program.eval_version_budget(&arena, version, ExBudget::max());
        match r.term {
            Err(_) => "fail\t0\t0".to_string(),
            Ok(t) => {
                let b = r.info.consumed_budget;
                let whole: &amaru_uplc::program::Program<DeBruijn> =
                    amaru_uplc::program::Program::new(&arena, program.version, t);
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flat::encode(whole)));
                let hex = match result { Ok(Ok(bytes)) => hex::encode(bytes), _ => "-".into() };
                format!("ok\t{}\t{}\t{}", b.cpu, b.mem, hex)
            }
        }
    });
    let line = out.unwrap_or_else(|_| "panic\t0\t0".into());
    let mut parts = line.split('\t');
    let (o, c, m) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
    println!("{lang}\t{o}\t{c}\t{m}\t{text}\t{}", parts.next().unwrap_or("-"));
}

fn main() {
    // The Rust parser and machine recurse deeply.
    std::thread::Builder::new().stack_size(1 << 30).spawn(generate).unwrap().join().unwrap();
}

/// One bit flipped, one byte replaced, dropped or doubled, a cut, or a splice of two programs.
fn damage(r: &mut Rng, all: &[Vec<u8>]) -> Vec<u8> {
    let mut b = r.pick(all).clone();
    let at = r.below(b.len() as u64) as usize;
    match r.below(8) {
        0..=2 => b[at] ^= 1 << r.below(8),
        3 => b[at] = r.next() as u8,
        4 => { b.remove(at); }
        5 => b.insert(at, r.next() as u8),
        6 => b.truncate(at),
        _ => { let other = r.pick(all); let from = r.below(other.len() as u64) as usize; b.truncate(at); b.extend(&other[from..]) }
    }
    b
}

fn damaged(seed: u64, manifest: &str, count: u64) {
    let text = std::fs::read(manifest).unwrap();
    let mut all = vec![];
    let mut at = 0;
    while at < text.len() {
        let eol = at + text[at..].iter().position(|c| *c == b'\n').unwrap();
        let head: Vec<_> = std::str::from_utf8(&text[at..eol]).unwrap().split(' ').map(String::from).collect();
        let (a, b): (usize, usize) = (head[5].parse().unwrap(), head[6].parse().unwrap());
        let n: i64 = head[7].parse().unwrap();
        let from = eol + 1 + a + 1 + b + 1;
        let end = from + n.max(0) as usize;
        // Long programs drown the vector file.
        if n > 0 && n < 600 { all.push(hex::decode(&text[from..end]).unwrap()) }
        at = end + 1;
    }
    let mut r = Rng(seed);
    for _ in 0..count {
        let bytes = damage(&mut r, &all);
        let input = bytes.clone();
        let out = std::panic::catch_unwind(move || {
            let arena = Arena::new();
            match flat::decode_strict::<DeBruijn>(&arena, &input, PlutusVersion::V3, 11) {
                Err(_) => "err\t-".to_string(),
                Ok(p) => {
                    let again = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flat::encode(p)));
                    match again { Ok(Ok(b)) => format!("ok\t{}", hex::encode(b)), _ => "ok\t-".into() }
                }
            }
        });
        println!("{}\t{}", hex::encode(bytes), out.unwrap_or_else(|_| "panic\t-".into()));
    }
}

/// Appends what amaru makes of the script in the last column: `same` when it decodes and encodes back
/// to the same bytes, `differs` when it encodes otherwise, or `err`.
fn scripts(file: &str) {
    for line in std::fs::read_to_string(file).unwrap().lines() {
        let f: Vec<_> = line.split('\t').collect();
        let lang = match f[1] { "1" => PlutusVersion::V1, "2" => PlutusVersion::V2, _ => PlutusVersion::V3 };
        let script = hex::decode(f[f.len() - 1]).unwrap();
        // The head of the CBOR byte string around the program.
        let head = match script[0] { 0x40..=0x57 => 1, 0x58 => 2, 0x59 => 3, 0x5a => 5, _ => panic!("head") };
        let arena = Arena::new();
        let out = match flat::decode_strict::<DeBruijn>(&arena, &script[head..], lang, f[2].parse().unwrap()) {
            Ok(p) => if flat::encode(p).unwrap() == script[head..] { "same" } else { "differs" },
            Err(_) => "err",
        };
        println!("{}\t{out}\t{}", f[..f.len() - 1].join("\t"), f[f.len() - 1]);
    }
}

fn generate() {
    std::panic::set_hook(Box::new(|i| if i.to_string().contains("program") { eprintln!("{i}") }));
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words[0] == "flat" {
        return damaged(words[1].parse().unwrap(), &words[2], words[3].parse().unwrap());
    }
    if words[0] == "scripts" { return scripts(&words[1]); }
    let args: Vec<u64> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    let mut r = Rng(args[0]);
    for (name, forces, kinds) in BUILTINS {
        for lang in 1..=3u8 {
            for _ in 0..if available(name, lang) { args[1] } else { 0 } {
                let mut head = format!("(builtin {name})");
                for _ in 0..*forces { head = format!("(force {head})") }
                let all: Vec<_> = kinds.iter().map(|k| arg(&mut r, *k)).collect();
                run(lang, &format!("(program 1.0.0 [{head} {}])", all.join(" ")));
            }
        }
    }
    for lang in 1..=3u8 {
        for _ in 0..args[2] {
            let size = 2 + r.below(40);
            let core11 = lang == 3;
            let t = term(&mut r, size, 0, core11);
            run(lang, &format!("(program {} {t})", if core11 { "1.1.0" } else { "1.0.0" }));
        }
    }
}
