//! `parsed.tsv`: every field Rust Pallas reads from each genesis in `test_data`.
//! `verdicts.tsv`: whether it still accepts each file after one edit at one place.
//! `utxos.tsv`: the genesis UTxOs, or for mainnet the Blake2b-256 of all their rows.
use pallas_configs::{alonzo, byron, conway, shelley};
use pallas_crypto::hash::Hasher;
use pallas_primitives::conway::RationalNumber;
use serde_json::Value;
use std::{collections::HashMap, fmt::Display, fs, panic, path::Path};

struct Out(Vec<String>);

impl Out {
    fn row(&mut self, key: impl Display, value: impl Display) {
        self.0.push(format!("{key}\t{value}"));
    }
    fn opt<T: Display>(&mut self, key: impl Display, value: &Option<T>) {
        match value {
            Some(v) => self.row(key, v),
            None => self.row(key, "-"),
        }
    }
}

fn ratio(r: &RationalNumber) -> String {
    format!("{}/{}", r.numerator, r.denominator)
}

fn sorted<V>(map: &HashMap<String, V>) -> Vec<(&String, &V)> {
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort_by_key(|(k, _)| *k);
    rows
}

fn byron_rows(g: &byron::GenesisFile, o: &mut Out) {
    let digest = |map: &HashMap<String, String>| {
        let rows: String = sorted(map).iter().map(|(k, v)| format!("{k} {v}\n")).collect();
        format!("{} {}", map.len(), Hasher::<256>::hash(rows.as_bytes()))
    };
    o.row("avvmDistr", digest(&g.avvm_distr));
    o.row("nonAvvmBalances", digest(&g.non_avvm_balances));
    let b = &g.block_version_data;
    o.row("scriptVersion", b.script_version);
    for (k, v) in [
        ("heavyDelThd", b.heavy_del_thd),
        ("maxBlockSize", b.max_block_size),
        ("maxHeaderSize", b.max_header_size),
        ("maxProposalSize", b.max_proposal_size),
        ("maxTxSize", b.max_tx_size),
        ("mpcThd", b.mpc_thd),
        ("slotDuration", b.slot_duration),
        ("initThd", b.softfork_rule.init_thd),
        ("minThd", b.softfork_rule.min_thd),
        ("thdDecrement", b.softfork_rule.thd_decrement),
        ("multiplier", b.tx_fee_policy.multiplier),
        ("summand", b.tx_fee_policy.summand),
        ("unlockStakeEpoch", b.unlock_stake_epoch),
        ("updateImplicit", b.update_implicit),
        ("updateProposalThd", b.update_proposal_thd),
        ("updateVoteThd", b.update_vote_thd),
        ("startTime", g.start_time),
        ("k", g.protocol_consts.k as u64),
        ("protocolMagic", g.protocol_consts.protocol_magic as u64),
    ] {
        o.row(k, v);
    }
    o.opt("vssMaxTTL", &g.protocol_consts.vss_max_ttl);
    o.opt("vssMinTTL", &g.protocol_consts.vss_min_ttl);
    o.opt("ftsSeed", &g.fts_seed);
    for (k, v) in sorted(&g.boot_stakeholders) {
        o.row(format!("bootStakeholders.{k}"), v);
    }
    for (k, v) in sorted(&g.heavy_delegation) {
        o.row(format!("heavyDelegation.{k}"), format!("{} {} {}", v.issuer_pk, v.delegate_pk, v.cert));
    }
    if let Some(certs) = &g.vss_certs {
        for (k, v) in sorted(certs) {
            let text = format!("{} {} {} {}", v.vss_key, v.expiry_epoch, v.signature, v.signing_key);
            o.row(format!("vssCerts.{k}"), text);
        }
    }
}

