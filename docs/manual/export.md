# `ref export`

Generate deterministic UTF-8 BibLaTeX ordered by citation key:

```bash
ref export
ref export > references.bib
ref export --output references.bib
```

Only the `biblatex` format is currently supported (and is the default). `--output` writes atomically; stdout supports shell redirection. The authority model is:

```text
.ref/             authoritative reference data
references.bib    generated, derived representation
```

Do not maintain independent edits in generated `references.bib`; they are lost the next time it is exported.

[Back to the manual](README.md)
