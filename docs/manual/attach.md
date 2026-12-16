# `ref attach`

Copy a non-empty PDF onto an existing reference that does not already have one:

```bash
ref attach Smith2024Attention ~/Downloads/paper.pdf
```

The canonical destination is the first configured PDF directory as `<key>.pdf`; `ref.yaml` records only that basename. The source is untouched, and an existing destination is never overwritten.

[Back to the manual](README.md)
