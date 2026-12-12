# `ref search`

Perform a case-insensitive substring search across citation keys, authors, titles, tags, and years. Results use deterministic relevance and citation-key ordering:

```bash
ref search <QUERY>
ref search rocchio
ref search "relevance feedback"
ref search smith --author
ref search attention --title
ref search 2024 --year
ref search eeg --tag
ref search Rocchio --key
```

Use at most one of `--key`, `--author`, `--title`, `--year`, or `--tag` per search.

[Back to the manual](README.md)
