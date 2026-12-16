# How a repository works

## Repository structure

`ref init` creates `.ref/config.yaml` and `.ref/refs/` in the current directory. It does not initialize Git. A populated project looks like this:

```text
thesis/
├── .git/
├── .ref/
│   ├── config.yaml
│   ├── refs/
│       ├── Rocchio1971RelevanceFeedback/
│       │   └── ref.yaml
│       └── Smith2024AttentionModels/
│           └── ref.yaml
│   └── source/
│       └── Rocchio1971RelevanceFeedback.pdf
├── thesis.tex
└── references.bib
```

The reference directory name is its citation key and canonical identity. `ref.yaml`
is authoritative metadata and records only a managed PDF's filename. The default
configuration and a representative metadata file include:

```yaml
version: 1
pdf_directories:
  - source
pdf_hashing: true
```

```yaml
type: article
title: Example Paper
authors:
  - given: Jane
    family: Smith
year: 2024
container_title: Journal of Examples
publisher: Example Press
volume: "12"
issue: "3"
pages: 10-20
doi: 10.1234/example
url: https://example.org
tags:
  - recommender-systems
notes: |
  Relevant to the methodology section.
pdf_filename: Example2024Paper.pdf
pdf_sha256: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef
```

These field names are part of the stored format. Manual editing of `.ref/refs/<key>/ref.yaml` is supported, either directly or with `ref edit <key>`; run `ref doctor` afterward to detect many mistakes. Use `ref rename` rather than manually renaming a reference directory.

## Repository discovery

Except for `init`, commands find the nearest `.ref` directory by searching the current directory and then its parents. For example, running this from `thesis/chapters/methods`:

```bash
ref search rocchio
```

finds `thesis/.ref`. If repositories are nested, the nearest one wins.

`clean` is intentionally asymmetric: it also discovers `.ref` upward, but searches for citation usage only from the invocation directory downward. See [`ref clean`](clean.md) before using it from a subdirectory.

## Citation keys

When `--key` is omitted, a newly added reference gets a creation-time key of the general form:

```text
<FirstAuthorFamilyName><Year><UpToTwoTitleWords>
```

`ref` normalizes the first author's complete family name, then prefers the first two title words beginning with uppercase letters. If fewer than two title words are capitalized, it uses the first two usable words instead. For example:

```text
Author: Joseph J. Rocchio
Year:   1971
Title:  Relevance Feedback in Information Retrieval
Key:    Rocchio1971RelevanceFeedback
```

Multi-part surnames become PascalCase (`van der Waals` becomes `VanDerWaals`), common Latin diacritics are transliterated (`Müller` becomes `Muller`), and punctuation is removed (`O'Connor` becomes `OConnor`). Collisions receive uppercase alphabetic suffixes such as `A` and `B`.

Author-based generation requires a first author and year. `--key` overrides generation, and imported bibliography keys are preserved. A key is stable after creation: editing title, author, or year never regenerates it. Change identity explicitly with `ref rename`, which does **not** rewrite citations in project source files.

## PDFs and source availability

A reference may exist without a PDF, especially after `ref import`, `ref add --no-pdf`, or DOI lookup. Add one later with `ref attach`. Both `add` and `attach` copy the PDF into the repository without deleting or changing the source, and neither silently overwrites an existing reference attachment.

`pdf_directories` is an ordered list that defaults to `source`. Relative entries
are resolved from `.ref`; absolute entries are supported when PDFs live elsewhere.
New PDFs are copied to the first directory, which is created lazily, named
`<citation-key>.pdf`, and stored as that basename in `pdf_filename`.

PDF integrity hashing is enabled by default, including for older configuration
files that omit `pdf_hashing`. When adding or attaching a PDF, `ref` streams it
through SHA-256 and stores the lowercase digest as `pdf_sha256`. To opt out
globally, set `pdf_hashing: false` in `.ref/config.yaml`; existing hashes are
retained, but no command computes or verifies them.

Existing `pdf_filename` values may be plain names, relative paths, or absolute
paths. Relative values are searched beneath each configured directory in order,
then relative to `.ref`; absolute values are checked directly. The first readable,
non-empty regular file wins. Direct fallback paths are external and are never
renamed or deleted automatically.

`ref doctor` reports a missing source PDF as a warning. With hashing enabled, it
also verifies stored hashes: a mismatch is an integrity error and a PDF lacking
a hash produces a warning with a `ref hash` hint. Doctor never modifies metadata.
An unreadable, empty, or non-file resolved PDF is an error. `ref doctor --strict` is therefore useful as a
final thesis-quality check requiring a canonical local source artifact for every
reference.

A PDF indicates only local source availability. Its presence does not establish that it is the correct publication, was read, supports a claim, or is scientifically valid.

For legacy attachments, see [`ref migrate-pdfs`](migrate-pdfs.md). To refresh integrity hashes, see [`ref hash`](hash.md).

[Back to the manual](README.md)
