//! What Rust Pallas makes of Shelley to Babbage data, for the tests of `blood/pkg/primitives`.
//! Run from this folder, after `collect.py`: `cargo run --release -- ../../pkg/primitives/vectors`
//!
//! Pallas writes back the bytes a value came from, which hides how it was read. So each value is also
//! encoded afresh, with every kept byte dropped: that is what is compared.
mod random;

use pallas_codec::minicbor::{self, Decode, Decoder, Encode};
use pallas_codec::utils::{KeepRaw, Nullable};
use pallas_crypto::hash::Hasher;
use pallas_primitives::{alonzo, babbage};
use random::Rng;
use std::{fmt::Write as _, fs, path::Path};

/// The first eight bytes of a hash: enough to tell encodings apart.
fn short(bytes: &[u8]) -> String {
    hex::encode(&Hasher::<256>::hash(bytes)[..8])
}

/// Reads all of `input` as one `T`, or gives `!`. The input is leaked: a few megabytes, and no lifetimes.
fn whole<T: Decode<'static, ()>>(input: &[u8], then: impl FnOnce(T) -> String) -> String {
    let input: &'static [u8] = Box::leak(input.to_vec().into_boxed_slice());
    let mut d = Decoder::new(input);
    match d.decode::<T>() {
        Ok(x) if d.position() == input.len() => then(x),
        _ => "!".into(),
    }
}

fn fresh_output(x: &mut babbage::TransactionOutput) {
    match x {
        babbage::TransactionOutput::Legacy(o) => o.clear_raw(),
        babbage::TransactionOutput::PostAlonzo(o) => {
            if let Some(datum) = &mut o.datum_option {
                if let babbage::DatumOption::Data(data) = &mut **datum {
                    data.0.clear_raw();
                }
            }
            if let Some(script) = &mut o.script_ref {
                if let babbage::ScriptRef::NativeScript(native) = &mut script.0 {
                    native.clear_raw();
                }
            }
            o.clear_raw();
        }
    }
}

fn encoded<T: Encode<()>>(x: &T) -> Vec<u8> {
    minicbor::to_vec(x).unwrap()
}

fn alonzo_body(x: &KeepRaw<alonzo::TransactionBody>) -> Vec<u8> {
    encoded::<alonzo::TransactionBody>(x)
}

fn babbage_body(x: &mut KeepRaw<babbage::TransactionBody>) -> Vec<u8> {
    x.outputs.iter_mut().for_each(fresh_output);
    x.collateral_return.iter_mut().for_each(|o| {
        fresh_output(o);
        o.clear_raw();
    });
    encoded::<babbage::TransactionBody>(x)
}

macro_rules! witnesses {
    ($name:ident, $t:ty) => {
        fn $name(x: &mut KeepRaw<$t>) -> Vec<u8> {
            x.native_script.iter_mut().flatten().for_each(|s| s.clear_raw());
            x.plutus_data.iter_mut().flatten().for_each(|s| s.clear_raw());
            encoded::<$t>(x)
        }
    };
}
witnesses!(alonzo_witnesses, alonzo::WitnessSet);
witnesses!(babbage_witnesses, babbage::WitnessSet);

fn parts(body: Vec<u8>, witnesses: Vec<u8>, aux: Option<&KeepRaw<alonzo::AuxiliaryData>>) -> String {
    let aux = aux.map_or("-".into(), |x| short(&encoded::<alonzo::AuxiliaryData>(x)));
    format!("{} {} {aux}", short(&body), short(&witnesses))
}

fn not_null<T: Clone>(x: &Nullable<T>) -> Option<&T> {
    match x {
        Nullable::Some(x) => Some(x),
        _ => None,
    }
}

/// `<transaction id> <body> <witnesses> <auxiliary data>`, the last three encoded afresh.
fn alonzo_tx(input: &[u8]) -> String {
    whole::<alonzo::Tx>(input, |mut tx| {
        let id = Hasher::<256>::hash(tx.transaction_body.raw_cbor());
        let rest = parts(
            alonzo_body(&tx.transaction_body),
            alonzo_witnesses(&mut tx.transaction_witness_set),
            not_null(&tx.auxiliary_data),
        );
        format!("{id} {rest}")
    })
}

fn babbage_tx(input: &[u8]) -> String {
    whole::<babbage::Tx>(input, |mut tx| {
        let id = Hasher::<256>::hash(tx.transaction_body.raw_cbor());
        let body = babbage_body(&mut tx.transaction_body);
        let witnesses = babbage_witnesses(&mut tx.transaction_witness_set);
        format!("{id} {}", parts(body, witnesses, not_null(&tx.auxiliary_data)))
    })
}

/// `<name> <hash of the block> <header afresh>`, then a line for each transaction.
macro_rules! block {
    ($name:ident, $era:ident, $body:expr, $witnesses:expr) => {
        fn $name(name: &str, input: &[u8]) -> String {
            let whole = whole::<(u16, $era::Block)>(input, |(_, mut block)| {
                let hash = Hasher::<256>::hash(block.header.raw_cbor());
                let mut text = format!("{name} {hash} {}\n", short(&encoded::<$era::Header>(&block.header)));
                for i in 0..block.transaction_bodies.len() {
                    let id = Hasher::<256>::hash(block.transaction_bodies[i].raw_cbor());
                    let body = $body(&mut block.transaction_bodies[i]);
                    let witnesses = $witnesses(&mut block.transaction_witness_sets[i]);
                    let aux = block.auxiliary_data_set.get(&(i as u32));
                    writeln!(text, "{name}/{i} {id} {}", parts(body, witnesses, aux)).unwrap();
                }
                text
            });
            if whole == "!" { format!("{name} !\n") } else { whole }
        }
    };
}
block!(alonzo_block, alonzo, |x| alonzo_body(x), alonzo_witnesses);
block!(babbage_block, babbage, babbage_body, babbage_witnesses);

