//! Writes `pkg/secp256k1/vectors/*.txt`: `<ecdsa|schnorr> <key> <message> <signature> <outcome>`,
//! hex fields, `-` when empty. The outcome comes from libsecp256k1 called the way
//! cardano-base does, and must agree with the verdict each source file carries. Wycheproof
//! lines end with that verdict. `bitflips.txt` has one outcome letter for each flipped bit
//! of key, message and signature instead.
//!
//! cargo run -- <plutus>/plutus-conformance/test-cases/uplc/evaluation/builtin/semantics \
//!     <bip-0340/test-vectors.csv> <wycheproof>/testvectors_v1 <out dir>

use secp256k1::{ecdsa, schnorr, All, Message, PublicKey, Secp256k1, SecretKey, XOnlyPublicKey};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const N: &str = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141";

/// cardano-base `EcdsaSecp256k1.hs` and `SchnorrSecp256k1.hs`, plutus `Crypto/Secp256k1.hs`.
fn outcome(c: &Secp256k1<All>, alg: &str, key: &[u8], msg: &[u8], sig: &[u8]) -> &'static str {
    let ok = if alg == "ecdsa" {
        // secp256k1_ec_pubkey_parse also takes 65 bytes; the Haskell type fixes 33.
        let key = match PublicKey::from_slice(key) {
            Ok(k) if key.len() == 33 => k,
            _ => return "PublicKey",
        };
        let Ok(sig) = ecdsa::Signature::from_compact(sig) else { return "Signature" };
        let Ok(msg) = Message::from_digest_slice(msg) else { return "MessageHash" };
        c.verify_ecdsa(&msg, &sig, &key).is_ok()
    } else {
        let Ok(key) = XOnlyPublicKey::from_slice(key) else { return "PublicKey" };
        let Ok(sig) = schnorr::Signature::from_slice(sig) else { return "Signature" };
        c.verify_schnorr(&sig, msg, &key).is_ok()
    };
    if ok { "true" } else { "false" }
}

/// The hash of a Wycheproof variant, cut to the 32 bytes ECDSA uses on a 256-bit curve.
fn hash(variant: &str, m: &[u8]) -> Vec<u8> {
    use sha3::digest::{ExtendableOutput, Update, XofReader};
    let mut h = match variant.split('_').next().unwrap() {
        "sha256" => Sha256::digest(m).to_vec(),
        "sha512" => sha2::Sha512::digest(m).to_vec(),
        "sha3" if variant == "sha3_256" => sha3::Sha3_256::digest(m).to_vec(),
        "sha3" if variant == "sha3_512" => sha3::Sha3_512::digest(m).to_vec(),
        "shake128" => { let mut o = vec![0; 32]; sha3::Shake128::default().chain(m).finalize_xof().read(&mut o); o }
        "shake256" => { let mut o = vec![0; 64]; sha3::Shake256::default().chain(m).finalize_xof().read(&mut o); o }
        _ => panic!("{variant}"),
    };
    h.truncate(32);
    h
}

/// r || s of a strict DER ECDSA signature whose integers fit 32 bytes each.
fn der_to_compact(d: &[u8]) -> Option<Vec<u8>> {
    fn int(d: &[u8]) -> Option<([u8; 32], &[u8])> {
        let (&[tag, len], rest) = d.split_first_chunk::<2>()?;
        if tag != 2 || len == 0 || len > 33 || rest.len() < len as usize { return None }
        let (mut b, rest) = rest.split_at(len as usize);
        if b[0] >= 0x80 || (len > 1 && b[0] == 0 && b[1] < 0x80) { return None }
        if b[0] == 0 { b = &b[1..] }
        if b.len() > 32 { return None }
        let mut o = [0; 32];
        o[32 - b.len()..].copy_from_slice(b);
        Some((o, rest))
    }
    if d.len() < 2 || d[0] != 0x30 || d[1] as usize != d.len() - 2 { return None }
    let (r, rest) = int(&d[2..])?;
    let (s, rest) = int(rest)?;
    rest.is_empty().then(|| [r, s].concat())
}

struct Out(Vec<String>);

