# `ref add`

Add a reference and optionally copy a source PDF into it:

```bash
ref add [PDF] [OPTIONS]
```

With an interactive terminal, omitted title, authors, year, and generated citation key can be prompted for. A non-interactive metadata add requires `--title`. Important options include `--key`, repeatable `--author`, `--year`, `--type`, `--container-title`, `--publisher`, `--doi`, `--url`, comma-separated `--tags`, and `--no-pdf`.

```bash
# Interactive metadata entry with a PDF
ref add paper.pdf

# Fully specified PDF reference with multiple authors
ref add paper.pdf \
  --title "Example Paper" \
  --author "Jane, Smith" \
  --author "John, Doe" \
  --year 2024

# Bibliographic metadata without a PDF
ref add --no-pdf \
  --title "Online Reference" \
  --author "Jane, Smith" \
  --year 2024

# Override generated identity
ref add paper.pdf \
  --key customKey \
  --title "Example Paper" \
  --author "Jane, Smith" \
  --year 2024
```

`ref add --doi 10.1038/nrd842` retrieves CSL-JSON metadata through `doi.org`, creates a reference without a PDF, and requires network access plus a `curl` executable. No PDF is downloaded. If `--doi` is supplied alongside an explicit title, it is stored as manually entered metadata rather than used as the lookup source.

`ref add --url https://example.org/page` checks the URL and creates an author-optional `online` scaffold; see [URL-based creation and checking](online.md#url-based-creation-and-checking).

## Author syntax

Each author supplied to `add` uses `--author "Given names, Family name"`; repeat the option to preserve multiple authors in order:

```bash
ref add paper.pdf \
  --title "Attention Is All You Need" \
  --author "Ashish, Vaswani" \
  --author "Noam, Shazeer" \
  --year 2017
```

Quote values containing spaces so the shell passes each author as one argument. `--author John,Doe` also parses, but the quoted form is clearer.

See also: [Citation keys](repository.md#citation-keys).

[Back to the manual](README.md)
