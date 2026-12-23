#!/usr/bin/env python3
"""Writes pkg/configs/cost_models.blood's name tables from the Plutus source:

    cost_models.py PLUTUS_CHECKOUT PALLAS_COST_MODELS_RS > ../../pkg/configs/cost_model_names.blood

The ledger names parameters after the constructors of `ParamName`, in order, except for six V1
names that kept their Alonzo spelling (`plutusV1ParamNames` in the ledger's `CostModels.hs`).
Reports on stderr where the tables of Rust Pallas differ.
"""
import re
import sys

OLD_V1 = {
    "blake2b_256-cpu-arguments-intercept": "blake2b-cpu-arguments-intercept",
    "blake2b_256-cpu-arguments-slope": "blake2b-cpu-arguments-slope",
    "blake2b_256-memory-arguments": "blake2b-memory-arguments",
    "verifyEd25519Signature-cpu-arguments-intercept": "verifySignature-cpu-arguments-intercept",
    "verifyEd25519Signature-cpu-arguments-slope": "verifySignature-cpu-arguments-slope",
    "verifyEd25519Signature-memory-arguments": "verifySignature-memory-arguments",
}


def ledger_names(checkout, version):
    path = f"{checkout}/plutus-ledger-api/src/PlutusLedgerApi/V{version}/ParamName.hs"
    text = open(path).read()
    body = text[text.index("data ParamName"):]
    body = re.sub(r"--.*|\{-.*?-\}", "", body[: body.index("deriving")])
    names = re.findall(r"[=|]\s*([A-Z][\w']*)", body)
    names = [(n[0].lower() + n[1:]).replace("'", "-") for n in names]
    return [OLD_V1.get(n, n) for n in names] if version == 1 else names


def pallas_names(path, version):
    table = re.search(rf"const V{version}_NAMES: \[&str; \d+\] = \[(.*?)\];", open(path).read(), re.S)
    return re.findall(r'"([^"]+)"', table.group(1))


print("/// Made by `oracle/configs/cost_models.py` from `PlutusLedgerApi/V*/ParamName.hs`.")
print("namespace pallas.configs")
for version in (1, 2, 3):
    names = ledger_names(sys.argv[1], version)
    assert len(names) == len(set(names))
    for i, (theirs, ours) in enumerate(zip(pallas_names(sys.argv[2], version), names)):
        if theirs != ours:
            print(f"V{version}[{i}]: Pallas {theirs}, Plutus {ours}", file=sys.stderr)
    print(f"\npriv const V{version}_NAMES: [str; {len(names)}] = [")
    print(",\n".join(f'    "{n}"' for n in names))
    print("]")
