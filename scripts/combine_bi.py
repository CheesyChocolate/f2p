#!/usr/bin/env python3
"""Combine per-source bigram counts (keyed by ZWNJ-stripped words).

usage: combine_bi.py OUT.tsv MAXPAIRS w_opus w_wiki w_cc100
Needs work/{src}.bi.tsv and work/{src}.bi.total (token count of the bigram
pass).  Score uses the same unit as combine.py (weighted ppm * 100) so that
bigram/unigram ratios are directly comparable.
"""
import sys
from collections import defaultdict

out, maxp = sys.argv[1], int(sys.argv[2])
weights = dict(zip(["opus", "wiki", "cc100"], map(float, sys.argv[3:6])))
score = defaultdict(float)
for src, w in weights.items():
    if w == 0:
        continue
    total = int(open(f"work/{src}.bi.total").read())
    for line in open(f"work/{src}.bi.tsv", encoding="utf8"):
        a, b, c = line.rstrip("\n").split("\t")
        score[(a, b)] += w * int(c) / total * 1e6
rows = sorted(score.items(), key=lambda kv: -kv[1])[:maxp]
with open(out, "w", encoding="utf8") as o:
    for (a, b), s in rows:
        o.write(f"{a}\t{b}\t{max(1, round(s * 100))}\n")
print(len(rows), "pairs; top:", [f"{a} {b}" for (a, b), _ in rows[:8]])
