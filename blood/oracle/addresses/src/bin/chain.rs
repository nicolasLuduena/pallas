//! Addresses found in the real blocks of `test_data`, as the bytes stand in the block.
//!
//! `cargo run --bin chain -- <test_data> <out-file>`: decoder version, `out` or `account`, hex of
//! the address, Pallas's reading of it (`Address::from_bytes` as text, or `err`) and the files.

use pallas_addresses::Address;
use pallas_codec::minicbor;
use pallas_primitives::{babbage, conway};
use pallas_traverse::{Era, MultiEraBlock, MultiEraOutput};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;

fn raw_address(o: &MultiEraOutput) -> Vec<u8> {
    match o {
        MultiEraOutput::Byron(x) => minicbor::to_vec(&x.address).unwrap(),
        MultiEraOutput::AlonzoCompatible(x, _) => x.address.to_vec(),
        MultiEraOutput::Babbage(x) => match x.deref().deref() {
            babbage::TransactionOutput::Legacy(x) => x.address.to_vec(),
            babbage::TransactionOutput::PostAlonzo(x) => x.address.to_vec(),
        },
        MultiEraOutput::Conway(x) => match x.deref().deref() {
            conway::TransactionOutput::Legacy(x) => x.address.to_vec(),
            conway::TransactionOutput::PostAlonzo(x) => x.address.to_vec(),
        },
        _ => panic!("new era"),
    }
}

/// `eraProtVerLow`, the version the node decodes the blocks of an era with; 1 for Byron.
fn version(b: &MultiEraBlock) -> u64 {
    match b.era() {
        Era::Byron => 1,
        Era::Shelley => 2,
        Era::Allegra => 3,
        Era::Mary => 4,
        Era::Alonzo => 5,
        Era::Babbage => 7,
        Era::Conway => 9,
        _ => panic!("new era"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut blocks: Vec<(String, Vec<u8>)> = vec![];
    let mut files: Vec<_> = std::fs::read_dir(&args[1]).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_file()).collect();
    files.sort();
    for path in files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let data = std::fs::read(&path).unwrap();
        if name.ends_with(".block") {
            blocks.push((name, hex::decode(String::from_utf8(data).unwrap().trim()).unwrap()));
        } else if name.ends_with(".chunk") {
            let mut at = 0;
            while at < data.len() {
                let mut d = minicbor::Decoder::new(&data[at..]);
                d.skip().unwrap();
                let end = at + d.position();
                blocks.push((name.clone(), data[at..end].to_vec()));
                at = end;
            }
        }
    }
    let mut rows = BTreeMap::<(u64, &str, Vec<u8>), BTreeSet<String>>::new();
    let mut undecoded = vec![];
    for (name, data) in &blocks {
        let block = match MultiEraBlock::decode(data) {
            Ok(b) => b,
            Err(e) => {
                undecoded.push(format!("{name}: {e}"));
                continue;
            }
        };
        let v = version(&block);
        for tx in block.txs() {
            for o in tx.outputs().iter().chain(tx.collateral_return().iter()) {
                rows.entry((v, "out", raw_address(o))).or_default().insert(name.clone());
            }
            for (account, _) in tx.withdrawals_sorted_set() {
                rows.entry((v, "account", account.to_vec())).or_default().insert(name.clone());
            }
        }
    }
    let mut out = String::new();
    for ((v, kind, raw), names) in &rows {
        let text = Address::from_bytes(raw).map_or("err".into(), |a| a.to_string());
        let names: Vec<String> = names.iter().cloned().collect();
        out += &format!("{v}\t{kind}\t{}\t{text}\t{}\n", hex::encode(raw), names.join(","));
    }
    std::fs::write(&args[2], out).unwrap();
    let mut per = BTreeMap::<(u64, &str), usize>::new();
    for (v, kind, _) in rows.keys() {
        *per.entry((*v, kind)).or_default() += 1;
    }
    eprintln!("{} blocks, addresses {per:?}, undecoded {undecoded:?}", blocks.len());
}
