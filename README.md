# ref

`ref` is a Git-like, CLI-native reference manager for scientific writing. References live inside a project-local `.ref` directory as human-readable YAML metadata with optional PDFs. The filesystem is the database, so a library remains easy to inspect, edit, diff, and version beside a LaTeX thesis or paper.

The numbered application behavior specification is maintained in
[`docs/requirements.md`](docs/requirements.md); test annotations link existing
tests to the requirements they validate.

## Why `ref`?

`ref` is designed for terminal-centric, project-local writing workflows. It favors readable files and explicit commands over an opaque global database: metadata can be reviewed in Git, source PDFs can live beside it, and BibLaTeX can be generated whenever the document is built. Normal use requires no GUI, account, background service, or network connection; only DOI lookup and URL reachability checks use the network.

## Installation

Install with Homebrew:

```bash
brew install david-fruehwirth/ref/ref
```

As a fallback, install stable Rust, clone this repository, and install the binary from the checkout:

```bash
cargo install --path .
```

## Cutting a release

In GitHub, open **Actions → Prepare release → Run workflow**, select the
branch to release, and choose a `patch` (default), `minor`, or `major` bump.
The workflow increments the higher of the branch's Cargo version and the latest
stable version tag. It commits the updated `Cargo.toml` and `Cargo.lock`, tags
that commit as `vX.Y.Z`, and pushes both together. If the branch has moved since
you started the run, start a new run instead of rerunning the old one.

The existing release workflow then builds from the tag and publishes the GitHub
release and Homebrew update. The selected branch must allow the workflow token
to push directly. If publishing fails after the tag is pushed, rerun the failed
jobs rather than starting another version bump.

## Quick start

```bash
mkdir thesis
cd thesis
ref init

ref add ~/Downloads/rocchio.pdf \
  --title "Relevance Feedback in Information Retrieval" \
  --author "Joseph J., Rocchio" \
  --year 1971

ref list
ref search rocchio
ref last
ref open Rocchio1971RelevanceFeedback
ref export > references.bib
ref doctor
```

Use the generated bibliography from LaTeX with, for example, `\addbibresource{references.bib}`.

## How it works

### Repository structure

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

### Repository discovery

Except for `init`, commands find the nearest `.ref` directory by searching the current directory and then its parents. For example, running this from `thesis/chapters/methods`:

```bash
ref search rocchio
```

finds `thesis/.ref`. If repositories are nested, the nearest one wins.

