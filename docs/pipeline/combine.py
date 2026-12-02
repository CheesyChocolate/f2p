#!/usr/bin/env python3
"""Combine per-source unigram counts into one weighted list.

usage: combine.py OUT.tsv MAXVOCAB w_opus w_wiki w_cc100
Score = sum_s w_s * count_s / total_s * 1e6  (per-million, weighted).
Output rows: surface<TAB>score(int), sorted by score desc.  Surface forms that
differ only by ZWNJ stay separate rows here; the engine groups them later.
"""
import sys
from collections import defaultdict

out, maxv = sys.argv[1], int(sys.argv[2])
weights = dict(zip(["opus", "wiki", "cc100"], map(float, sys.argv[3:6])))
score = defaultdict(float)
for src, w in weights.items():
    if w == 0:
        continue
    total = int(open(f"work/{src}.total").read())
    for line in open(f"work/{src}.uni.tsv", encoding="utf8"):
        word, c = line.rstrip("\n").split("\t")
        score[word] += w * int(c) / total * 1e6
rows = sorted(score.items(), key=lambda kv: -kv[1])[:maxv]
with open(out, "w", encoding="utf8") as o:
    for w, s in rows:
        o.write(f"{w}\t{max(1, round(s * 100))}\n")  # keep 2 decimals of ppm
print(len(rows), "words; top:", [w for w, _ in rows[:15]])
