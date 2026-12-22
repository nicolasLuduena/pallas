#!/usr/bin/env python3
"""Copies the published vectors pallas_bls12_381 is tested against, unabridged.

    python3 -I collect.py REFS VECTORS

REFS holds checkouts of plutus, cardano-base and cfrg/draft-irtf-cfrg-hash-to-curve (the source of
RFC 9380) under those names; VECTORS is blood/pkg/bls12_381/vectors.
"""
import json, pathlib, shutil, sys

refs, out = map(pathlib.Path, sys.argv[1:3])

# Every BLS12-381 conformance test: its name, its program and the expected result, verbatim.
root = refs / "plutus/plutus-conformance/test-cases/uplc/evaluation/builtin/semantics"
with open(out / "plutus_conformance.txt", "w") as f:
    for path in sorted(root.glob("bls12_381*/**/*.uplc")):
        f.write(f"=== {path.relative_to(root).parent}\n{path.read_text().rstrip()}\n")
        f.write(f"--- expected\n{pathlib.Path(str(path) + '.expected').read_text().rstrip()}\n")

base = refs / "cardano-base/cardano-crypto-class/bls12-381-test-vectors/test_vectors"
for name in ["bls_sig_aug_test_vectors", "ec_operations_test_vectors", "h2c_large_dst", "pairing_test_vectors", "serde_test_vectors"]:
    shutil.copy(base / name, out / f"cardano_{name}.txt")

h2c = refs / "draft-irtf-cfrg-hash-to-curve/poc/vectors"
for g in "12":
    suite = f"BLS12381G{g}_XMD:SHA-256_SSWU_RO_"
    v = json.loads((h2c / f"{suite}.json").read_text())
    assert v["ciphersuite"] == suite
    shutil.copy(h2c / f"{suite}.json", out / f"rfc9380_g{g}.json")
for size in ["38", "256"]:
    shutil.copy(h2c / f"expand_message_xmd_SHA256_{size}.json", out / f"rfc9380_expand_{size}.json")