const HEADER: &str = "# <source> <hash> <fresh hash of each part>, `!` where Pallas refuses it, by Rust Pallas\n";

fn values(vectors: &Path, test_data: &Path) -> String {
    let mut text = HEADER.to_string();
    let hex_file = |name: &str| hex::decode(fs::read_to_string(test_data.join(name)).unwrap().trim()).unwrap();
    let mut names: Vec<_> = fs::read_dir(test_data)
        .unwrap()
        .map(|x| x.unwrap().file_name().into_string().unwrap())
        .filter(|x| x.ends_with(".block") || x.ends_with(".tx"))
        .filter(|x| ["shelley", "allegra", "mary", "alonzo", "babbage", "u5c"].iter().any(|era| x.starts_with(era)))
        .collect();
    names.sort();
    for name in names {
        let input = hex_file(&name);
        text += &match (name.ends_with(".tx"), name.starts_with("babbage") || name.starts_with("u5c")) {
            (true, true) => format!("{name} {}\n", babbage_tx(&input)),
            (true, false) => format!("{name} {}\n", alonzo_tx(&input)),
            (false, true) => babbage_block(&name, &input),
            (false, false) => alonzo_block(&name, &input),
        };
    }
    let rows = |file: &str| {
        let text = fs::read_to_string(vectors.join(file)).unwrap();
        let rows = text.lines().filter(|x| !x.starts_with('#'));
        rows.map(|x| x.split(' ').map(String::from).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    for row in rows("mainnet_txs.txt") {
        let input = hex::decode(&row[4]).unwrap();
        let line = if row[0] == "babbage" { babbage_tx(&input) } else { alonzo_tx(&input) };
        writeln!(text, "{} {line}", row[3]).unwrap();
    }
    for row in rows("mainnet_updates.txt") {
        let input = hex::decode(&row[2]).unwrap();
        text += &if input[1] == 6 { babbage_block(&row[0], &input) } else { alonzo_block(&row[0], &input) };
    }
    for row in rows("ledger_txs.txt") {
        if row[1].starts_with("tx") || row[1].starts_with("translations") {
            let input = hex::decode(&row[2]).unwrap();
            let line = if row[0] == "babbage" { babbage_tx(&input) } else { alonzo_tx(&input) };
            writeln!(text, "{}/{} {line}", row[0], row[1]).unwrap();
        }
    }
    text
}

/// One hash for the whole of a transaction.
fn joined(line: String) -> String {
    match line.split_once(' ') {
        Some((_, rest)) => short(rest.as_bytes()),
        None => line,
    }
}

fn header<T: Decode<'static, ()> + Encode<()>>(input: &[u8]) -> String {
    whole::<T>(input, |x| short(&encoded(&x)))
}

/// `<sample> <offset> <new byte> <outcome>` for damage to single bytes of a real value, aimed at
/// item headers: the next types, lengths and length forms. `=` is the outcome of the sample itself.
fn damage(r: &mut Rng, outcome: impl Fn(&[u8]) -> String, name: &str, sample: &[u8], cap: u64) -> String {
    let same = outcome(sample);
    assert_ne!(same, "!", "{name}");
    let total = sample.len() as u64 * 6;
    let mut text = String::new();
    for (at, &old) in sample.iter().enumerate() {
        for new in [old ^ 0x20, old ^ 0x80, old | 0x1f, old.wrapping_add(1), old.wrapping_sub(1), r.next() as u8] {
            if new == old || (total > cap && r.below(total) >= cap) {
                continue;
            }
            let mut bytes = sample.to_vec();
            bytes[at] = new;
            let result = outcome(&bytes);
            writeln!(text, "{name} {at} {new} {}", if result == same { "=" } else { &result }).unwrap();
        }
    }
    text
}

fn damages(test_data: &Path) -> String {
    let mut r = Rng(0xA10);
    let read = |name: &str| hex::decode(fs::read_to_string(test_data.join(name)).unwrap().trim()).unwrap();
    let mut text = "# <sample> <offset> <new byte> <outcome>: `!`, `=` or the fresh hash, by Rust Pallas\n".to_string();
    text += &damage(&mut r, header::<alonzo::Header>, "alonzo26.header", &read("alonzo26.header"), 3000);
    // The header alone: the block starts `82 06 85`, and the header is its first element.
    let block = read("babbage1.block");
    let mut d = Decoder::new(&block[3..]);
    d.skip().unwrap();
    text += &damage(&mut r, header::<babbage::Header>, "babbage1.header", &block[3..3 + d.position()], 3000);
    for name in ["shelley3.tx", "mary1.tx", "mary2.tx", "alonzo1.tx", "alonzo3.tx", "alonzo4.tx", "allegra1.tx"] {
        text += &damage(&mut r, |x| joined(alonzo_tx(x)), name, &read(name), 2500);
    }
    for name in ["babbage1.tx", "babbage2.tx", "babbage4.tx", "babbage5.tx", "babbage7.tx", "babbage11.tx"] {
        text += &damage(&mut r, |x| joined(babbage_tx(x)), name, &read(name), 2500);
    }
    text
}

fn main() {
    let out = std::env::args().nth(1).expect("vectors folder");
    let (out, test_data) = (Path::new(&out), Path::new("../../../test_data"));
    fs::write(out.join("eras_values.txt"), values(out, test_data)).unwrap();
    fs::write(out.join("eras_damage.txt"), damages(test_data)).unwrap();
    fs::write(out.join("eras_random.txt"), random::file()).unwrap();
}
