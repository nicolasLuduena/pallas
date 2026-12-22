//! One line per value: the operations given to Rust Pallas's Flat encoder, `|`, its bytes.
//! t/f bool, k<n>:<v> bits, u<v> byte, w<v> word, i<v> int, n<sign><hex> integer, y<hex> bytes.
use num_bigint::{BigInt, Sign};
use pallas_codec::flat::{en::Encoder, filler::Filler};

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
    fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| (self.next() >> 8) as u8).collect()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn integer(e: &mut Encoder, i: BigInt) -> String {
    e.big_integer(i.clone());
    format!("n{}{}", if i.sign() == Sign::Minus { '-' } else { '+' }, i.magnitude().to_str_radix(16))
}

fn op(r: &mut Rng, e: &mut Encoder) -> String {
    match r.below(8) {
        0 => { e.bool(true); "t".into() }
        1 => { e.bool(false); "f".into() }
        2 => {
            let n = 1 + r.below(8);
            let v = r.below(1 << n) as u8;
            e.bits(n as i64, v);
            format!("k{n}:{v}")
        }
        3 => { let v = r.next() as u8; e.u8(v).unwrap(); format!("u{v}") }
        4 => { let s = r.below(64); let v = r.next() >> s; e.word(v as usize); format!("w{v}") }
        5 => { let s = r.below(64); let v = (r.next() as i64) >> s; e.integer(v as isize); format!("i{v}") }
        6 => {
            let len = r.below(60);
            let sign = if r.below(2) == 0 { Sign::Plus } else { Sign::Minus };
            let i = BigInt::from_bytes_be(sign, &r.bytes(len));
            integer(e, i)
        }
        _ => { let len = r.below(40); let v = r.bytes(len); e.bytes(&v).unwrap(); format!("y{}", hex(&v)) }
    }
}

fn emit(ops: Vec<String>, mut e: Encoder) {
    e.encode(Filler::FillerEnd).unwrap();
    println!("{}|{}", ops.join(" "), hex(&e.buffer));
}

fn main() {
    let mut r = Rng(0x1234_5678);
    for power in [0u32, 5, 6, 7, 13, 31, 32, 62, 63, 64, 65, 127, 128, 1023] {
        for delta in [-1i64, 0, 1] {
            for sign in [1i64, -1] {
                let mut e = Encoder::new();
                let i = (BigInt::from(1) << power) * sign + delta;
                emit(vec![integer(&mut e, i)], e);
            }
        }
    }
    for len in [254u64, 255, 256, 510, 511] {
        let mut e = Encoder::new();
        let v = r.bytes(len);
        e.bytes(&v).unwrap();
        emit(vec![format!("y{}", hex(&v))], e);
    }
    for _ in 0..300 {
        let mut e = Encoder::new();
        let ops = (0..1 + r.below(8)).map(|_| op(&mut r, &mut e)).collect();
        emit(ops, e);
    }
}
