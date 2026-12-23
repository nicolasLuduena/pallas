//! Differential vectors for `pallas_bls12_381`, answered by blst the way cardano-base calls it
//! (`Cardano.Crypto.EllipticCurve.BLS12_381.Internal`): length check, `uncompress`, then the
//! subgroup check; scalars reduced modulo the order; MSMs over the zipped lists.
//!
//!     cargo run -- ../../pkg/bls12_381/vectors

use blst::*;
use num_bigint::{BigInt, BigUint, RandBigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Zero};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;
use std::fmt::Write as _;

fn p() -> BigUint {
    BigUint::parse_bytes(b"1a0111ea397fe69a4b1ba7b6434bacd764774b84f38512bf6730d2a0f6b0f6241eabfffeb153ffffb9feffffffffaaab", 16).unwrap()
}
fn r() -> BigUint {
    BigUint::parse_bytes(b"73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000001", 16).unwrap()
}
/// (x - 1)^2 / 3
fn h1() -> BigUint {
    BigUint::parse_bytes(b"396c8c005555e1568c00aaab0000aaab", 16).unwrap()
}
fn h2() -> BigUint {
    BigUint::parse_bytes(b"5d543a95414e7f1091d50792876a202cd91de4547085abaa68a205b2e5a7ddfa628f1cb4d9e82ef21537e293a6691ae1616ec6e786f0c70cf1c38e31c7238e5", 16).unwrap()
}

/// One curve, with the operations the generators below share.
trait Curve {
    type P: Copy + Default;
    const LEN: usize;
    const NAME: &'static str;
    fn uncompress_unchecked(b: &[u8]) -> Result<Self::P, BLST_ERROR>;
    fn in_group(p: &Self::P) -> bool;
    fn compress(p: &Self::P) -> Vec<u8>;
    fn serialize(p: &Self::P) -> Vec<u8>;
    fn add(a: &Self::P, b: &Self::P) -> Self::P;
    fn neg(a: &Self::P) -> Self::P;
    fn mult(a: &Self::P, k: &blst_scalar) -> Self::P;
    fn is_inf(a: &Self::P) -> bool;
    fn hash(msg: &[u8], dst: &[u8]) -> Self::P;
    fn msm(ps: &[Self::P], ks: &[blst_scalar]) -> Self::P;
    fn cofactor() -> BigUint;
    /// Primes (and one square) dividing the cofactor.
    fn small_orders() -> Vec<BigUint>;
}