fn shelley_rows(g: &shelley::GenesisFile, o: &mut Out) {
    match g.active_slots_coeff {
        Some(x) => o.row("activeSlotsCoeff", x),
        None => o.row("activeSlotsCoeff", "-"),
    }
    o.opt("epochLength", &g.epoch_length);
    o.opt("maxLovelaceSupply", &g.max_lovelace_supply);
    o.opt("networkId", &g.network_id);
    o.opt("networkMagic", &g.network_magic);
    o.opt("securityParam", &g.security_param);
    o.opt("slotLength", &g.slot_length);
    o.opt("systemStart", &g.system_start);
    o.opt("updateQuorum", &g.update_quorum);
    o.opt("maxKESEvolutions", &g.max_kes_evolutions);
    o.opt("slotsPerKESPeriod", &g.slots_per_kes_period);
    let p = &g.protocol_params;
    o.row("protocolVersion", format!("{}.{}", p.protocol_version.major, p.protocol_version.minor));
    for (k, v) in [
        ("maxTxSize", p.max_tx_size as u64),
        ("maxBlockBodySize", p.max_block_body_size as u64),
        ("maxBlockHeaderSize", p.max_block_header_size as u64),
        ("keyDeposit", p.key_deposit),
        ("minUTxOValue", p.min_utxo_value),
        ("minFeeA", p.min_fee_a as u64),
        ("minFeeB", p.min_fee_b as u64),
        ("poolDeposit", p.pool_deposit),
        ("nOpt", p.n_opt as u64),
        ("minPoolCost", p.min_pool_cost),
        ("eMax", p.e_max),
    ] {
        o.row(k, v);
    }
    let entropy = match (&p.extra_entropy.tag, &p.extra_entropy.hash) {
        (shelley::NonceVariant::NeutralNonce, _) => "neutral".to_string(),
        (_, hash) => format!("nonce {}", hash.as_deref().unwrap_or("-")),
    };
    o.row("extraEntropy", entropy);
    o.row("decentralisationParam", ratio(&p.decentralisation_param));
    o.row("rho", ratio(&p.rho));
    o.row("tau", ratio(&p.tau));
    o.row("a0", ratio(&p.a0));
    let dash = "-".to_string();
    if let Some(delegs) = &g.gen_delegs {
        for (k, v) in sorted(delegs) {
            let text = format!("{} {}", v.delegate.as_ref().unwrap_or(&dash), v.vrf.as_ref().unwrap_or(&dash));
            o.row(format!("genDelegs.{k}"), text);
        }
    }
    if let Some(funds) = &g.initial_funds {
        for (k, v) in sorted(funds) {
            o.row(format!("initialFunds.{k}"), v);
        }
    }
    let Some(staking) = &g.staking else {
        return o.row("staking", "-");
    };
    if let Some(stake) = &staking.stake {
        for (k, v) in sorted(stake) {
            o.row(format!("stake.{k}"), v);
        }
    }
    if let Some(pools) = &staking.pools {
        for (k, v) in sorted(pools) {
            let (kind, hash) = match &v.reward_account.credential {
                shelley::Credential::KeyHash(h) => ("key", h),
                shelley::Credential::ScriptHash(h) => ("script", h),
            };
            let metadata = v.metadata.as_ref().map_or(dash.clone(), |m| format!("{} {}", m.url, m.hash));
            let text = format!(
                "{} {} {} {} {} {} {kind} {hash} {} [{}] {metadata}",
                v.public_key, v.vrf, v.cost, v.pledge, ratio(&v.margin), v.relays.len(),
                v.reward_account.network, v.owners.join(" "),
            );
            o.row(format!("pools.{k}"), text);
            for (i, relay) in v.relays.iter().enumerate() {
                o.row(format!("relays.{k}.{i}"), format!("{relay:?}"));
            }
        }
    }
}

