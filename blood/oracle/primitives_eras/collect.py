#!/usr/bin/env python3
"""Collects the real and golden transactions `blood/pkg/primitives` is tested against.

    collect.py <chain.py> <cardano-ledger checkout> <dolos checkout> ../../pkg/primitives/vectors

Writes `mainnet_txs.txt`, `ledger_txs.txt` and `mainnet_updates.txt`. `chain.py` stands for any source of original
transaction bytes: `blocks SLOT HASH N` prints Ogmios blocks as JSON lines, `tx HASH` one transaction in hex. Every id is
checked against the bytes here as well.
"""
import glob, hashlib, io, json, subprocess, sys
import cbor2

chain, ledger, dolos, out = sys.argv[1:]

# The ten blocks after each of these are taken, one spot per era.
HEIGHTS = [4600000, 5150000, 5500000, 6500000, 8000000]
# Transactions chosen for what they hold: (era, slot, block, id).
CHOSEN = [
    ("shelley", 4495560, "4705a811502b6dccb376e7d6204233f3e3df61264fcbdfccf954339e224c5155",
     "97e83fa6a412581e4e4d2342f18c8e2d4305a9f06b2ded5d10a6a2e2b93800c5"),  # pool registration
    ("shelley", 4506800, "ddb008b4a1cad00db90f524b5ba94da94f84b2aabe7de6ff4a0d27d89ed222dd",
     "896cf8fefad1eaf0fa056ba3adf28bfb26b06d1beed64cf790deb595dcb2687a"),  # pool retirement
    ("shelley", 4519600, "4bebdc097f358aaf17d1626ae438bc7c42640cb3cdf755c3f780e099ea0f5171",
     "b6122442cb2e783087176ed621510c5657cf24d79296fe6285888847924b2541"),  # pool retirement
    # The two MIR transactions that repaid 64 accounts (Shelley errata 17.4).
    ("mary", 31782565, "c265fc1c669400d6b210f431060633a563ebfc9ed267e5b61ec060cdb5afe2b2",
     "a01b9fe136e5703668c9c7776a76cc8541b84824635d237e270670a8ca56a392"),
    ("mary", 31782565, "c265fc1c669400d6b210f431060633a563ebfc9ed267e5b61ec060cdb5afe2b2",
     "8cab8049e3b8c4802d7d11277b21afc74056223a596c39ef00e002c2d1f507ad"),
]
# Mainnet blocks with parameter updates, whole, from Dolos's test data: PV 5, PV 6, both halves of the PV 7 vote, the first
# V2 cost models, PV 8, and the last change before Conway.
UPDATE_SLOTS = {39469314, 43015590, 71853908, 72380857, 84382400, 106519094}


def run(*args):
    return subprocess.run(["python3", chain, "--net", "mainnet", *map(str, args)], check=True, capture_output=True, text=True).stdout


def items(raw, start, count):
    """The byte ranges of `count` items from `start`."""
    f = io.BytesIO(raw)
    f.seek(start)
    for _ in range(count):
        a = f.tell()
        cbor2.CBORDecoder(f).decode()
        yield a, f.tell()


def tx_id(raw):
    (a, b), = items(raw, 1, 1)
    return hashlib.blake2b(raw[a:b], digest_size=32).hexdigest()


def tx_line(era, slot, block, ident, cbor):
    assert tx_id(bytes.fromhex(cbor)) == ident
    return f"{era} {slot} {block} {ident} {cbor}\n"


def mainnet_txs():
    lines = ["# <era> <slot> <block> <transaction id> <transaction>, all from mainnet\n"]
    lines += [tx_line(era, slot, block, ident, run("tx", ident).strip()) for era, slot, block, ident in CHOSEN]
    for height in HEIGHTS:
        point = json.loads(run("get", f"/blocks/{height}"))
        for text in run("blocks", point["slot"], point["hash"], 10).splitlines():
            block = json.loads(text)
            for tx in block.get("transactions", []):
                lines.append(tx_line(block["era"], block["slot"], block["id"], tx["id"], tx["cbor"]))
    return "".join(lines)


def ledger_txs():
    """`tx.cbor` and `block.cbor` as they are, and the smallest 30 of each era's generated transactions."""
    lines = ["# <era> <golden file, position in it> <transaction or block>, from cardano-ledger's eras/\n"]
    read = lambda name: open(f"{ledger}/eras/{name}", "rb").read()
    for era in ["shelley", "allegra", "mary", "alonzo", "babbage"]:
        lines.append(f"{era} tx.cbor {read(f'{era}/impl/golden/tx.cbor').hex()}\n")
    for name in ["block.cbor", "block-node-issue-4228.cbor"]:
        lines.append(f"alonzo {name} {read(f'alonzo/test-suite/golden/{name}').hex()}\n")
    for era in ["alonzo", "babbage"]:
        raw = read(f"{era}/impl/golden/translations.cbor")
        assert raw[0] == 0x9F
        txs, at = [], 1
        while raw[at] != 0xFF:
            # [version, language, utxo, transaction, purpose, result]
            assert raw[at] == 0x86
            ranges = list(items(raw, at + 1, 6))
            txs.append((len(txs), raw[ranges[3][0] : ranges[3][1]]))
            at = ranges[5][1]
        for i, tx in sorted(sorted(txs, key=lambda x: len(x[1]))[:30]):
            lines.append(f"{era} translations.cbor/{i} {tx.hex()}\n")
    return "".join(lines)


def mainnet_updates():
    found = []
    for path in glob.glob(f"{dolos}/crates/cardano/test_data/mainnet/update_proposal_blocks/*.cbor"):
        raw = open(path, "rb").read()
        try:
            raw = bytes.fromhex(raw.decode().strip())
        except (UnicodeDecodeError, ValueError):
            pass
        if raw[1] < 2:
            continue
        slot = cbor2.loads(raw)[1][0][0][1]
        if slot in UPDATE_SLOTS:
            (a, b), = items(raw, 3, 1)
            found.append((slot, hashlib.blake2b(raw[a:b], digest_size=32).hexdigest(), raw.hex()))
    assert {x[0] for x in found} == UPDATE_SLOTS
    return "# <slot> <hash> <block with its era>, mainnet blocks with parameter updates\n" + "".join(
        f"{slot} {ident} {raw}\n" for slot, ident, raw in sorted(found))


for name, make in [("mainnet_txs", mainnet_txs), ("ledger_txs", ledger_txs), ("mainnet_updates", mainnet_updates)]:
    with open(f"{out}/{name}.txt", "w") as f:
        f.write(make())
