# `ref import`

Import BibTeX/BibLaTeX records as normal `.ref` references:

```bash
ref import references.bib
```

Citation keys are preserved, the source bibliography is not modified, and attachment fields/PDFs are not imported. Existing citation keys are never overwritten. A structural parse failure occurs before mutation. After successful parsing, invalid or conflicting individual entries are reported and skipped while later entries continue; a partial import exits non-zero.

For an existing thesis:

```bash
cd thesis
ref init
ref import references.bib
ref doctor
```

Existing `\cite{...}` uses retain their identities because import preserves keys. `doctor` will identify imported records whose source PDFs are missing.

Import does not currently implement cross-reference inheritance or editors, and unsupported fields are ignored; unknown entry types are stored as `misc` with a warning.

[Back to the manual](README.md)