fn alonzo_rows(g: &alonzo::GenesisFile, o: &mut Out) {
    let of = |f: &alonzo::Fraction| format!("{}/{}", f.numerator, f.denominator);
    o.row("lovelacePerUTxOWord", g.lovelace_per_utxo_word);
    o.row("memPrice", of(&g.execution_prices.pr_mem));
    o.row("stepPrice", of(&g.execution_prices.pr_steps));
    let units = |u: &alonzo::ExUnits| format!("{} {}", u.ex_units_mem, u.ex_units_steps);
    o.row("maxTxExUnits", units(&g.max_tx_ex_units));
    o.row("maxBlockExUnits", units(&g.max_block_ex_units));
    o.row("maxValueSize", g.max_value_size);
    o.row("collateralPercentage", g.collateral_percentage);
    o.row("maxCollateralInputs", g.max_collateral_inputs);
    for (name, language) in [("PlutusV1", alonzo::Language::PlutusV1), ("PlutusV2", alonzo::Language::PlutusV2)] {
        let values = g.cost_models.get(&language).map(|m| {
            let named: HashMap<String, i64> = m.clone().into();
            let by_name: String = sorted(&named).iter().map(|(k, v)| format!("{k} {v}\n")).collect();
            let values: Vec<String> = Vec::<i64>::from(m.clone()).iter().map(i64::to_string).collect();
            format!("{} {}", values.join(" "), Hasher::<256>::hash(by_name.as_bytes()))
        });
        o.opt(name, &values);
    }
}

fn conway_rows(g: &conway::GenesisFile, o: &mut Out) {
    let p = &g.pool_voting_thresholds;
    let d = &g.d_rep_voting_thresholds;
    for (k, v) in [
        ("pool.committeeNormal", p.committee_normal),
        ("pool.committeeNoConfidence", p.committee_no_confidence),
        ("pool.hardForkInitiation", p.hard_fork_initiation),
        ("pool.motionNoConfidence", p.motion_no_confidence),
        ("pool.ppSecurityGroup", p.pp_security_group),
        ("drep.motionNoConfidence", d.motion_no_confidence),
        ("drep.committeeNormal", d.committee_normal),
        ("drep.committeeNoConfidence", d.committee_no_confidence),
        ("drep.updateToConstitution", d.update_to_constitution),
        ("drep.hardForkInitiation", d.hard_fork_initiation),
        ("drep.ppNetworkGroup", d.pp_network_group),
        ("drep.ppEconomicGroup", d.pp_economic_group),
        ("drep.ppTechnicalGroup", d.pp_technical_group),
        ("drep.ppGovGroup", d.pp_gov_group),
        ("drep.treasuryWithdrawal", d.treasury_withdrawal),
    ] {
        o.row(k, v);
    }
    for (k, v) in [
        ("committeeMinSize", g.committee_min_size),
        ("committeeMaxTermLength", g.committee_max_term_length as u64),
        ("govActionLifetime", g.gov_action_lifetime as u64),
        ("govActionDeposit", g.gov_action_deposit),
        ("dRepDeposit", g.d_rep_deposit),
        ("dRepActivity", g.d_rep_activity as u64),
        ("minFeeRefScriptCostPerByte", g.min_fee_ref_script_cost_per_byte),
    ] {
        o.row(k, v);
    }
    let costs: Vec<String> = g.plutus_v3_cost_model.iter().map(i64::to_string).collect();
    o.row("plutusV3CostModel", costs.join(" "));
    o.row("anchor", format!("{} {}", g.constitution.anchor.url, g.constitution.anchor.data_hash));
    o.opt("script", &g.constitution.script);
    for (k, v) in sorted(&g.committee.members) {
        o.row(format!("members.{k}"), v);
    }
    let t = &g.committee.threshold;
    o.row("threshold", format!("{}/{}", t.numerator, t.denominator));
}

fn accepts(era: &str, text: &str) -> bool {
    match era {
        "byron" => serde_json::from_str::<byron::GenesisFile>(text).is_ok(),
        "shelley" => serde_json::from_str::<shelley::GenesisFile>(text).is_ok(),
        "alonzo" => serde_json::from_str::<alonzo::GenesisFile>(text).is_ok(),
        _ => serde_json::from_str::<conway::GenesisFile>(text).is_ok(),
    }
}

/// The document with only the first two entries, by key, of every map of more than 200. The edits
/// start from this: whether an entry is accepted does not depend on its 14,000 neighbours.
fn cut(v: &Value) -> Value {
    match v {
        Value::Object(m) if m.len() > 200 => m.iter().take(2).map(|(k, x)| (k.clone(), x.clone())).collect(),
        Value::Object(m) => m.iter().map(|(k, x)| (k.clone(), cut(x))).collect(),
        other => other.clone(),
    }
}