macro_rules! curve {
    ($name:ident, $tag:literal, $len:literal, $p:ident, $aff:ident, $unc:ident, $from:ident, $to:ident, $ing:ident,
     $comp:ident, $ser:ident, $add:ident, $cneg:ident, $mult:ident, $inf:ident, $hash:ident,
     $toaffs:ident, $scratch:ident, $pip:ident, $h:ident, [$($o:literal),*]) => {
        struct $name;
        impl Curve for $name {
            type P = $p;
            const LEN: usize = $len;
            const NAME: &'static str = $tag;
            fn uncompress_unchecked(b: &[u8]) -> Result<$p, BLST_ERROR> {
                if b.len() != $len { return Err(BLST_ERROR::BLST_BAD_ENCODING) }
                let mut a = $aff::default();
                let e = unsafe { $unc(&mut a, b.as_ptr()) };
                if e != BLST_ERROR::BLST_SUCCESS { return Err(e) }
                let mut o = $p::default();
                unsafe { $from(&mut o, &a) };
                Ok(o)
            }
            fn in_group(p: &$p) -> bool { unsafe { $ing(p) } }
            fn compress(p: &$p) -> Vec<u8> { let mut o = vec![0; $len]; unsafe { $comp(o.as_mut_ptr(), p) }; o }
            fn serialize(p: &$p) -> Vec<u8> { let mut o = vec![0; 2 * $len]; unsafe { $ser(o.as_mut_ptr(), p) }; o }
            fn add(a: &$p, b: &$p) -> $p { let mut o = $p::default(); unsafe { $add(&mut o, a, b) }; o }
            fn neg(a: &$p) -> $p { let mut o = *a; unsafe { $cneg(&mut o, true) }; o }
            fn mult(a: &$p, k: &blst_scalar) -> $p { let mut o = $p::default(); unsafe { $mult(&mut o, a, k.b.as_ptr(), 256) }; o }
            fn is_inf(a: &$p) -> bool { unsafe { $inf(a) } }
            fn hash(msg: &[u8], dst: &[u8]) -> $p {
                let mut o = $p::default();
                unsafe { $hash(&mut o, msg.as_ptr(), msg.len(), dst.as_ptr(), dst.len(), std::ptr::null(), 0) };
                o
            }
            fn msm(ps: &[$p], ks: &[blst_scalar]) -> $p {
                // cardano-base: drop infinities and zero scalars, then 0 / 1 / many.
                let kept: Vec<_> = ps.iter().zip(ks).filter(|(p, k)| !Self::is_inf(p) && k.b != [0; 32]).collect();
                match kept.len() {
                    0 => $p::default(),
                    1 => Self::mult(kept[0].0, kept[0].1),
                    n => {
                        let ptrs: Vec<*const $p> = kept.iter().map(|(p, _)| *p as *const _).collect();
                        let mut affs = vec![$aff::default(); n];
                        unsafe { $toaffs(affs.as_mut_ptr(), ptrs.as_ptr(), n) };
                        let aptr: Vec<*const $aff> = affs.iter().map(|a| a as *const _).collect();
                        let sptr: Vec<*const u8> = kept.iter().map(|(_, k)| k.b.as_ptr()).collect();
                        let mut scratch = vec![0u64; unsafe { $scratch(n) } / 8 + 1];
                        let mut o = $p::default();
                        unsafe { $pip(&mut o, aptr.as_ptr(), n, sptr.as_ptr(), 255, scratch.as_mut_ptr()) };
                        o
                    }
                }
            }
            fn cofactor() -> BigUint { $h() }
            fn small_orders() -> Vec<BigUint> { vec![$(BigUint::from($o as u64)),*] }
        }
    };
}
curve!(C1, "g1", 48, blst_p1, blst_p1_affine, blst_p1_uncompress, blst_p1_from_affine, blst_p1_to_affine, blst_p1_in_g1,
    blst_p1_compress, blst_p1_serialize, blst_p1_add_or_double, blst_p1_cneg, blst_p1_mult, blst_p1_is_inf, blst_hash_to_g1,
    blst_p1s_to_affine, blst_p1s_mult_pippenger_scratch_sizeof, blst_p1s_mult_pippenger, h1, [3, 11, 10177, 859267, 52437899]);
curve!(C2, "g2", 96, blst_p2, blst_p2_affine, blst_p2_uncompress, blst_p2_from_affine, blst_p2_to_affine, blst_p2_in_g2,
    blst_p2_compress, blst_p2_serialize, blst_p2_add_or_double, blst_p2_cneg, blst_p2_mult, blst_p2_is_inf, blst_hash_to_g2,
    blst_p2s_to_affine, blst_p2s_mult_pippenger_scratch_sizeof, blst_p2s_mult_pippenger, h2, [13, 23, 2713, 11953, 262069]);

/// Double-and-add, for points outside the subgroup, where blst's own multiplication is not valid.
fn slow_mul<C: Curve>(a: &C::P, k: &BigUint) -> C::P {
    let mut acc = C::P::default();
    for i in (0..k.bits()).rev() {
        acc = C::add(&acc, &acc);
        if k.bit(i) { acc = C::add(&acc, a) }
    }
    acc
}

fn scalar(k: &BigInt) -> blst_scalar {
    let m = k.mod_floor(&BigInt::from(r())).to_biguint().unwrap();
    let mut b = m.to_bytes_le();
    b.resize(32, 0);
    blst_scalar { b: b.try_into().unwrap() }
}

