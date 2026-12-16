# `ref clean`

Find citation keys with no textual occurrence in the selected source scope, then remove their complete reference directories:

```bash
ref clean [PATH ...] [--dry-run] [--yes]
ref clean --dry-run
ref clean
ref clean --yes
ref clean chapters/
ref clean introduction.tex chapters/methods/
```

The repository is discovered upward, but the **scan root is the current directory**, and scanning only moves downward. Optional paths are relative to that directory and can only narrow the scan. Running from a nested directory may classify references used in parent or sibling directories as unused, so preview with `--dry-run` first.

Matching is literal, case-sensitive, and bounded by citation-key characters. An exact occurrence in a comment or plain-text note counts as usage; this conservative rule favors retaining references. `.ref`, `.git`, PDFs, `.bib`, `.bibtex`, binary files, and files covered by the supported repository-root Git ignore rules do not count. If any candidate cannot be inspected completely, deletion is prevented. Without `--yes`, destructive cleanup asks for confirmation.

[Back to the manual](README.md)
