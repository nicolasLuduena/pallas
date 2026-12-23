"""Writes one self-contained CDDL file per protocol, for `network-cddl`, from the ouroboros-network,
cardano-blueprint and CIPs repositories: `schemas.py OUROBOROS BLUEPRINT CIPS OUT`.

Imports become definitions with the prefix the importing file uses.
"""

import pathlib
import re
import sys

ouroboros, blueprint, cips, out = map(pathlib.Path, sys.argv[1:])
specs = ouroboros / "cardano-diffusion/protocols/cddl/specs"
out.mkdir(parents=True, exist_ok=True)


def code(path):
    text = "\n".join(line.split(";")[0] for line in path.read_text().splitlines())
    # The cddl crate finds no map key by a choice of literals: 0.10.7 refuses the blueprint's own
    # handshake vectors. So any number may be a key here. The accept message, which has the version
    # beside its data, is still checked exactly.
    text = re.sub(r"\* versionNumber =>", "* uint =>", text)
    return re.sub(
        r"\{ \* versionNumber_v14_to_v16 => (\S+)\s*, \* versionNumber_v17_to_last => (\S+)\s*\}",
        r"{ * uint => \1 / \2 }", text)


def prefixed(path, prefix):
    text = code(path)
    names = re.findall(r"^([A-Za-z_][\w-]*)\s*=", text, re.M)
    for n in names:
        text = re.sub(rf"(?<![\w.-]){re.escape(n)}(?![\w-])", f"{prefix}.{n}", text)
    return text


base = prefixed(specs / "network.base.cddl", "base")
data = prefixed(specs / "node-to-node-version-data-v14.cddl", "v14")
data += prefixed(specs / "node-to-node-version-data-v17.cddl", "v17")

for name in [
    "chain-sync", "block-fetch", "tx-submission2", "keep-alive", "peer-sharing-v14",
    "local-tx-submission", "local-tx-monitor", "local-state-query", "handshake-node-to-client",
]:
    (out / f"{name}.cddl").write_text(code(specs / f"{name}.cddl") + "\n" + base)
(out / "handshake-v14.cddl").write_text(code(specs / "handshake-node-to-node-v14.cddl") + "\n" + data + base)
for new, old in [("v7", "handshake-node-to-node"), ("v11", "handshake-node-to-node-v11-12"), ("v13", "handshake-node-to-node-v13")]:
    (out / f"handshake-{new}.cddl").write_text(code(specs / "obsolete" / f"{old}.cddl"))

# The blueprint also fixes what the network specification calls `any`. The ledger's own types stay
# opaque bytes here.
n2n = blueprint / "src/network/node-to-node"
types = """
base.word16 = uint .size 2
base.word32 = uint .size 4
base.word64 = uint .size 8
base.slotno = base.word64
base.blockno = base.word64
base.hash = bstr .size 32
header.header = [0, [[0, base.word32], #6.24(bytes)] / [[1, base.word32], #6.24(bytes)]]
              / [1..8, #6.24(bytes)]
block.cardanoBlock = #6.24(bytes)
tx.tx = [0, any] / [1..8, #6.24(bytes)]
txId.txId = [0, [0..3, base.hash]] / [1..8, base.hash]
"""
for name in ["chainsync", "blockfetch", "txsubmission2"]:
    (out / f"blueprint-{name}.cddl").write_text(code(n2n / name / "messages.cddl") + types)

blocks = re.findall(r"```cddl\n(.*?)```", (cips / "CIP-0137/README.md").read_text(), re.S)
for name, root in [("local-msg-submission", "localMessageSubmissionMessage"), ("local-msg-notification", "localMessageNotificationMessage")]:
    text = next(b for b in blocks if b.startswith(root))
    # The CIP spells this rule with two capitalisations.
    text = text.replace("MsgReplyMessagesNonBlocking", "msgReplyMessagesNonBlocking")
    (out / f"{name}.cddl").write_text("\n".join(line.split(";")[0] for line in text.splitlines()))