fn verdict<C: Curve>(b: &[u8]) -> String {
    match C::uncompress_unchecked(b) {
        Err(BLST_ERROR::BLST_BAD_ENCODING) => "encoding".into(),
        Err(BLST_ERROR::BLST_POINT_NOT_ON_CURVE) => "curve".into(),
        // blst answers this itself for x = 0, a point of order 3.
        Err(BLST_ERROR::BLST_POINT_NOT_IN_GROUP) => "group".into(),
        Err(e) => panic!("{e:?}"),
        Ok(p) if !C::in_group(&p) => "group".into(),
        Ok(p) if C::is_inf(&p) => "infinity".into(),
        Ok(p) => hex::encode(C::serialize(&p)),
    }
}

/// A random point of the subgroup.
fn random_point<C: Curve>(rng: &mut ChaCha20Rng) -> C::P {
    let q = slow_mul::<C>(&random_curve_point::<C>(rng), &C::cofactor());
    assert!(C::in_group(&q) && !C::is_inf(&q));
    q
}

/// A random point of the curve, in the subgroup with negligible probability.
fn random_curve_point<C: Curve>(rng: &mut ChaCha20Rng) -> C::P {
    loop {
        let mut b = vec![0u8; C::LEN];
        rng.fill(&mut b[..]);
        b[0] = b[0] & 0x3f | 0x80;
        if C::LEN == 96 { b[48] &= 0x1f }
        if let Ok(p) = C::uncompress_unchecked(&b) { return p }
    }
}

fn be48(v: &BigUint) -> Vec<u8> {
    let b = v.to_bytes_be();
    [vec![0; 48 - b.len()], b].concat()
}

