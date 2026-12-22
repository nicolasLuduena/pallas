"""Collects the Flat programs the Haskell tools wrote, from a checkout of IntersectMBO/plutus:
    python3 haskell_corpus.py /path/to/plutus > ../../pkg/codec/vectors/flat_haskell.txt
All of plutus-conformance, inputs and expected results, and the mainnet validators of
plutus-benchmark/validation. One line per program: its path and its bytes."""
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
paths = [
    *root.glob("plutus-conformance/test-cases/**/*.flat"),
    *root.glob("plutus-conformance/test-cases/**/*.flat.expected"),
    *root.glob("plutus-benchmark/validation/**/*.flat"),
]
for path in sorted(paths):
    data = path.read_bytes()
    # A program that must fail has the name of the failure for its expected result.
    if path.suffix == ".expected" and data.strip() in (b"evaluation failure", b"parse/decode error"):
        continue
    print(path.relative_to(root), data.hex())
