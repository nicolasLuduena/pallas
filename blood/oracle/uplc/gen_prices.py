#!/usr/bin/env python3
"""Prices builtin calls from the Plutus cost model files, for every semantics variant.

usage: python3 -I gen_prices.py <plutus checkout> <output file>

A second implementation of `CostingFun.Core`, straight from the JSON, to check the generated tables
and the Blood arithmetic against. One line per call, tab separated:

    <variant A-G> <builtin> <sizes, comma separated> <cpu> <mem>

and per variant and machine step `<variant> <step name> - <cpu> <mem>`.
"""
import json, re, sys

plutus, out = sys.argv[1], sys.argv[2]
TOP = 2**63 - 1
clamp = lambda n: max(-TOP - 1, min(TOP, n))
mul = lambda *a: clamp(a[0] * a[1]) if len(a) == 2 else mul(mul(*a[:-1]), a[-1])
add = lambda *a: clamp(a[0] + a[1]) if len(a) == 2 else add(add(*a[:-1]), a[-1])

def price(m, s):
    a, t = m["arguments"], m["type"]
    x, y, z, u = (list(s) + [0] * 4)[:4]
    line = lambda n: add(a["intercept"], mul(a["slope"], n))
    quad = lambda n: add(a["c0"], mul(a["c1"], n), mul(a["c2"], n, n))
    return {
        "constant_cost": lambda: a,
        "linear_in_x": lambda: line(x), "linear_in_y": lambda: line(y), "linear_in_y2": lambda: line(y),
        "linear_in_z": lambda: line(z), "linear_in_u": lambda: line(u),
        "added_sizes": lambda: line(add(x, y)),
        "subtracted_sizes": lambda: line(max(a["minimum"], clamp(x - y))),
        "multiplied_sizes": lambda: line(mul(x, y)),
        "min_size": lambda: line(min(x, y)), "max_size": lambda: line(max(x, y)),
        "linear_on_diagonal": lambda: line(x) if x == y else a["constant"],
        "linear_in_x_and_y": lambda: add(a["intercept"], mul(a["slope1"], x), mul(a["slope2"], y)),
        "linear_in_y_and_z": lambda: add(a["intercept"], mul(a["slope1"], y), mul(a["slope2"], z)),
        "linear_in_max_yz": lambda: line(max(y, z)),
        "literal_in_y_or_linear_in_z": lambda: line(z) if y == 0 else y,
        "quadratic_in_x": lambda: quad(x), "quadratic_in_y": lambda: quad(y), "quadratic_in_z": lambda: quad(z),
        "quadratic_in_x_and_y": lambda: max(a["minimum"], add(
            a["c00"], mul(a["c10"], x), mul(a["c01"], y), mul(a["c20"], x, x), mul(a["c11"], x, y), mul(a["c02"], y, y))),
        "exp_mod_cost": lambda: (lambda c: c if x <= z else add(c, c // 2))(add(
            a["coefficient00"], mul(a["coefficient11"], y, z), mul(a["coefficient12"], y, z, z))),
        "with_interaction_in_x_and_y": lambda: add(
            mul(a["c10"], x), mul(a["c01"], y), mul(a["c11"], mul(x, y)), a["c00"]),
        "const_above_diagonal": lambda: a["constant"] if x < y else price(a["model"], s),
        "above_and_below_diagonal": lambda: price(a["model"], (max(x, y), min(x, y))),
    }[t]()

src = open(plutus + "/plutus-core/plutus-core/src/PlutusCore/Default/Builtins.hs").read()
arity = {n[0].lower() + n[1:]: {"One": 1, "Two": 2, "Three": 3, "Four": 4, "Six": 6}[k]
         for k, n in re.findall(r"runCostingFun(\w+?)Arguments? \. param(\w+)", src)}
SAMPLES = [(1, 1, 1, 1), (3, 3, 3, 3), (1, 7, 2, 5), (9, 2, 4, 1), (0, 0, 0, 0), (250, 40, 1000, 30), (40, 250, 0, 12),
           (2**40, 2**41, 2**42, 2**40)]
FILES = dict(A="A", B="B", C="C", D="D", E="E", F="D", G="E")
with open(out, "w") as f:
    for v, j in FILES.items():
        model = json.load(open(f"{plutus}/plutus-core/cost-model/data/builtinCostModel{j}.json"))
        assert set(model) == set(arity)
        for b in sorted(model):
            for s in dict.fromkeys(s[:min(arity[b], 4)] for s in SAMPLES):
                m = model[b]
                f.write(f"{v}\t{b}\t{','.join(map(str, s))}\t{price(m['cpu'], s)}\t{price(m['memory'], s)}\n")
        for step, c in json.load(open(f"{plutus}/plutus-core/cost-model/data/cekMachineCosts{j}.json")).items():
            f.write(f"{v}\t{step}\t-\t{c['exBudgetCPU']}\t{c['exBudgetMemory']}\n")
