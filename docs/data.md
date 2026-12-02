# Data

## Sources (built December 2026)

| Source | Size used | Tokens counted | Register |
|---|---|---|---|
| OpenSubtitles fa (OPUS v2018 mono) | all, 13.0M lines | 63.0M | casual speech |
| Persian Wikipedia latest dump | all, 173.5M lines | 303.3M | formal |
| CC-100 fa (first 1.5 GB of the xz) | slice, 44.1M lines | 918.6M | mixed web |

The old list was Persian Wikipedia from 2012. Casual forms (`میخوام`, `خونه`,
`چطوری`) were rare or missing, which is why casual finglish ranked badly.

## Normalisation (scripts/count.py)

- Arabic yeh and kaf forms mapped to Persian ی and ک; hamza-alef variants to ا.
- Diacritics, tatweel, ZWJ and directional marks removed.
- Tokens are runs of Persian letters and ZWNJ; leading and trailing ZWNJ trimmed.
- `می` and `نمی` followed by whitespace are joined to the next word with ZWNJ,
  because subtitles often write `می خوام`.
- Wikipedia markup (templates, links, tags, urls) stripped line by line.

## Combining sources

Scores are per million tokens so the huge corpora do not drown the subtitles,
then summed with weights. Weights used: subtitles 0.4, Wikipedia 0.2,
CC-100 0.4 (see `evaluation.md` for why). Top 300,000 words kept.

Bigrams are counted only over the 80,000 most frequent words, keyed by the
ZWNJ-stripped form.

## Rebuilding

Scripts are in `scripts/` and were run on a remote server with python3:

```
python3 count.py opus  opus-fa.txt.gz        work/opus
python3 count.py wiki  fawiki.xml.bz2        work/wiki
python3 count.py cc100 cc100-fa.txt.xz.part  work/cc100
python3 combine.py out.tsv 300000 0.4 0.2 0.4        # -> data/persian-word-freq.txt
# take the top 80k stripped keys of out.tsv into work/vocab.txt, then:
python3 count.py opus  ... work/opus  work/vocab.txt   # writes work/opus.bi.tsv
python3 combine_bi.py bi.tsv 600000 0.4 0.2 0.4        # -> data/persian-bigrams.txt
```

Bigram passes write `work/<src>.bi.total` and leave the unigram totals alone.

The new lists replaced the 2012 data after beating it on every gold split
(see `evaluation.md`). Tanwin was stripped from the dict adverbs because people
do not type it.

## Licensing note

The files in `data/` derive from the finglish package and from corpora with
their own terms (Wikipedia is CC BY-SA, OpenSubtitles and CC-100 have their own
conditions). Attribution headers were removed on request, so add the proper
notices back before sharing or publishing the repository.
