# `ref doctor`

Check repository structure, citation keys, YAML/domain metadata, DOI syntax and duplicates, and source PDF status:

```bash
ref doctor
ref doctor --strict
```

Diagnostics have two severities:

- **Errors** indicate invalid structure or data, including malformed metadata/DOIs and invalid or empty source PDFs. They return a non-zero status.
- **Warnings** identify usable but incomplete or suspicious records, including missing authors, years, source PDFs, and duplicate normalized DOIs. A normal run still succeeds when it has only warnings.
- **Strict mode** makes warnings return a non-zero status too, which is useful in CI and before final submission.

## URL checks

`ref doctor` checks stored URLs by default. Reachable and redirected results are informational; client/server errors, timeouts, and connection/DNS/TLS failures are warnings (and therefore fail `--strict`). Use `ref doctor --no-network` to retain all local integrity checks while making no URL requests.

[Back to the manual](README.md)