impl Out {
    fn push(&mut self, c: &Secp256k1<All>, alg: &str, k: &[u8], m: &[u8], s: &[u8]) -> &'static str {
        let o = outcome(c, alg, k, m, s);
        let h = |b: &[u8]| if b.is_empty() { "-".into() } else { hex::encode(b) };
        self.0.push(format!("{alg} {} {} {} {o}\n", h(k), h(m), h(s)));
        o
    }
    fn save(self, dir: &str, name: &str) {
        let n = |o: &str| self.0.iter().filter(|l| l.split_whitespace().nth(4) == Some(o)).count();
        let (t, f) = (n("true"), n("false"));
        println!("{name}: {t} true, {f} false, {} errors", self.0.len() - t - f);
        fs::write(Path::new(dir).join(name), self.0.concat()).unwrap();
    }
}

fn is_error(o: &str) -> bool { o != "true" && o != "false" }

/// Deterministic bytes.
struct Rng(u64);
impl Rng {
    fn b32(&mut self) -> [u8; 32] {
        self.0 += 1;
        Sha256::digest(self.0.to_be_bytes()).into()
    }
    fn below(&mut self, n: usize) -> usize {
        u64::from_be_bytes(self.b32()[..8].try_into().unwrap()) as usize % n
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (uplc, bip, wyche, out) = (&a[1], &a[2], &a[3], &a[4]);
    let c = Secp256k1::new();

    let mut v = Out(vec![]);
    for (alg, dir) in [("ecdsa", "verifyEcdsaSecp256k1Signature"), ("schnorr", "verifySchnorrSecp256k1Signature")] {
        let mut cases: Vec<_> = fs::read_dir(Path::new(uplc).join(dir)).unwrap()
            .map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
        cases.sort();
        for p in cases {
            let name = p.file_name().unwrap().to_str().unwrap();
            let src = fs::read_to_string(p.join(format!("{name}.uplc"))).unwrap();
            let want = fs::read_to_string(p.join(format!("{name}.uplc.expected"))).unwrap();
            // Drop comments, then take the three byte strings in order.
            let src: String = src.lines().map(|l| l.split("--").next().unwrap()).collect::<Vec<_>>().join("\n");
            let mut f: Vec<Vec<u8>> = src.split('#').skip(1)
                .map(|t| hex::decode(t.chars().take_while(|c| c.is_ascii_hexdigit()).collect::<String>()).unwrap())
                .collect();
            assert_eq!(f.len(), 3, "{name}");
            if src.contains("sha2_256") { f[1] = Sha256::digest(&f[1]).to_vec() }
            if src.contains("sha3_256") { f[1] = sha3::Sha3_256::digest(&f[1]).to_vec() }
            let got = v.push(&c, alg, &f[0], &f[1], &f[2]);
            let agree = if want.contains("evaluation failure") { is_error(got) }
                else { want.contains("True") == (got == "true") && !is_error(got) };
            assert!(agree, "{dir}/{name}: {got}");
        }
    }
    v.save(out, "conformance.txt");

    let mut v = Out(vec![]);
    for line in fs::read_to_string(bip).unwrap().lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let h = |i: usize| hex::decode(f[i]).unwrap();
        let got = v.push(&c, "schnorr", &h(2), &h(4), &h(5));
        assert_eq!(got == "true", f[6] == "TRUE", "{line}");
    }
    v.save(out, "bip340.txt");