`clean` is intentionally asymmetric: it also discovers `.ref` upward, but searches for citation usage only from the invocation directory downward. See [`ref clean`](#ref-clean) before using it from a subdirectory.

### Citation keys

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

Automatic generation requires a first author and year. `--key` overrides generation, and imported bibliography keys are preserved. A key is stable after creation: editing title, author, or year never regenerates it. Change identity explicitly with `ref rename`, which does **not** rewrite citations in project source files.

### PDFs and source availability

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

Repositories from versions that stored `.ref/refs/<key>/paper.pdf` require an
explicit migration. Preview every move, then apply it:

```bash
ref migrate-pdfs --dry-run
ref migrate-pdfs
```

Migration refuses destination collisions and never overwrites an existing file.

Refresh missing or intentionally outdated hashes safely with a preview-first
workflow (external PDF files are read, never changed):

```bash
ref hash --dry-run
ref hash
ref doctor
```

A PDF indicates only local source availability. Its presence does not establish that it is the correct publication, was read, supports a claim, or is scientifically valid.

### Author syntax

Each author supplied to `add` uses `--author "Given names, Family name"`; repeat the option to preserve multiple authors in order:

```bash
ref add paper.pdf \
  --title "Attention Is All You Need" \
  --author "Ashish, Vaswani" \
  --author "Noam, Shazeer" \
  --year 2017
```

Quote values containing spaces so the shell passes each author as one argument. `--author John,Doe` also parses, but the quoted form is clearer.

## Command reference

### Machine-readable output

Every command that produces application output accepts the global `--json` flag,
either before or after the command name:

```bash
ref list --json
ref search attention --json
ref doctor --json
ref clean --dry-run --json
```

JSON output is intended for scripts, editors, CI, and AI tools. Successful results
are written as one pretty-printed JSON document to stdout; structured command
failures are written to stderr while stdout remains empty. JSON mode is always
non-interactive, so destructive commands require `--yes`. The top-level
`schema_version` versions this machine-output API independently of the repository
format version. For example, `jq` can select matching citation keys (it is not a
dependency of `ref`):

```bash
ref search attention --json |
  jq -r '.result.matching_references[].citation_key'
```

| Command                 | Purpose                                                |
| ----------------------- | ------------------------------------------------------ |
| `ref init`              | Initialize a `.ref` repository                         |
| `ref add`               | Add a reference with a PDF, without one, from a DOI, or from a URL |
| `ref list`              | List stored references                                 |
| `ref search`            | Search bibliographic metadata                          |
| `ref last`              | Print recently added citation keys                     |
| `ref show`              | Show one exact citation key                            |
| `ref custom`            | Read and write project-specific properties              |
| `ref where`             | Print the path to a reference’s source PDF             |
| `ref open`              | Open a reference's source PDF                          |
| `ref attach`            | Attach a PDF to an existing reference                  |
| `ref hash`              | Refresh PDF SHA-256 integrity hashes                   |
| `ref edit`              | Edit YAML metadata                                     |
| `ref rename`            | Change a citation key                                  |
| `ref remove` / `ref rm` | Remove a reference and its files                       |
| `ref clean`             | Find and remove unused references                      |
| `ref migrate-pdfs`      | Migrate legacy per-reference PDFs safely                  |
| `ref import`            | Import a BibTeX/BibLaTeX bibliography                  |
| `ref export`            | Generate BibLaTeX                                      |
| `ref doctor`            | Validate repository health and completeness            |
| `ref help`              | Show top-level or command-specific help                |

Run `ref <command> --help` (or `ref help <command>`) for complete argument and option help.

### `ref init`

Initialize a reference repository in the current directory:

```bash
ref init
```

It creates `.ref/config.yaml` and `.ref/refs/`; it does not create a Git repository.

### `ref add`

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

`ref add --url https://example.org/page` checks the URL and creates an author-optional `online` scaffold; see [URL-based creation and checking](#url-based-creation-and-checking).

### `ref list`

List references as readable blocks headed by their citation keys. With no filter,
all references are listed; `--all` makes that default explicit. Sort by `key` (the
default), `year`, `author`, or `title`:

```bash
ref list
ref list --all
ref list --sort year
ref list --sort author
ref list --used
ref list --unused --no-pdf
ref list --used --pdf
ref list --pdf --json
```

`--used` detects citation keys in eligible writing files below the current
directory, using the same downward scope, token matching, and exclusions as
[`ref clean`](#ref-clean). `--unused` selects the complement. `--pdf` requires a
valid, non-empty PDF resolved through `pdf_directories`; `--no-pdf` includes missing, unreadable,
empty, or otherwise invalid PDF paths. A usage filter and PDF filter compose with
logical AND. `--used`/`--unused` and `--pdf`/`--no-pdf` are exclusive pairs, and
`--all` cannot be combined with any filter.

```text
Smith2024Attention
    Title:   Attention and Social Media
    Authors: John Smith, Jane Doe
    Year:    2024
    Type:    article
```

### `ref search`

Perform a case-insensitive substring search across citation keys, authors, titles, tags, and years. Results use deterministic relevance and citation-key ordering:

```bash
ref search <QUERY>
ref search rocchio
ref search "relevance feedback"
ref search smith --author
ref search attention --title
ref search 2024 --year
ref search eeg --tag
ref search Rocchio --key
```

Use at most one of `--key`, `--author`, `--title`, `--year`, or `--tag` per search.

### `ref last`

Print the citation key most recently added to the repository, or request more
keys in newest-first order. Output is one key per line for direct use in shell
pipelines. Legacy references without persisted creation metadata are omitted.

```bash
ref last
ref last -n 5
key=$(ref last)
```

### `ref show`

Show detailed metadata and PDF availability for one exact citation key:

```bash
ref show Rocchio1971RelevanceFeedback
```

### `ref custom`

Track review progress or other project metadata without affecting citation keys,
search, cleanup, imports or BibLaTeX export. Define optional fields in
`.ref/config.yaml` alongside the existing settings. For example, add this block.

```yaml
custom_fields:
  review-status:
    type: string
    enum: [unread, reading, reviewed]
    description: Reading progress for this source.
  evidence-score: {type: integer, minimum: 1, maximum: 5}
  included: {type: boolean}
```

A field requires a `type`. Strings preserve the supplied argument, including an
explicit empty string (`''`). Integers accept signed base-10 values in the signed
64-bit range. Booleans accept only `true` or `false`. Each field may have a
string `description` and an `enum` of distinct, correctly typed choices. A list
of choices must be nonempty and string matching is case-sensitive. Only integers
support inclusive `minimum` and `maximum` bounds, which also apply to enum members.

```bash
ref custom --list-fields
ref custom Smith2024AttentionModels review-status reviewed
ref custom Smith2024AttentionModels evidence-score 4
ref custom Smith2024AttentionModels included false
ref custom Smith2024AttentionModels cust-lab-batch 001 --lenient
ref custom Smith2024AttentionModels cust-label 'batch one' --lenient
ref custom --lenient Smith2024AttentionModels cust-note -- -draft
ref custom Smith2024AttentionModels
ref custom Smith2024AttentionModels included --json
```

Quote strings containing spaces and place `--` before an argument starting
with `-`, including a negative integer. Writes require a declaration by default.
Use `--lenient` only on writes to store an undeclared value as a string.
Declared fields always enforce their type and constraints. For example, the
first four assignments above produce these entries in the reference's `ref.yaml`.

```yaml
custom:
  cust-lab-batch: '001'
  evidence-score: 4
  included: false
  review-status: reviewed
```

Property keys must match `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`. Built-in field names
and their hyphenated equivalents, `custom` and `citation-key` are reserved.
Quote YAML keys or strings that would otherwise be interpreted as another type.
Omitting either map is equivalent to an empty map. The reference schema checks
the static shape of `custom`. The CLI applies project constraints at runtime.

- With only a citation key, `ref custom` lists properties in ascending key order,
  one `key: value` per line. Multiline strings are escaped and empty strings
  appear as `""`. Add a property key to print its raw value and one newline.
- `--list-fields` lists declared keys in ascending order with types, constraints
  and descriptions. Empty lists and successful plain writes print nothing.
- `--json` returns typed values in the standard envelope. Single reads and writes
  return `citation_key`, `property_key` and `value`. All-property reads return
  `citation_key` and `custom`. Field discovery returns `custom_fields`.
  `ref show <KEY> --json` includes `custom`, defaulting to `{}`.
- Exit status is 0 for success, 1 for invalid data or a missing reference or
  property, and 2 for invalid usage. Errors go to stderr with empty stdout.

Manual edits take effect on the next command. Run `ref doctor` after changing
definitions. Existing values keep their types and remain readable. A stored
string `'4'` under a new integer declaration is an error even without
`--strict`. Set the property again to store an integer. You can fix one field
at a time. Removing a declaration keeps the stored value and allows any valid
scalar on disk. Subsequent writes require `--lenient` or a new declaration.
To remove a value, edit the reference's `custom` map directly.

> Custom properties are project-defined. Future releases do not validate or guarantee compatibility with the meaning of your fields, their values, or scripts that depend on them. Changes to the supported custom-property format or validation rules may require updates to existing custom properties and will be described in release notes. The `cust-` prefix is permanently reserved for user-defined properties and will never be used for built-in fields.

### `ref where`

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

### `ref open`

Open the resolved source PDF in the operating system's default application:

```bash
ref open Rocchio1971RelevanceFeedback
```

The command requires an exact citation key and fails if no source PDF is attached.

### `ref attach`

Copy a non-empty PDF onto an existing reference that does not already have one:

```bash
ref attach Smith2024Attention ~/Downloads/paper.pdf
```

The canonical destination is the first configured PDF directory as `<key>.pdf`; `ref.yaml` records only that basename. The source is untouched, and an existing destination is never overwritten.

### `ref edit`

Open a reference's `ref.yaml` using `$VISUAL`, falling back to `$EDITOR`:

```bash
ref edit Rocchio1971RelevanceFeedback
```

`ref` validates the metadata after the editor exits. If validation fails, it reports an error but preserves the edited file so it can be corrected.

### `ref rename`

Change a reference's citation key and directory name:

```bash
ref rename Smith2024OldTitle Smith2024BetterTitle
```

Both keys are exact. Existing keys are never overwritten. **Rename does not rewrite `\cite{...}` commands or any other project files**; update those uses yourself.

### `ref remove`

Delete the reference metadata and its exact configured managed PDF:

```bash
ref remove Smith2024Attention
ref rm Smith2024Attention
ref remove Smith2024Attention --yes
```

The command requires confirmation. In non-interactive use, pass `--yes` explicitly.

### `ref clean`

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

### `ref import`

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

### `ref export`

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

### `ref doctor`

Check repository structure, citation keys, YAML/domain metadata, custom field definitions and values, DOI syntax and duplicates, and source PDF status:

```bash
ref doctor
ref doctor --strict
```

Diagnostics have two severities:

- **Errors** indicate invalid structure or data, including malformed metadata/DOIs and invalid or empty source PDFs. They return a non-zero status.
- **Warnings** identify usable but incomplete or suspicious records, including missing authors, years, source PDFs, and duplicate normalized DOIs. A normal run still succeeds when it has only warnings.
- **Strict mode** makes warnings return a non-zero status too, which is useful in CI and before final submission.

## Typical thesis workflow

1. Add a source and its metadata:
   ```bash
   ref add paper.pdf --title "Attention Models" --author "Jane, Smith" --year 2024
   ```
2. Find and read it later:
   ```bash
   ref search attention
   ref open Smith2024AttentionModels
   ```
3. Cite the stable key in LaTeX:
   ```latex
   \cite{Smith2024AttentionModels}
   ```
4. Generate the bibliography before compilation:
   ```bash
   ref export > references.bib
   ```
5. Check routine quality, then apply a strict final gate:
   ```bash
   ref doctor
   ref doctor --strict
   ```
6. Review stale references conservatively:
   ```bash
   ref clean --dry-run
   ref clean
   ```

## Git integration

The `.ref` directory is designed to evolve alongside writing source:

```bash
git add .ref
git commit -m "Add references for attention section"
```

Metadata diffs are readable, citation identity is visible in paths, and no hidden database must be synchronized. Whether to commit managed PDF files is a project decision; `ref` does not automatically add them to `.gitignore`.

## CI and validation

Once the `ref` binary is installed in CI, strict doctor can serve as a completeness gate:

```yaml
- name: Validate references
  run: ref doctor --strict
```

A document build may regenerate derived bibliography output first:

```bash
ref export > references.bib
```

## Design principles

The `.ref` filesystem is authoritative, repository operations favor explicit identity and data safety, and generated output is deterministic. Commands compose through stdout, stderr, and exit status. Linear scans are intentional for thesis-sized collections.

## Limitations and non-goals

`ref` manages one optional PDF per reference. It is not a GUI, cloud-sync service, background daemon, PDF reader, annotation manager, opaque database, OCR/full-text index, or claim-verification system. It does not rewrite LaTeX citation keys automatically. Import does not currently implement cross-reference inheritance or editors, and unsupported fields are ignored; unknown entry types are stored as `misc` with a warning.

## Development

Contributor architecture and safety guidance lives in [`AGENTS.md`](AGENTS.md). Run the same checks used by CI:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

Inspect the CLI locally with:

```bash
cargo run -- --help
cargo run -- <command> --help
```

### Website and online citations

Online sources use the same transparent `ref.yaml` metadata as other references. A publication `date` accepts `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`; `urldate` records access with full `YYYY-MM-DD` precision. Authors can be people (`given` and `family`) or organizations (`organization`), including a mixed ordered list.

```yaml
type: online
title: Example Documentation
authors:
  - organization: Example Organization
date: 2026-04-15
url: https://example.org/docs
urldate: 2026-09-19
```

This exports as:

```bibtex
@online{ExampleOrganization2026ExampleDocumentation,
  author  = {{Example Organization}},
  title   = {Example Documentation},
  date    = {2026-04-15},
  url     = {https://example.org/docs},
  urldate = {2026-09-19},
}
```

`url`, `date`, `urldate`, and YAML `notes` map to BibLaTeX `url`, `date`, `urldate`, and `note`. Legacy `year` remains supported and exports as `year`; if both `year` and `date` are present, `date` is the canonical publication date and only it is exported. Import recognizes `@online`, `@electronic`, and `@www`. A fully braced author such as `{{YouTube}}` is reliably imported as an organization; unprotected multiword names remain personal names because their corporate intent is ambiguous.

### Complete `ref.yaml` field reference

The machine-readable companion is [`schema/ref.schema.json`](schema/ref.schema.json), using JSON Schema draft 2020-12. Unknown fields are rejected. `type`, `title`, and `authors` are required; all other fields are optional.

| Field | YAML type | Rules / allowed values | Example | BibLaTeX |
|---|---|---|---|---|
| `type` | string, required | `article`, `book`, `mvbook`, `inbook`, `bookinbook`, `suppbook`, `booklet`, `collection`, `mvcollection`, `incollection`, `suppcollection`, `dataset`, `manual`, `misc`, `online`, `patent`, `periodical`, `suppperiodical`, `proceedings`, `mvproceedings`, `inproceedings`, `reference`, `mvreference`, `inreference`, `report`, `set`, `software`, `thesis`, `unpublished`, `xdata` | `online` | entry type |
| `title` | string, required | non-empty | `Example page` | `title` |
| `authors` | array, required | ordered people (`given` + non-empty `family`) and/or organizations (`organization`); may be empty | `[{organization: Example Org}]` | `author` |
| `year` | integer | 1000–3000 | `2026` | `year` (omitted when `date` exists) |
| `date` | string or integer | real `YYYY`, `YYYY-MM`, or `YYYY-MM-DD` date | `2024-10-03` | `date` |
| `container_title` | string | optional containing work | `Example Journal` | `journaltitle`/`booktitle` |
| `publisher` | string | optional | `Example Press` | `publisher` |
| `volume` | string | optional | `12` | `volume` |
| `issue` | string | optional | `3` | `number` |
| `pages` | string | optional | `10-20` | `pages` |
| `doi` | string | DOI syntax is checked by `doctor` | `10.1234/example` | `doi` |
| `url` | string | absolute HTTP(S) URL for URL creation | `https://example.org/page` | `url` |
| `urldate` | string | real full `YYYY-MM-DD` access date | `2026-09-19` | `urldate` |
| `tags` | string array | defaults to empty | `[methods]` | `keywords` |
| `notes` | string | optional, multiline allowed | `Useful overview` | `note` |
| `custom` | map | [Project properties](#ref-custom) with string, integer or boolean values | `{included: false}` | — |
| `added_at` | string | application-managed UTC creation timestamp | `2026-09-19T12:00:00Z` | — |
| `pdf_filename` | string | application-managed attachment name/path | `Example2026.pdf` | — |
| `pdf_sha256` | string | 64 lowercase hex characters; requires `pdf_filename` | `0123…` | — |

### URL-based creation and checking

`ref add --url https://example.org/page` creates an `online`, no-PDF scaffold. It first validates the URL and checks it with a bounded 10-second request, follows up to five redirects, prefers `HEAD`, and confirms any `HEAD` client error with a minimal `GET` because some servers return misleading statuses for `HEAD`. A final 2xx is reachable; a GET-confirmed 4xx, 5xx, timeout, and connection/DNS/TLS failures abort without creating files. Explicit `--title`, `--author`, `--year`, `--key`, tags, container title, and publisher override or augment the scaffold. PDF, DOI, `--no-pdf`, and a non-`online` type conflict with URL mode.

Authors are validly empty. Ordinary authorless adds need an explicit `--key`; URL adds instead generate a deterministic key from the host, current UTC year, and `Online`, without inventing a person or organization. The placeholder title (`[Edit title for …]`) explicitly asks for editing, and `urldate` is set to the successful UTC access date.

`ref doctor` checks stored URLs by default. Reachable and redirected results are informational; client/server errors, timeouts, and connection/DNS/TLS failures are warnings (and therefore fail `--strict`). Use `ref doctor --no-network` to retain all local integrity checks while making no URL requests.