/// Every place in the document, at most two entries of each big map and each list.
fn places(v: &Value, at: &str, out: &mut Vec<String>) {
    let mut visit = |key: String, child: &Value| {
        let path = format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"));
        out.push(path.clone());
        places(child, &path, out);
    };
    match v {
        Value::Object(map) => {
            let few = if map.len() > 40 { 2 } else { map.len() };
            for (k, child) in map.iter().take(few) {
                visit(k.clone(), child);
            }
        }
        Value::Array(list) => {
            for (i, child) in list.iter().enumerate().take(2) {
                visit(i.to_string(), child);
            }
        }
        _ => {}
    }
}

/// Marks the edited place until the text is final, so that a replacement is never read as a number.
const MARK: &str = "@edited@";

/// The replacements as JSON text. `remove` takes the entry out.
const EDITS: [&str; 16] = [
    "remove", "null", "true", "0", "-1", "0.5", "1.5", "7e0", "70000", "5000000000",
    "18446744073709551616", "\"\"", "\"x\"", "\"7\"", "[]", "{}",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (data, out) = (Path::new(&args[1]), Path::new(&args[2]));
    let mut parsed = Out(vec![]);
    let mut verdicts = vec![];
    let mut utxos = vec![];
    let mut names: Vec<String> = fs::read_dir(data)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with("-genesis.json"))
        .collect();
    names.sort();
    for name in &names {
        let era = name.trim_end_matches("-genesis.json").rsplit('-').next().unwrap();
        let path = data.join(name);
        let mut o = Out(vec![]);
        let mut rows: Vec<String> = vec![];
        match era {
            "byron" => {
                let g = byron::from_file(&path).unwrap();
                byron_rows(&g, &mut o);
                for (id, address, amount) in byron::genesis_utxos(&g) {
                    rows.push(format!("{id}\t{}\t{amount}", address.to_base58()));
                }
            }
            "shelley" => {
                let g = shelley::from_file(&path).unwrap();
                shelley_rows(&g, &mut o);
                for (id, address, amount) in shelley::shelley_utxos(&g) {
                    rows.push(format!("{id}\t{}\t{amount}", address.to_hex()));
                }
            }
            "alonzo" => alonzo_rows(&alonzo::from_file(&path).unwrap(), &mut o),
            _ => conway_rows(&conway::from_file(&path).unwrap(), &mut o),
        }
        parsed.0.extend(o.0.iter().map(|r| format!("{name}\t{r}")));

        rows.sort();
        if rows.len() > 100 {
            let all: String = rows.iter().map(|r| format!("{r}\n")).collect();
            utxos.push(format!("{name}\t{}\t{}\tdigest", rows.len(), Hasher::<256>::hash(all.as_bytes())));
        } else {
            utxos.extend(rows.iter().map(|r| format!("{name}\t{r}")));
        }

        let original = cut(&serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap());
        let mut at = vec![];
        places(&original, "", &mut at);
        for place in at {
            for edit in EDITS {
                let mut v = original.clone();
                let (parent, key) = place.rsplit_once('/').unwrap();
                let key = key.replace("~1", "/").replace("~0", "~");
                match (v.pointer_mut(parent).unwrap(), edit) {
                    (Value::Object(m), "remove") => drop(m.remove(&key)),
                    (Value::Object(m), _) => drop(m.insert(key, MARK.into())),
                    (Value::Array(l), "remove") => drop(l.remove(key.parse().unwrap())),
                    (Value::Array(l), _) => l[key.parse::<usize>().unwrap()] = MARK.into(),
                    _ => unreachable!(),
                }
                let text = v.to_string().replace(&format!("\"{MARK}\""), edit);
                let ok = panic::catch_unwind(|| accepts(era, &text)).unwrap_or(false);
                verdicts.push(format!("{name}\t{place}\t{edit}\t{}", if ok { "ok" } else { "refused" }));
            }
        }
    }
    for (file, rows) in [("parsed.tsv", parsed.0), ("verdicts.tsv", verdicts), ("utxos.tsv", utxos)] {
        fs::write(out.join(file), rows.join("\n") + "\n").unwrap();
    }
}