fn uncompress<C: Curve>(rng: &mut ChaCha20Rng) -> String {
    let mut cases: Vec<(&str, Vec<u8>)> = vec![];
    let l = C::LEN;
    // Members, and the same x with the other y.
    for _ in 0..100 {
        let mut b = C::compress(&random_point::<C>(rng));
        cases.push(("member", b.clone()));
        b[0] ^= 0x20;
        cases.push(("member", b));
    }
    let base = C::compress(&random_point::<C>(rng));
    let zero = C::compress(&C::P::default());
    // Every flag pattern over a member, zero, and an all-ones body.
    for flags in 0..8u8 {
        for body in [&base, &zero, &vec![0xff; l]] {
            let mut b = body.clone();
            b[0] = b[0] & 0x1f | flags << 5;
            cases.push(("flags", b));
        }
    }
    // One flipped bit, everywhere, in a member and in infinity.
    for bit in 0..8 * l {
        for body in [&base, &zero] {
            let mut b = body.clone();
            b[bit / 8] ^= 0x80 >> (bit % 8);
            cases.push(("bitflip", b));
        }
    }
    // Several mutated bytes.
    for _ in 0..300 {
        let mut b = C::compress(&random_point::<C>(rng));
        for _ in 0..rng.gen_range(1..5) { let i = rng.gen_range(0..l); b[i] = rng.gen() }
        cases.push(("mutated", b));
    }
    // Every wrong length up to past the serialised size, from members, zero and nothing.
    let long = [C::serialize(&C::uncompress_unchecked(&base).unwrap()), vec![0; 8]].concat();
    for n in 0..=2 * l + 8 {
        if n != l {
            for body in [&long, &[base.clone(), vec![0; l + 8]].concat(), &[zero.clone(), vec![0; l + 8]].concat()] {
                cases.push(("length", body[..n].to_vec()));
            }
        }
    }
    // Uniform bytes, with and without sane flags.
    for i in 0..600 {
        let mut b = vec![0u8; l];
        rng.fill(&mut b[..]);
        if i % 3 != 0 { b[0] = b[0] & 0x1f | 0x80 | (rng.gen::<u8>() & 0x20) }
        if l == 96 && i % 3 == 2 { b[48] &= 0x1f }
        cases.push(("random", b));
    }
    // Coordinates around the modulus, and members made non-canonical by adding it.
    let top = BigUint::one() << 381u32;
    let mut edges: Vec<BigUint> = vec![];
    for d in 0..6u32 { edges.push(BigUint::from(d)); edges.push(p() + d); edges.push(p() - 1u32 - d); edges.push(&top - 1u32 - d) }
    for x in &edges {
        for sign in [0u8, 0x20] {
            if l == 48 {
                let mut b = be48(x); b[0] |= 0x80 | sign; cases.push(("edge", b));
            } else {
                for y in &edges {
                    let mut b = [be48(x), be48(y)].concat(); b[0] |= 0x80 | sign; cases.push(("edge", b));
                }
            }
        }
    }
    let mut found = 0;
    while found < 40 {
        let b = C::compress(&random_point::<C>(rng));
        for half in 0..l / 48 {
            let mut c = b.clone();
            let flags = if half == 0 { c[0] & 0xe0 } else { 0 };
            c[48 * half] ^= flags;
            let x = BigUint::from_bytes_be(&c[48 * half..48 * half + 48]) + p();
            // The first half has 381 bits for the number, the second all 384.
            if half == 0 && x >= top { continue }
            c[48 * half..48 * half + 48].copy_from_slice(&be48(&x));
            c[48 * half] |= flags;
            cases.push(("noncanonical", c));
            found += 1;
        }
        if l == 96 {
            for hi in 1..8u8 { let mut c = b.clone(); c[48] |= hi << 5; cases.push(("noncanonical", c)) }
        }
    }
    // On the curve, off the subgroup: random points, pure cofactor torsion, small orders, and
    // members shifted by a small torsion point.
    let n = C::cofactor() * r();
    for _ in 0..60 {
        let q = random_curve_point::<C>(rng);
        cases.push(("off_group", C::compress(&q)));
        cases.push(("off_group", C::compress(&slow_mul::<C>(&q, &r()))));
    }
    for o in C::small_orders() {
        assert!((&n % &o).is_zero(), "{} {o}", C::NAME);
        for _ in 0..4 {
            // The whole o-part, brought down to order exactly o.
            let mut m = n.clone();
            while (&m % &o).is_zero() { m /= &o }
            let mut t = slow_mul::<C>(&random_curve_point::<C>(rng), &m);
            if C::is_inf(&t) { continue }
            loop { let u = slow_mul::<C>(&t, &o); if C::is_inf(&u) { break } t = u }
            cases.push(("off_group", C::compress(&t)));
            cases.push(("off_group", C::compress(&C::add(&t, &random_point::<C>(rng)))));
        }
    }
    let mut out = String::new();
    for (class, b) in cases { writeln!(out, "{class} {} {}", or_dash(&b), verdict::<C>(&b)).unwrap() }
    out
}

fn or_dash(b: &[u8]) -> String { if b.is_empty() { "-".into() } else { hex::encode(b) } }

fn scalars(rng: &mut ChaCha20Rng) -> Vec<BigInt> {
    let r = BigInt::from(r());
    let edge = BigInt::one() << 4095u32;
    let mut v: Vec<BigInt> = (-20..=20).map(BigInt::from).collect();
    for d in -2..=2 {
        for m in [&r, &(&r * 2), &-&r, &(BigInt::one() << 64u32), &(BigInt::one() << 128u32), &(BigInt::one() << 255u32), &(BigInt::one() << 256u32)] { v.push(m + d) }
    }
    v.push(&edge - 1);
    v.push(-&edge);
    v.push(-&edge + 1);
    v.push(&r / 2);
    for bits in [1u64, 8, 63, 64, 65, 128, 200, 254, 255, 256, 257, 300, 512, 1000, 4094] {
        for _ in 0..4 { v.push(rng.gen_bigint(bits)) }
    }
    v
}

