# `ref hash`

Compute SHA-256 hashes for available PDFs and store them in `ref.yaml`. Hashing must be enabled in `config.yaml`. Verify unexpected changes before replacing a stored hash.

Refresh missing or intentionally outdated hashes safely with a preview-first
workflow (external PDF files are read, never changed):

```bash
ref hash --dry-run
ref hash
ref doctor
```

[Back to the manual](README.md)
