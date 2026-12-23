//! Random values of the types of each era, written from the CDDL and then bent: other lengths and
//! length forms, wide heads, repeats, missing, null, extra and unknown fields.
use crate::{encoded, fresh_output, short, whole};
use pallas_codec::minicbor::{Decode, Encode};
use pallas_primitives::{alonzo, babbage};
use std::fmt::Write as _;

/// xorshift64*, so a run is repeatable without a dependency.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

/// A value under construction. `odd` is how rarely something is bent: one in `odd` times.
struct Gen {
    r: Rng,
    out: Vec<u8>,
    odd: u64,
}

impl Gen {
    fn head(&mut self, major: u8, n: u64) {
        let least = match n {
            0..=23 => 0,
            24..=0xff => 1,
            0x100..=0xffff => 2,
            0x1_0000..=0xffff_ffff => 3,
            _ => 4,
        };
        let width = if self.r.one_in(self.odd * 2) { least + self.r.below(5 - least) } else { least };
        let bytes = n.to_be_bytes();
        match width {
            0 => self.out.push(major << 5 | n as u8),
            w => {
                self.out.push(major << 5 | (23 + w as u8));
                self.out.extend(&bytes[8 - (1 << (w - 1))..]);
            }
        }
    }
    fn uint(&mut self) {
        let n = self.r.next();
        let n = n >> self.r.below(64);
        self.head(0, n);
    }
    fn small(&mut self, max: u64) {
        let n = if self.r.one_in(self.odd * 3) { self.r.next() } else { self.r.below(max) };
        self.head(0, n);
    }
    fn int(&mut self) {
        let n = self.r.next();
        let n = n >> (1 + self.r.below(63));
        let major = self.r.below(2) as u8;
        self.head(major, n);
    }
    fn bytes(&mut self, len: u64) {
        let len = if self.r.one_in(self.odd * 4) { len + 1 } else if self.r.one_in(self.odd * 4) { len.saturating_sub(1) } else { len };
        self.head(2, len);
        for _ in 0..len {
            let b = self.r.next() as u8;
            self.out.push(b);
        }
    }
    fn null(&mut self) {
        self.out.push(0xf6);
    }
    fn bend(&mut self) -> bool {
        self.r.one_in(self.odd * 4)
    }
    /// An array or map of `n` elements or pairs, in either form.
    fn list(&mut self, major: u8, n: u64, mut item: impl FnMut(&mut Self, u64)) {
        let indefinite = self.r.one_in(4);
        if indefinite {
            self.out.push(major << 5 | 31);
        } else {
            self.head(major, n);
        }
        for i in 0..n {
            item(self, i);
        }
        if indefinite {
            self.out.push(0xff);
        }
    }
    /// A record of the given fields, sometimes one short or one long.
    fn record(&mut self, fields: &[&dyn Fn(&mut Self)]) {
        let mut n = fields.len() as u64;
        if self.bend() {
            n = if self.r.one_in(2) { n + 1 } else { n - 1 };
        }
        self.list(4, n, |g, i| match fields.get(i as usize) {
            Some(f) => f(g),
            None => g.null(),
        });
    }
    /// A record written as a map. `required` keys are nearly always there, others one time in `rare`.
    fn keyed(&mut self, required: u64, rare: u64, fields: &[(u64, &dyn Fn(&mut Self))]) {
        let mut chosen: Vec<usize> = (0..fields.len())
            .filter(|&i| {
                if fields[i].0 < required { !self.bend() } else { self.r.one_in(rare) }
            })
            .collect();
        for i in (1..chosen.len()).rev() {
            if self.r.one_in(3) {
                chosen.swap(i, self.r.below(i as u64 + 1) as usize);
            }
        }
        if self.bend() && !chosen.is_empty() {
            chosen.push(chosen[0]);
        }
        let unknown = self.bend();
        let n = chosen.len() as u64 + unknown as u64;
        self.list(5, n, |g, i| match chosen.get(i as usize) {
            Some(&f) => {
                g.head(0, fields[f].0);
                if g.bend() { g.null() } else { fields[f].1(g) }
            }
            None => {
                let key = 25 + g.r.below(20);
                g.head(0, key);
                g.uint();
            }
        });
    }
    /// A map whose keys sometimes repeat.
    fn table(&mut self, n: u64, key: impl Fn(&mut Self), value: impl Fn(&mut Self)) {
        let mut last: Option<Vec<u8>> = None;
        self.list(5, n, |g, _| {
            let again = g.r.one_in(6);
            match &last {
                Some(bytes) if again => g.out.extend(bytes),
                _ => {
                    let at = g.out.len();
                    key(g);
                    last = Some(g.out[at..].to_vec());
                }
            }
            value(g);
        });
    }
    fn rational(&mut self) {
        self.head(6, 30);
        self.record(&[&|g| g.small(1000), &|g| {
            let n = 1 + g.r.below(1000);
            g.head(0, n)
        }]);
    }
    fn credential(&mut self) {
        self.record(&[&|g| g.small(2), &|g| g.bytes(28)]);
    }
    fn assets(&mut self, amount: &dyn Fn(&mut Self)) {
        let n = self.r.below(4);
        self.table(n, |g| g.bytes(28), |g| {
            let n = g.r.below(4);
            g.table(n, |g| { let len = if g.r.one_in(30) { 33 } else { g.r.below(33) }; g.bytes(len) }, |g| {
                if g.r.one_in(5) { g.head(0, 0) } else { amount(g) }
            });
        });
    }
    fn value(&mut self) {
        match self.r.below(8) {
            0..=2 => self.uint(),
            3..=6 => self.record(&[&|g| g.uint(), &|g| g.assets(&|g| g.uint())]),
            _ => self.int(),
        }
    }
    fn legacy_output(&mut self) {
        let n = 2 + self.r.below(2);
        self.list(4, n, |g, i| match i {
            0 => g.bytes(57),
            1 => g.value(),
            _ if g.bend() => g.null(),
            _ => g.bytes(32),
        });
    }
    fn data(&mut self, depth: u64) {
        match self.r.below(if depth == 0 { 2 } else { 5 }) {
            0 => self.int(),
            1 => { let len = self.r.below(20); self.bytes(len) }
            2 => { let n = self.r.below(3); self.list(4, n, |g, _| g.data(depth - 1)) }
            3 => { let n = self.r.below(3); self.list(5, n, |g, _| { g.data(depth - 1); g.data(depth - 1) }) }
            _ => {
                let tag = 121 + self.r.below(7);
                self.head(6, tag);
                let n = self.r.below(3);
                self.list(4, n, |g, _| g.data(depth - 1));
            }
        }
    }
    fn script(&mut self, depth: u64) {
        let kind = if depth == 0 { [0, 4, 5][self.r.below(3) as usize] } else { self.r.below(6) };
        let several = |g: &mut Self| { let n = g.r.below(3); g.list(4, n, |g, _| g.script(depth.saturating_sub(1))) };
        match kind {
            0 => self.record(&[&|g| g.head(0, 0), &|g| g.bytes(28)]),
            1 | 2 => self.record(&[&|g| g.head(0, kind), &several]),
            3 => self.record(&[&|g| g.head(0, 3), &|g| g.int(), &several]),
            _ => self.record(&[&|g| g.head(0, kind), &|g| g.uint()]),
        }
    }
    /// `#6.24(bytes)` around what `inner` writes.
    fn wrapped(&mut self, inner: impl Fn(&mut Self)) {
        let outer = std::mem::take(&mut self.out);
        inner(self);
        if self.bend() {
            self.out.push(0);
        }
        let held = std::mem::replace(&mut self.out, outer);
        let tag = if self.bend() { 25 } else { 24 };
        self.head(6, tag);
        self.head(2, held.len() as u64);
        self.out.extend(held);
    }
    fn output(&mut self) {
        if self.r.one_in(2) {
            return self.legacy_output();
        }
        self.keyed(2, 2, &[
            (0, &|g| g.bytes(57)),
            (1, &|g| g.value()),
            (2, &|g| {
                if g.r.one_in(2) {
                    g.record(&[&|g| g.head(0, 0), &|g| g.bytes(32)])
                } else {
                    g.record(&[&|g| g.head(0, 1), &|g| g.wrapped(|g| g.data(2))])
                }
            }),
            (3, &|g| g.wrapped(|g| {
                let kind = g.r.below(4);
                g.record(&[&|g| g.head(0, kind), &|g| if kind == 0 { g.script(2) } else { g.bytes(20) }])
            })),
        ]);
    }
    fn relay(&mut self) {
        let port: &dyn Fn(&mut Self) = &|g| if g.r.one_in(2) { g.null() } else { g.small(65536) };
        match self.r.below(3) {
            0 => self.record(&[&|g| g.head(0, 0), port,
                &|g| if g.r.one_in(2) { g.null() } else { g.bytes(4) },
                &|g| if g.r.one_in(2) { g.null() } else { g.bytes(16) }]),
            1 => self.record(&[&|g| g.head(0, 1), port, &|g| g.text("a.example")]),
            _ => self.record(&[&|g| g.head(0, 2), &|g| g.text("b.example")]),
        }
    }
    fn text(&mut self, s: &str) {
        self.head(3, s.len() as u64);
        self.out.extend(s.as_bytes());
    }
    fn certificate(&mut self) {
        let hash = |g: &mut Self| g.bytes(28);
        match self.r.below(8) {
            0 => self.record(&[&|g| g.head(0, 0), &|g| g.credential()]),
            1 => self.record(&[&|g| g.head(0, 1), &|g| g.credential()]),
            2 => self.record(&[&|g| g.head(0, 2), &|g| g.credential(), &hash]),
            3 => self.record(&[
                &|g| g.head(0, 3), &hash, &|g| g.bytes(32), &|g| g.uint(), &|g| g.uint(), &|g| g.rational(), &|g| g.bytes(29),
                &|g| { let n = g.r.below(3); g.list(4, n, |g, _| g.bytes(28)) },
                &|g| { let n = g.r.below(3); g.list(4, n, |g, _| g.relay()) },
                &|g| if g.r.one_in(2) { g.null() } else { g.record(&[&|g| g.text("https://c.example"), &|g| g.bytes(32)]) },
            ]),
            4 => self.record(&[&|g| g.head(0, 4), &hash, &|g| g.uint()]),
            5 => self.record(&[&|g| g.head(0, 5), &hash, &hash, &|g| g.bytes(32)]),
            6 => self.record(&[&|g| g.head(0, 6), &|g| g.record(&[&|g| g.small(2), &|g| {
                if g.r.one_in(3) { g.int() } else { let n = g.r.below(4); g.table(n, |g| g.credential(), |g| g.int()) }
            }])]),
            _ => { let kind = 7 + self.r.below(4); self.record(&[&|g| g.head(0, kind), &|g| g.credential()]) }
        }
    }
    fn costs(&mut self) {
        let n = self.r.below(3);
        self.table(n, |g| g.small(3), |g| { let n = g.r.below(5); g.list(4, n, |g, _| g.int()) });
    }
    fn update(&mut self) {
        let version = |g: &mut Self| g.record(&[&|g| g.small(12), &|g| g.small(3)]);
        let units = |g: &mut Self| g.record(&[&|g| g.uint(), &|g| g.uint()]);
        self.keyed(0, 4, &[
            (0, &|g| g.uint()), (1, &|g| g.uint()), (2, &|g| g.small(100_000)), (3, &|g| g.small(100_000)),
            (4, &|g| g.small(2000)), (5, &|g| g.uint()), (6, &|g| g.uint()), (7, &|g| g.small(100)),
            (8, &|g| g.small(1000)), (9, &|g| g.rational()), (10, &|g| g.rational()), (11, &|g| g.rational()),
            (12, &|g| g.rational()),
            (13, &|g| if g.r.one_in(2) { g.record(&[&|g| g.head(0, 0)]) } else { g.record(&[&|g| g.head(0, 1), &|g| g.bytes(32)]) }),
            (14, &version), (15, &|g| g.uint()), (16, &|g| g.uint()), (17, &|g| g.uint()), (18, &|g| g.costs()),
            (19, &|g| g.record(&[&|g| g.rational(), &|g| g.rational()])), (20, &units), (21, &units),
            (22, &|g| g.small(10_000)), (23, &|g| g.small(200)), (24, &|g| g.small(5)),
        ]);
    }
    fn metadata(&mut self) {
        let n = self.r.below(3);
        self.table(n, |g| g.uint(), |g| match g.r.below(3) {
            0 => g.int(),
            1 => g.text("text"),
            _ => { let n = g.r.below(3); g.head(4, n); (0..n).for_each(|_| g.int()) }
        });
    }
    fn auxiliary(&mut self) {
        let scripts: &dyn Fn(&mut Self) = &|g| { let n = g.r.below(3); g.list(4, n, |g, _| g.script(1)) };
        let plutus: &dyn Fn(&mut Self) = &|g| { let n = g.r.below(3); g.list(4, n, |g, _| g.bytes(12)) };
        match self.r.below(4) {
            0 => self.metadata(),
            1 => self.record(&[&|g| g.metadata(), scripts]),
            _ => {
                let tag = if self.bend() { 258 } else { 259 };
                self.head(6, tag);
                self.keyed(0, 2, &[(0, &|g| g.metadata()), (1, scripts), (2, plutus), (3, plutus)]);
            }
        }
    }
    fn witnesses(&mut self) {
        let many = |g: &mut Self, item: &dyn Fn(&mut Self)| { let n = g.r.below(3); g.list(4, n, |g, _| item(g)) };
        let key = |g: &mut Self| g.record(&[&|g| g.bytes(32), &|g| g.bytes(64)]);
        let bootstrap = |g: &mut Self| g.record(&[&|g| g.bytes(32), &|g| g.bytes(64), &|g| g.bytes(32), &|g| g.bytes(1)]);
        let redeemer = |g: &mut Self| g.record(&[&|g| g.small(4), &|g| g.small(9), &|g| g.data(2),
            &|g| g.record(&[&|g| g.small(1 << 40), &|g| g.small(1 << 40)])]);
        self.keyed(0, 3, &[
            (0, &|g| many(g, &key)), (1, &|g| many(g, &|g| g.script(2))), (2, &|g| many(g, &bootstrap)),
            (3, &|g| many(g, &|g| g.bytes(20))), (4, &|g| many(g, &|g| g.data(2))), (5, &|g| many(g, &redeemer)),
            (6, &|g| many(g, &|g| g.bytes(20))), (7, &|g| g.list(4, 0, |_, _| ())),
        ]);
    }
    fn body(&mut self, babbage: bool) {
        let input = |g: &mut Self| g.record(&[&|g| g.bytes(32), &|g| g.small(300)]);
        let inputs: &dyn Fn(&mut Self) = &|g| {
            if g.bend() { g.head(6, 258) }
            let n = g.r.below(3);
            g.list(4, n, |g, _| input(g));
        };
        let output = |g: &mut Self| if babbage { g.output() } else { g.legacy_output() };
        let mut fields: Vec<(u64, &dyn Fn(&mut Self))> = vec![
            (0, inputs),
            (1, &|g| { let n = g.r.below(3); g.list(4, n, |g, _| output(g)) }),
            (2, &|g| g.uint()), (3, &|g| g.uint()),
            (4, &|g| { let n = g.r.below(3); g.list(4, n, |g, _| g.certificate()) }),
            (5, &|g| { let n = g.r.below(3); g.table(n, |g| g.bytes(29), |g| g.uint()) }),
            (6, &|g| g.record(&[&|g| { let n = g.r.below(3); g.table(n, |g| g.bytes(28), |g| g.update()) }, &|g| g.small(600)])),
            (7, &|g| g.bytes(32)), (8, &|g| g.uint()), (9, &|g| g.assets(&|g| g.int())), (11, &|g| g.bytes(32)),
            (13, inputs), (14, &|g| { let n = g.r.below(3); g.list(4, n, |g, _| g.bytes(28)) }), (15, &|g| g.small(2)),
        ];
        if babbage {
            fields.extend([(16, &output as &dyn Fn(&mut Self)), (17, &|g| g.uint()), (18, inputs)]);
        }
        self.keyed(3, 4, &fields);
    }
}

