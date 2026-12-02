# Evaluation

`tests/gold.tsv` holds hand-written `finglish<TAB>persian` pairs, independent of
every corpus. Lines alternate dev (even index) and test (odd index). Run:

```
cargo run --release --example eval            # scores
cargo run --release --example eval -- -v      # also lists top-1 misses
cargo run --release --example eval -- --from 179   # only later entries
```

Top-1 is exact match of the whole line. Top-3 checks each word has the gold
spelling among its first three candidates.

Rules used so far: tune weights on dev, report test; add new gold entries
blind to the data under test; never fit the data to a single failure.

## Results

Code-only change (old data): keying frequencies by the ZWNJ-stripped form.

| | before | after |
|---|---|---|
| dev words | 85.7% | 88.6% |
| dev phrases | 40.0% | 55.0% |
| test words | 86.8% | 91.2% |
| test phrases | 47.6% | 61.9% |

New unigram list (weights 0.4 / 0.2 / 0.4) vs old, after the ZWNJ preference
rule, on the 51 phrase entries added later (unseen when weights were chosen):

| | old data | new data |
|---|---|---|
| dev phrases top-1 | 34.6% | 69.2% |
| test phrases top-1 | 44.0% | 64.0% |

Single sources alone were worse than the mix (Wikipedia alone: dev phrases
55%, subtitles alone: dev words 85.7%), so the mix is used.

Remaining known failure types: genuinely ambiguous words (`chai` vs `چی`,
`ali` vs `عالی`), final `e` (`nakone` vs `نکن`), and table gaps such as a
silent `y` (`biyam` for `بیام`).

Final comparison on all gold entries (top-1):

| | old data | new unigram | + bigrams | + dict without tanwin |
|---|---|---|---|---|
| dev words | 88.6% | 92.9% | 92.9% | 94.3% |
| dev phrases | 41.3% | 69.6% | 78.3% | 80.4% |
| test words | 89.9% | 95.7% | 95.7% | 95.7% |
| test phrases | 52.2% | 69.6% | 71.7% | 73.9% |

Many remaining misses are spelling-convention differences in the gold file
(`میریم` vs `می‌ریم`), not conversion errors.