fn ops<C: Curve>(rng: &mut ChaCha20Rng) -> String {
    let mut out = String::new();
    let h = |p: &C::P| hex::encode(C::compress(p));
    for i in 0..60 {
        let a = if i % 10 == 9 { C::P::default() } else { random_point::<C>(rng) };
        let b = match i % 6 { 0 => a, 1 => C::neg(&a), 2 if i % 4 == 0 => C::P::default(), _ => random_point::<C>(rng) };
        writeln!(out, "add {} {} {}", h(&a), h(&b), h(&C::add(&a, &b))).unwrap();
        writeln!(out, "neg {} {}", h(&a), h(&C::neg(&a))).unwrap();
    }
    for k in scalars(rng) {
        let a = random_point::<C>(rng);
        writeln!(out, "mul {k} {} {}", h(&a), h(&C::mult(&a, &scalar(&k)))).unwrap();
    }
    for k in [0, 1, -5, 77] {
        writeln!(out, "mul {k} {0} {0}", h(&C::P::default())).unwrap();
    }
    let pool = scalars(rng);
    for i in 0..45usize {
        let n = if i < 40 { i } else { rng.gen_range(41..130) };
        let mut ks: Vec<BigInt> = (0..n).map(|_| if rng.gen_ratio(1, 3) { pool[rng.gen_range(0..pool.len())].clone() } else { rng.gen_bigint(256) }).collect();
        let mut ps: Vec<C::P> = (0..n).map(|_| random_point::<C>(rng)).collect();
        if n > 3 {
            // Repeats, opposites and infinity inside one sum.
            ps[1] = ps[0]; ks[1] = ks[0].clone(); ps[2] = C::neg(&ps[0]); ps[3] = C::P::default();
        }
        if i % 5 == 3 { ks.truncate(n / 2) }
        if i % 5 == 4 { ps.truncate(n / 2) }
        let ss: Vec<_> = ks.iter().map(scalar).collect();
        let sum = C::msm(&ps, &ss);
        let list = |v: Vec<String>| if v.is_empty() { "-".into() } else { v.join(",") };
        writeln!(out, "msm {} {} {}", list(ks.iter().map(|k| k.to_string()).collect()), list(ps.iter().map(|p| h(p)).collect()), h(&sum)).unwrap();
    }
    for i in 0..150usize {
        let mut msg = vec![0u8; if i < 70 { i } else { rng.gen_range(70..700) }];
        let mut dst = vec![0u8; match i { 0..=9 => i, 10..=14 => 255, 15..=19 => 254, _ => rng.gen_range(0..256) }];
        rng.fill(&mut msg[..]);
        rng.fill(&mut dst[..]);
        writeln!(out, "hash {} {} {}", or_dash(&msg), or_dash(&dst), h(&C::hash(&msg, &dst))).unwrap();
    }
    out
}

fn fp12(f: &blst_fp12) -> String {
    let mut b = [0u8; 576];
    unsafe { blst_bendian_from_fp12(b.as_mut_ptr(), f) };
    hex::encode(b)
}