fn plain<T: Decode<'static, ()> + Encode<()>>(input: &[u8]) -> String {
    whole::<T>(input, |x| short(&encoded(&x)))
}

pub fn file() -> String {
    let mut text = "# <type> <input> <fresh hash, `!` when refused>, by Rust Pallas\n".to_string();
    let mut run = |name: &str, seed: u64, count: u64, make: &dyn Fn(&mut Gen), outcome: &dyn Fn(&[u8]) -> String| {
        let mut g = Gen { r: Rng(seed), out: Vec::new(), odd: 1 };
        for i in 0..count {
            // Half are nearly straight, the rest are bent more and more.
            g.odd = [400, 400, 60, 15][i as usize % 4];
            make(&mut g);
            let input = std::mem::take(&mut g.out);
            writeln!(text, "{name} {} {}", hex::encode(&input), outcome(&input)).unwrap();
        }
    };
    run("value", 11, 500, &|g| g.value(), &plain::<alonzo::Value>);
    run("mint", 12, 300, &|g| g.assets(&|g| g.int()), &plain::<alonzo::Mint>);
    run("certificate", 13, 700, &|g| g.certificate(), &plain::<alonzo::Certificate>);
    run("alonzo_update", 14, 400, &|g| g.update(), &plain::<alonzo::ProtocolParamUpdate>);
    run("babbage_update", 15, 400, &|g| g.update(), &plain::<babbage::ProtocolParamUpdate>);
    run("alonzo_output", 16, 300, &|g| g.legacy_output(), &plain::<alonzo::TransactionOutput>);
    run("babbage_output", 17, 700, &|g| g.output(), &|x| {
        whole::<babbage::TransactionOutput>(x, |mut o| {
            fresh_output(&mut o);
            short(&encoded(&o))
        })
    });
    run("auxiliary", 18, 500, &|g| g.auxiliary(), &plain::<alonzo::AuxiliaryData>);
    run("alonzo_witnesses", 19, 300, &|g| g.witnesses(), &|x| {
        whole::<pallas_codec::utils::KeepRaw<alonzo::WitnessSet>>(x, |mut w| short(&crate::alonzo_witnesses(&mut w)))
    });
    run("babbage_witnesses", 20, 300, &|g| g.witnesses(), &|x| {
        whole::<pallas_codec::utils::KeepRaw<babbage::WitnessSet>>(x, |mut w| short(&crate::babbage_witnesses(&mut w)))
    });
    run("alonzo_body", 21, 500, &|g| g.body(false), &plain::<alonzo::TransactionBody>);
    run("babbage_body", 22, 500, &|g| g.body(true), &|x| {
        whole::<pallas_codec::utils::KeepRaw<babbage::TransactionBody>>(x, |mut b| short(&crate::babbage_body(&mut b)))
    });
    text
}
