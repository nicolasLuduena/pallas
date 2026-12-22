#!/bin/sh
# Rebuilds pkg/math/vectors/node-arithmetic-sample.tsv from the full corpus of pallas-math:
# every 400th row, and every row whose comparison took three iterations or more.
# Columns: x, a, b (raw), then the node's exp(x), -ln(a), 1 - 0.9^b, ordering, iterations.
set -eu
cd "$(dirname "$0")/../../.."
data=pallas-math/tests/data
gzip -dc "$data/node-arithmetic.tsv.gz" | paste "$data/golden_tests.txt" - | tr ' ' '\t' |
    awk -F'\t' 'NF != 8 { print "bad row " NR > "/dev/stderr"; exit 1 } NR % 400 == 1 || $8 >= 3' \
    > blood/pkg/math/vectors/node-arithmetic-sample.tsv
