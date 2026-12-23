Python used to survey fixtures and to fetch `pkg/quirks/vectors/`. Kept as it ran: paths under
`/home/claude` and the `chain.py` they call belong to the machine it was written on. `scan.py` is a small
CBOR parser with byte offsets, `survey.py`, `txs.py` and `rows.py` read blocks, `vec.py` and `vecm.py` write
the vectors, `forks.py` samples the hard forks, `scan_cache.py` searches transactions already fetched.