    // Every ECDSA file of the suite. A DER signature becomes r || s when it is strict DER and
    // both halves fit 32 bytes. Anything else is passed as it stands, so its length is wrong.
    let mut files: Vec<_> = fs::read_dir(wyche).unwrap().map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_str().unwrap().starts_with("ecdsa_secp256k1_")).collect();
    files.sort();
    assert_eq!(files.len(), 11);
    for path in files {
        let mut v = Out(vec![]);
        let file = path.file_name().unwrap().to_str().unwrap();
        let variant = file.strip_prefix("ecdsa_secp256k1_").unwrap().strip_suffix("_test.json").unwrap();
        let j: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for g in j["testGroups"].as_array().unwrap() {
            let full = hex::decode(g["publicKey"]["uncompressed"].as_str().unwrap()).unwrap();
            let mut key = vec![2 + (full[64] & 1)];
            key.extend(&full[1..33]);
            for t in g["tests"].as_array().unwrap() {
                let h = |k: &str| hex::decode(t[k].as_str().unwrap()).unwrap();
                let msg = hash(variant, &h("msg"));
                let mut sig = h("sig");
                if !variant.ends_with("p1363") { sig = der_to_compact(&sig).unwrap_or(sig) }
                let got = v.push(&c, "ecdsa", &key, &msg, &sig);
                let valid = t["result"] == "valid";
                if valid != (got == "true") {
                    // Only Bitcoin's file has a low-s rule: a high s alone may separate the verdicts.
                    let mut low = ecdsa::Signature::from_compact(&sig).unwrap();
                    low.normalize_s();
                    assert!(valid && variant != "sha256_bitcoin" && low.serialize_compact()[..] != sig[..], "{t}");
                }
                let line = v.0.last_mut().unwrap();
                line.pop();
                *line += if valid { " valid\n" } else { " invalid\n" };
            }
        }
        assert_eq!(v.0.len() as u64, j["numberOfTests"].as_u64().unwrap());
        v.save(out, &format!("wycheproof_{variant}.txt"));
    }

    // One good signature of each kind, the base of the systematic files.
    let sk = SecretKey::from_slice(&Sha256::digest(b"pallas")).unwrap();
    let msg: [u8; 32] = Sha256::digest(b"message").into();
    let good = [
        ("ecdsa", sk.public_key(&c).serialize().to_vec(),
            c.sign_ecdsa(&Message::from_digest(msg), &sk).serialize_compact().to_vec()),
        ("schnorr", sk.x_only_public_key(&c).0.serialize().to_vec(),
            c.sign_schnorr_no_aux_rand(&msg, &sk.keypair(&c)).as_ref().to_vec()),
    ];

    let mut flips = String::new();
    for (alg, key, sig) in &good {
        let all = [&key[..], &msg, sig].concat();
        let codes: String = (0..all.len() * 8).map(|b| {
            let mut m = all.clone();
            m[b / 8] ^= 1 << (b % 8);
            let k = key.len();
            match outcome(&c, alg, &m[..k], &m[k..k + 32], &m[k + 32..]) {
                "PublicKey" => 'K', "Signature" => 'S', "MessageHash" => 'M', "true" => 't', _ => 'f',
            }
        }).collect();
        let n = |x: char| codes.matches(x).count();
        println!("bitflips.txt {alg}: {} f, {} K, {} S, {} other", n('f'), n('K'), n('S'), n('M') + n('t'));
        flips += &format!("{alg} {} {} {} {codes}\n", hex::encode(key), hex::encode(msg), hex::encode(sig));
    }
    fs::write(Path::new(out).join("bitflips.txt"), flips).unwrap();

    // Range limits of r, s and x, each against each.
    let mut v = Out(vec![]);
    let edge = |h: &str| hex::decode(h).unwrap();
    let n = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd03641";
    let p = "fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc";
    let mut edges: Vec<Vec<u8>> = (0..=12u8).map(|b| { let mut x = vec![0; 32]; x[31] = b; x }).collect();
    for last in ["40", "41", "42"] { edges.push(edge(&format!("{n}{last}"))) }
    // p + 1 is x = 1 again, which is on the curve but not canonical.
    for last in ["2d", "2e", "2f", "30", "31"] { edges.push(edge(&format!("{p}{last}"))) }
    edges.push(vec![0xff; 32]);
    // n / 2 and the next
    edges.push(edge("7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a0"));
    edges.push(edge("7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a1"));
    for (alg, key, sig) in &good {
        for r in edges.iter().chain([&sig[..32].to_vec()]) {
            for s in edges.iter().chain([&sig[32..].to_vec()]) {
                v.push(&c, alg, key, &msg, &[&r[..], s].concat());
            }
        }
        for x in edges.iter().chain([&key[key.len() - 32..].to_vec()]) {
            if *alg == "schnorr" { v.push(&c, alg, x, &msg, sig); continue }
            for prefix in [0u8, 1, 2, 3, 4, 5, 6, 7, 0x82, 0xff] {
                v.push(&c, alg, &[&[prefix], &x[..]].concat(), &msg, sig);
            }
        }
    }
    // Signatures that sum to the point at infinity: u1 G + u2 Q with e = -r d for ECDSA, and
    // s G - e P with s = e d for Schnorr. Both must be false.
    use secp256k1::Scalar;
    let d = Scalar::from(sk);
    for (r, s) in [(1u8, 1u8), (7, 3), (0x55, 0x80)] {
        let mut rs = [0u8; 64];
        rs[31] = r;
        rs[63] = s;
        rs[0] = r;
        let e = SecretKey::from_slice(&rs[..32]).unwrap().mul_tweak(&d).unwrap().negate();
        assert_eq!(v.push(&c, "ecdsa", &good[0].1, &e.secret_bytes(), &rs), "false");
    }
    let (xonly, parity) = sk.x_only_public_key(&c);
    let d = if parity == secp256k1::Parity::Odd { sk.negate() } else { sk };
    for r in [[0u8; 32], [1; 32], good[1].2[..32].try_into().unwrap()] {
        let tag = Sha256::digest(b"BIP0340/challenge");
        let e: [u8; 32] = Sha256::new().chain_update(tag).chain_update(tag).chain_update(r)
            .chain_update(xonly.serialize()).chain_update(msg).finalize().into();
        let s = d.mul_tweak(&Scalar::from_be_bytes(e).unwrap()).unwrap();
        assert_eq!(v.push(&c, "schnorr", &xonly.serialize(), &msg, &[r, s.secret_bytes()].concat()), "false");
    }
    // The library parses 65-byte keys, plain and hybrid; the Haskell type does not.
    let full = sk.public_key(&c).serialize_uncompressed();
    for prefix in [4u8, 6 + (full[64] & 1)] {
        let mut key = full;
        key[0] = prefix;
        assert!(PublicKey::from_slice(&key).is_ok());
        assert_eq!(v.push(&c, "ecdsa", &key, &msg, &good[0].2), "PublicKey");
    }
    v.save(out, "edges.txt");

    let mut v = Out(vec![]);
    let mut rng = Rng(0);
    let n = hex::decode(N).unwrap();
    for i in 0..300usize {
        let ecdsa = i % 2 == 0;
        // Small keys too: they make the two halves of the double multiplication collide.
        let mut sk = rng.b32();
        if i % 5 == 0 { sk = [0; 32]; sk[31] = 1 + (i % 17) as u8 }
        let sk = SecretKey::from_slice(&sk).unwrap();
        let len = if ecdsa { 32 } else if i == 151 { 5000 } else { rng.below(200) };
        let mut msg: Vec<u8> = (0..160).flat_map(|_| rng.b32()).take(len).collect();
        if ecdsa && i % 14 == 0 { msg = vec![if i % 28 == 0 { 0 } else { 0xff }; 32] }
        let (mut key, mut sig) = if ecdsa {
            let m = Message::from_digest_slice(&msg).unwrap();
            (sk.public_key(&c).serialize().to_vec(), c.sign_ecdsa(&m, &sk).serialize_compact().to_vec())
        } else {
            let kp = sk.keypair(&c);
            // The crate only signs 32 bytes through its safe API in this version; the
            // verifier takes any length, so sign with the raw binding.
            let mut s = [0u8; 64];
            let aux = rng.b32();
            let r = unsafe {
                let p = secp256k1::ffi::SchnorrSigExtraParams::new(None, aux.as_ptr() as *const _);
                secp256k1::ffi::secp256k1_schnorrsig_sign_custom(
                    c.ctx().as_ptr(), s.as_mut_ptr(), msg.as_ptr(), msg.len(),
                    secp256k1::ffi::CPtr::as_c_ptr(&kp) as *const _, &p)
            };
            assert_eq!(r, 1);
            (kp.x_only_public_key().0.serialize().to_vec(), s.to_vec())
        };
        let alg = if ecdsa { "ecdsa" } else { "schnorr" };
        assert_eq!(v.push(&c, alg, &key, &msg, &sig), "true");
        match rng.below(9) {
            0 => { let b = rng.below(512); sig[b / 8] ^= 1 << (b % 8) }
            1 => { let b = rng.below(key.len() * 8); key[b / 8] ^= 1 << (b % 8) }
            2 if !msg.is_empty() => { let b = rng.below(msg.len() * 8); msg[b / 8] ^= 1 << (b % 8) }
            // n - s
            3 => {
                let s = SecretKey::from_slice(&sig[32..]).unwrap().negate();
                sig[32..].copy_from_slice(&s.secret_bytes());
            }
            4 => { let at = 32 * rng.below(2); sig[at..at + 32].copy_from_slice(&n); sig[at + 31] -= rng.below(3) as u8 }
            5 => { let at = 32 * rng.below(2); sig[at..at + 32].fill(0); sig[at + 31] = rng.below(2) as u8 }
            6 => { let l = rng.below(sig.len()); sig.truncate(l) }
            7 => { if rng.below(2) == 0 { key.pop(); } else { key.push(0) } }
            _ => { let at = 32 * rng.below(2); sig[at..at + 32].fill(0xff) }
        }
        v.push(&c, alg, &key, &msg, &sig);
    }
    v.save(out, "random.txt");
}
