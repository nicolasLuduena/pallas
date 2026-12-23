//! Runs Rust Pallas on the cases of `HISTORY.md` where it differs from the chain: H-11, H-33, H-49, H-60.
//!
//! Script contexts need a patched copy, since the difference is inside Pallas. From `blood/`:
//!
//! ```sh
//! mkdir -p oracle/quirks/PALLAS && cp -r ../Cargo.toml ../pallas* ../examples oracle/quirks/PALLAS/
//! patch -p1 -d oracle/quirks/PALLAS < oracle/quirks/context.patch
//! cargo run --manifest-path oracle/quirks/Cargo.toml                 # Pallas 1.5.2
//! LEDGER=1 cargo run --manifest-path oracle/quirks/Cargo.toml        # with the ledger's contexts
//! ```
//!
//! The patch reads two variables this program sets per protocol version when `LEDGER` is there.
//! Without them it changes nothing.

use pallas_addresses::{Address, ShelleyDelegationPart};
use pallas_primitives::TransactionInput;
use pallas_traverse::MultiEraTx;
use pallas_validate::phase2::{
    script_context::{DataLookupTable, ResolvedInput, SlotConfig},
    tx::eval_redeemer,
};

/// The transaction whose hash starts with `prefix`.
fn load(network: &str, prefix: &str) -> Vec<u8> {
    let rows = std::fs::read_to_string(format!("pkg/quirks/vectors/{network}.tsv")).unwrap();
    let row = rows
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c.len() == 5 && c[2].starts_with(prefix))
        .unwrap();
    hex::decode(row[4]).unwrap()
}

fn evaluate(network: &str, prefix: &str, major: u32, slots: &SlotConfig) {
    if std::env::var_os("LEDGER").is_some() {
        std::env::remove_var("WITH_DEPOSIT");
        std::env::remove_var("CLOSED");
        std::env::set_var(if major < 9 { "CLOSED" } else { "WITH_DEPOSIT" }, "1");
    }
    let raw = load(network, prefix);
    let tx = MultiEraTx::decode(&raw).unwrap();
    let mut spent = tx.inputs();
    spent.extend(tx.reference_inputs());
    let parents: Vec<_> = spent.iter().map(|i| load(network, &i.hash().to_string())).collect();
    let outputs: Vec<_> = spent
        .iter()
        .zip(&parents)
        .map(|(i, p)| {
            let parent = MultiEraTx::decode(p).unwrap();
            parent.output_at(i.index() as usize).unwrap().encode()
        })
        .collect();
    let utxos: Vec<ResolvedInput> = spent
        .iter()
        .zip(&outputs)
        .map(|(i, o)| ResolvedInput {
            input: TransactionInput { transaction_id: *i.hash(), index: i.index() },
            output: pallas_codec::minicbor::decode(o).unwrap(),
        })
        .collect();
    let table = DataLookupTable::from_transaction(&tx, &utxos);
    for r in tx.redeemers() {
        let on_chain = r.ex_units();
        print!("{prefix} {:?} {}: {} {} on chain, ", r.multi_era_tag(), r.index(), on_chain.mem, on_chain.steps);
        match eval_redeemer(&r, &tx, &utxos, &table, slots, major) {
            Ok(e) => println!("{} {} here, passes: {}", e.units.mem, e.units.steps, e.success),
            Err(e) => println!("{e:?}"),
        }
    }
}

fn main() {
    // H-11: slot 2^85 + 20095460, transaction 2, certificate 0.
    let mut address = vec![0x41u8];
    address.extend([7u8; 28]);
    address.extend(hex::decode("82808080808080808089cac3640200").unwrap());
    if let Ok(Address::Shelley(a)) = Address::from_bytes(&address) {
        if let ShelleyDelegationPart::Pointer(p) = a.delegation() {
            println!("pointer: {} {} {}", p.slot(), p.tx_idx(), p.cert_idx());
        }
    }

    // H-49
    let raw = std::fs::read_to_string("../test_data/conway7.tx").unwrap();
    let raw = hex::decode(raw.trim()).unwrap();
    let tx = MultiEraTx::decode(&raw).unwrap();
    let validate = pallas_validate::utils::get_conway_tx_size(tx.as_conway().unwrap());
    println!("conway7.tx: {} in traverse, {validate:?} in validate", tx.size());

    // H-60, preprod at version 10. Shelley began there at slot 86400.
    let preprod = SlotConfig { slot_length: 1000, zero_slot: 86400, zero_time: 1655769600000 };
    for tx in ["3c54488c", "2d29ea19", "3c5a20a7"] {
        evaluate("preprod", tx, 10, &preprod);
    }
    // H-33, mainnet at version 7.
    evaluate("mainnet", "c9628b37", 7, &SlotConfig::default());
}