fn pairing(rng: &mut ChaCha20Rng) -> String {
    let mut out = String::new();
    let ml = |p: &blst_p1, q: &blst_p2| unsafe {
        let (mut pa, mut qa, mut f) = (blst_p1_affine::default(), blst_p2_affine::default(), blst_fp12::default());
        blst_p1_to_affine(&mut pa, p);
        blst_p2_to_affine(&mut qa, q);
        blst_miller_loop(&mut f, &qa, &pa);
        f
    };
    for i in 0..40 {
        let p = if i % 8 == 6 { blst_p1::default() } else { random_point::<C1>(rng) };
        let q = if i % 8 >= 6 && i % 16 != 6 { blst_p2::default() } else { random_point::<C2>(rng) };
        let f = ml(&p, &q);
        let mut e = blst_fp12::default();
        unsafe { blst_final_exp(&mut e, &f) };
        writeln!(out, "miller {} {} {} {}", hex::encode(C1::compress(&p)), hex::encode(C2::compress(&q)), fp12(&f), fp12(&e)).unwrap();
    }
    // e(aP, Q) e(R, S) against e(P, aQ) e(R, S), and the same with a wrong scalar on one side.
    for i in 0..40 {
        let (p, q) = (random_point::<C1>(rng), random_point::<C2>(rng));
        let (r1, s) = (random_point::<C1>(rng), random_point::<C2>(rng));
        let a = rng.gen_biguint(255);
        let b = if i % 2 == 0 { a.clone() } else { &a + 1u32 };
        let ap = C1::mult(&p, &scalar(&BigInt::from_biguint(Sign::Plus, a)));
        let bq = C2::mult(&q, &scalar(&BigInt::from_biguint(Sign::Plus, b)));
        let mul = |x: &blst_fp12, y: &blst_fp12| { let mut o = blst_fp12::default(); unsafe { blst_fp12_mul(&mut o, x, y) }; o };
        let rs = ml(&r1, &s);
        let (left, right) = (mul(&ml(&ap, &q), &rs), mul(&ml(&p, &bq), &rs));
        let ok = unsafe { blst_fp12_finalverify(&left, &right) };
        writeln!(out, "verify {} {} {} {} {} {} {} {ok}", hex::encode(C1::compress(&ap)), hex::encode(C2::compress(&q)),
            hex::encode(C1::compress(&p)), hex::encode(C2::compress(&bq)), hex::encode(C1::compress(&r1)), hex::encode(C2::compress(&s)), fp12(&left)).unwrap();
    }
    out
}

/// The map to the curve alone, with its cofactor cleared, at inputs no message is known to hash to:
/// zero and, on G1, the roots of `11 u^2 = -1`, where a denominator of the SSWU map vanishes.
fn map() -> String {
    let mut out = String::new();
    let fp = |v: &BigUint| { let mut o = blst_fp::default(); unsafe { blst_fp_from_bendian(&mut o, be48(v).as_ptr()) }; o };
    let minus_inverse = p() - BigUint::from(11u32).modpow(&(p() - 2u32), &p());
    let root = minus_inverse.modpow(&((p() + 1u32) / 4u32), &p());
    assert_eq!(&root * &root % p(), minus_inverse);
    let zero = BigUint::zero();
    let one = BigUint::one();
    for u in [&zero, &one, &(p() - 1u32), &root, &(p() - &root)] {
        let mut o = blst_p1::default();
        unsafe { blst_map_to_g1(&mut o, &fp(u), std::ptr::null()) };
        writeln!(out, "g1 {} {}", hex::encode(be48(u)), hex::encode(C1::compress(&o))).unwrap();
    }
    for (c0, c1) in [(&zero, &zero), (&one, &zero), (&zero, &one), (&(p() - 1u32), &zero), (&zero, &(p() - 1u32))] {
        let u = blst_fp2 { fp: [fp(c0), fp(c1)] };
        let mut o = blst_p2::default();
        unsafe { blst_map_to_g2(&mut o, &u, std::ptr::null()) };
        writeln!(out, "g2 {}{} {}", hex::encode(be48(c1)), hex::encode(be48(c0)), hex::encode(C2::compress(&o))).unwrap();
    }
    out
}

fn main() {
    let dir = std::env::args().nth(1).expect("output folder");
    let head = "# Written by blood/oracle/bls12_381 from blst 0.3.14. Do not edit.\n";
    let mut rng = ChaCha20Rng::from_seed(*b"pallas bls12-381 blood vectors 1");
    for (name, body) in [
        ("uncompress_g1", uncompress::<C1>(&mut rng)),
        ("uncompress_g2", uncompress::<C2>(&mut rng)),
        ("ops_g1", ops::<C1>(&mut rng)),
        ("ops_g2", ops::<C2>(&mut rng)),
        ("pairing", pairing(&mut rng)),
        ("map", map()),
    ] {
        std::fs::write(format!("{dir}/{name}.txt"), format!("{head}{body}")).unwrap();
    }
}
