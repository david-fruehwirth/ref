# `ref where`

Print the existing source PDF for an exact citation key using the same lookup
rules as `ref open`. No viewer is launched.

```bash
ref where Foo123              # absolute path by default
ref where --absolute Foo123
ref where --relative Foo123   # relative to the current working directory
```

On success, stdout contains only the unquoted path and a newline. Check the
exit status before forwarding the result and quote it to preserve spaces.

```bash
pdf=$(ref where Foo123) && pdfinfo "$pdf"
```

Exit status is `0` on success, `1` for lookup or path errors (including an
unknown key or a missing, empty, or unreadable PDF), and `2` for usage errors
such as combining both flags. Errors go to stderr and leave stdout empty.
Paths must fit on one UTF-8 line. If the PDF is on a different drive, use
`--absolute`. With `--json`, the standard envelope provides
`result.citation_key` and `result.source_pdf_path` on success.

[Back to the manual](README.md)
