# `ref last`

Print the citation key most recently added to the repository, or request more
keys in newest-first order. Output is one key per line for direct use in shell
pipelines. Legacy references without persisted creation metadata are omitted.

```bash
ref last
ref last -n 5
key=$(ref last)
```

[Back to the manual](README.md)
