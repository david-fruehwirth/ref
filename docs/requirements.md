# Requirements

This document is the central specification of observable behavior for `ref`.
Requirement identifiers are permanent: add new identifiers rather than reusing or
renumbering existing ones. Comments on the test suite identify executable evidence
for these requirements; a requirement without such a comment records a known test
coverage gap.

## Repository

### REQ-001: Repository initialization

`ref init` shall create a repository with a versioned `.ref/config.yaml` file and a
`.ref/refs` directory, and shall refuse to initialize an existing repository.

### REQ-002: Repository discovery

Commands shall discover a repository by walking upward from the invocation
directory, selecting the nearest repository when repositories are nested.

### REQ-003: Missing repository

Repository-dependent commands shall fail when no `.ref` repository can be
discovered.

### REQ-004: Filesystem authority

The application shall read reference metadata from
`.ref/refs/<key>/ref.yaml` on each operation, observe valid manual edits, and derive
the citation key from the reference directory name.

### REQ-005: Safe citation keys

Citation keys shall be non-empty portable path components and shall reject path
traversal, separators, and whitespace.

### REQ-006: Reference key uniqueness

Each reference in a `.ref` repository shall have a unique citation key; creation
and import shall not overwrite an existing reference.

### REQ-007: Atomic reference creation

A failed reference creation or PDF copy shall leave neither a final reference nor
a staging directory that appears to be a valid reference.

### REQ-080: PDF directory configuration

`.ref/config.yaml` shall use the ordered `pdf_directories` list to configure PDF
storage. An absent field defaults to the single relative directory `source`.
Relative entries resolve from `.ref`, absolute entries are used directly, and at
least one entry is required.

### REQ-081: Lazy PDF directory

Initialization shall record the default without creating the PDF directory. A PDF
write shall create a missing configured directory, while a configured path that
exists but is not a directory shall fail with an actionable diagnostic.

### REQ-082: External PDF directories

PDF lookup shall check each configured directory in list order for a relative
`pdf_filename`, then fall back to that filename relative to `.ref`. An absolute
`pdf_filename` shall bypass configured directories and be checked directly. The
first readable, non-empty regular file wins. `where`, `open`, `doctor`, `show`, `list
--pdf`, and `list --no-pdf` shall all use this shared resolution.

### REQ-091: PDF hashing configuration

`pdf_hashing` shall be a YAML boolean, default to enabled when absent, and be
written as `true` by initialization. When false, PDF-managing commands shall not
compute hashes, doctor shall produce no hash findings, and existing hashes shall
be retained unchanged. Invalid non-boolean values shall fail configuration loading.

### REQ-092: PDF hash metadata

`pdf_sha256` shall be optional metadata containing exactly 64 lowercase
hexadecimal SHA-256 characters. It is invalid without `pdf_filename`. References
without PDFs shall omit it, while older PDF references without it remain readable.
Hashing shall stream through the resolved file without modifying it.

### REQ-093: Hash generation and refresh

When hashing is enabled, add, attach, and applied legacy PDF migration shall store
the PDF hash; supported replacement shall refresh it. `ref hash` shall use normal
PDF resolution to refresh every available PDF, clearly report unavailable PDFs,
and modify metadata only. `--dry-run` shall report metadata that would change
without writing it. The command shall fail when hashing is disabled.

### REQ-094: Hash integrity diagnostics

With hashing enabled, doctor shall accept a matching hash, report an actionable
error for a mismatch, and report an actionable warning for an available PDF with
no hash. It shall not write metadata. Existing missing/invalid PDF diagnostics
take precedence when the resolved artifact is unavailable.

### REQ-095: Hash command output

`ref hash` and its dry run shall use the central human/JSON output architecture.
JSON shall identify dry-run state and updated and skipped citation keys in the
versioned success envelope; disabled hashing shall use the failure envelope.

## Reference metadata

### REQ-008: Human-readable metadata

Reference metadata, including Unicode and optional bibliographic fields, shall be
stored in human-readable YAML and shall round-trip without loss.

### REQ-009: Valid reference types

Stored metadata shall accept defined reference types and reject unknown type names.

### REQ-010: Structured authors

Authors shall retain structured given and family names in source order, and public
summaries shall handle zero, one, and multiple authors consistently.

### REQ-011: DOI normalization and validation

The application shall normalize common DOI URL and prefix forms to a canonical DOI
and shall reject malformed DOI values.

### REQ-012: Generated citation keys

Default citation keys shall be generated deterministically from the normalized
first-author family name, year, and selected title words, with uppercase
alphabetic suffixes used to resolve collisions.

### REQ-013: Explicit citation keys

Automatic key generation shall require an author and year, while a valid explicit
key shall remain usable when either value is absent.


### REQ-096: Online references
Metadata shall accept the existing `online` type and export it as `@online`.

### REQ-097: Publication date
The optional `date` shall be a real calendar date in `YYYY`, `YYYY-MM`, or `YYYY-MM-DD` form; malformed and impossible dates shall be rejected.

### REQ-098: Existing year compatibility
Existing numeric `year` metadata remains valid. Export emits `year` when no `date` exists; when both exist, `date` is canonical and export omits `year` to avoid conflicting publication dates.

### REQ-099: Access date
The optional `urldate` shall be a real calendar date with full `YYYY-MM-DD` precision.

### REQ-100: URL export
A stored `url` shall be emitted as the BibLaTeX `url` field.

### REQ-101: URL date export
A stored `urldate` shall be emitted as the BibLaTeX `urldate` field.

### REQ-102: Corporate authors
An author represented by `organization` shall be emitted as a brace-protected BibLaTeX corporate author.

### REQ-103: Mixed author types
Personal and corporate authors may coexist and their source order shall be preserved.

### REQ-104: Author validation
A person requires a non-empty family name, an organization requires a non-empty name, and one author entry may not contain both representations.

### REQ-105: BibLaTeX import
`@online`, plus the `@electronic` and `@www` aliases, shall import as `online`.

### REQ-106: Date import
Import shall preserve a supported `date` at its original precision rather than reducing it to `year`.

### REQ-107: URL date import
Import shall map BibLaTeX `urldate` to YAML `urldate`.

### REQ-108: Corporate-author import
An individually fully braced BibLaTeX name (for example `{{YouTube}}`) shall import as an organization. This purpose-built parser does not infer corporate identity from unprotected multiword names.

### REQ-109: Round-trip preservation
Supported online type, title, author, date, year, URL, and URL-access-date semantics shall survive BibLaTeX-to-YAML-to-BibLaTeX conversion.

### REQ-110: Notes export
YAML `notes` shall export as BibLaTeX `note`; import of `note` remains supported.

### REQ-111: Existing data compatibility
Repositories without web fields shall deserialize without migration.

### REQ-112: Unknown YAML fields
Strict metadata deserialization shall continue to reject unknown fields.

### REQ-113: Deterministic export
New web fields shall use the existing stable ordering, escaping, and alignment rules.



### REQ-118: Machine-readable metadata schema
`schema/ref.schema.json` shall use JSON Schema draft 2020-12, reject unsupported fields, cover persisted operational fields and all accepted reference/author/date shapes, and be tested against the Rust model's required fields and reference types.

## Add and attach

### REQ-014: Exclusive add sources

An add operation shall accept exactly one of a PDF, `--no-pdf`, or DOI lookup and
shall reject competing source modes.


### REQ-114: URL-based add
`ref add --url URL` shall validate an absolute HTTP(S) URL, verify reachability before mutation, and create an author-optional `online` reference without a PDF with an access date. Explicit metadata wins; a non-online `--type`, PDF, DOI, or `--no-pdf` conflicts with this source mode.

### REQ-115: Authorless URL citation keys
URL adds without enough author/year metadata for the normal key algorithm shall use a deterministic host, current UTC year, and `Online` key; no author is invented. Other authorless adds require `--key`.

### REQ-116: URL reachability policy
One shared checker shall follow at most five redirects, use a ten-second bounded request, accept final 2xx responses, report 4xx and 5xx separately, distinguish timeout from connection/DNS/TLS failure, and confirm any HEAD 4xx with a minimal GET because servers may return a misleading client error for HEAD.

### REQ-015: PDF copying

Adding a PDF shall copy it to the first configured PDF directory as
`<citation-key>.pdf` without modifying the source file.

### REQ-083: PDF metadata

Newly added or attached PDFs shall store `pdf_filename: <citation-key>.pdf` and,
subject to REQ-091, `pdf_sha256`. A reference without a PDF shall omit both fields.
Existing `pdf_filename` metadata may contain a plain filename, relative path, or
absolute path.

### REQ-084: Configured PDF persistence

Add, attach, and migration shall create the first configured directory when
needed, copy to the key-derived filename, and never overwrite an existing
destination.

### REQ-085: Missing and invalid PDF storage

A missing, unreadable, empty, or non-file resolved PDF shall not count as present.
A configured directory that exists but is not a directory shall prevent PDF-aware
repository operation with an actionable error.

### REQ-016: References without PDFs

The application shall allow a reference to be added without a PDF when requested
and shall persist supplied valid metadata.

### REQ-017: DOI add

Adding from a DOI shall resolve CSL JSON metadata through the configured provider
and shall use the ordinary validated no-PDF persistence path.

### REQ-018: Failed add safety

Invalid input, failed DOI retrieval, a missing PDF, or a duplicate key shall cause
add to fail without leaving partial reference state.

### REQ-019: Attachment safety

`ref attach` shall copy a PDF to an existing reference, refuse missing references
and existing attachments, and resolve the missing-source warning after success.

### REQ-020: Interactive year resolution

Interactive add shall not prompt for a publication year when a year was supplied.

## List, search, and show

### REQ-021: Listing

`ref list` shall report stored references through the common output interface.
With no filter it shall list every reference; `--all` shall explicitly select the
same set.

### REQ-076: List usage filters

`ref list --used` shall include references whose citation keys occur in eligible
text files below the invocation directory, and `--unused` shall include the
complement. Detection, token boundaries, downward scope, ignored paths, supported
files, and incomplete-scan safety shall be identical to `ref clean`.

### REQ-077: List source-PDF filters

`ref list --pdf` shall include only references whose configured PDF path is a
readable, non-empty regular file according to the repository source-proof check.
`--no-pdf` shall include its complement, including missing, unreadable, empty, and
non-file canonical paths.

### REQ-078: List filter composition and conflicts

One usage filter and one PDF filter may be combined, with logical AND semantics.
`--used` and `--unused` are mutually exclusive; `--pdf` and `--no-pdf` are
mutually exclusive; and `--all` cannot be combined with another filter. Invalid
combinations shall fail during argument parsing with an actionable diagnostic.

### REQ-079: Filtered list presentation

Filtering shall not change the established human reference-summary format or the
versioned list JSON schema. JSON shall contain no ANSI formatting. Empty human
results shall produce no reference blocks, and empty JSON results shall contain a
zero `reference_count` and an empty `references` array.

### REQ-022: Searching

`ref search` shall find matching stored bibliographic metadata and report results
through the common output interface.

### REQ-023: Exact show

`ref show` shall display the reference identified by an exact citation key,
including whether a PDF is present, and shall fail for a missing key.

## Open and edit

### REQ-119: Source PDF location

`ref where <KEY>` shall resolve an exact citation key using the same source PDF
rules as `ref open`, without launching a viewer or changing the repository.
It shall return 0 and print only the path and one newline. The default and
`--absolute` shall use an absolute path. `--relative` shall resolve from the
caller's working directory. JSON success shall include `citation_key` and
`source_pdf_path` in the standard result envelope.

### REQ-120: Source PDF location failures

Invalid or unknown keys, unavailable PDFs and paths that cannot be represented
in the requested form as one UTF-8 line shall return 1. Invalid usage, including
combining `--relative` and `--absolute`, shall return 2. In human mode failures
shall leave stdout empty and report the error on stderr.

### REQ-024: Opening source PDFs

`ref open` shall ask the platform opener to open the canonical PDF of the exact
requested reference.

### REQ-025: Open preconditions

`ref open` shall not invoke a platform opener when the reference or its PDF is
missing, and shall report opener failures.

### REQ-026: Editor selection

`ref edit` shall open the exact reference metadata with `$VISUAL` in preference to
`$EDITOR`, without mutating process-global environment state.

### REQ-027: Edit safety

`ref edit` shall require a configured editor and shall preserve a user's edited
file while reporting metadata that is invalid after the editor exits.

## Rename and remove

### REQ-028: Exact mutation identity

Rename and removal shall require valid, exact citation keys and shall reject
missing sources and unsafe destination collisions.

### REQ-029: Rename preservation

Rename shall move a managed PDF to `<new-citation-key>.pdf`, update
`pdf_filename`, and refuse destination collisions without overwriting files.

### REQ-086: Configured PDF rename safety

PDF rename and metadata update shall apply only to a PDF resolved through a
configured directory and attempt to restore the original reference and PDF when
a later rename step fails. Direct relative and absolute fallback PDFs are external
and shall not be renamed.

### REQ-087: Configured PDF removal safety

Removal shall delete only a PDF resolved through a configured directory, then
remove the reference directory. Direct relative and absolute fallback PDFs are
external and shall not be deleted.

### REQ-088: Explicit legacy migration

Repositories containing `.ref/refs/<key>/paper.pdf` without `pdf_filename` shall
fail normal loading with instructions to run `ref migrate-pdfs`. The migration
shall move each legacy PDF to configured storage as `<key>.pdf` and update YAML.

### REQ-089: Migration preview and failure safety

`ref migrate-pdfs --dry-run` shall report a deterministic plan without creating,
moving, or editing files. Migration shall preflight destination collisions, never
overwrite an existing destination, and restore the old PDF if its metadata update
fails; a failed move shall never delete its source.

### REQ-090: Repository compatibility

Repositories whose configuration omits `pdf_directories` remain readable using
the `source` default. Legacy per-reference PDFs require explicit migration and are
never silently reinterpreted.

### REQ-030: Confirmed removal

Removal shall delete the complete exact reference only after explicit confirmation
or `--yes`; declining confirmation shall preserve it.

## Clean

### REQ-031: Conservative usage matching

Clean shall treat citation keys as used only at token identity boundaries and
shall preserve any reference with such a textual occurrence.

### REQ-032: Clean scan exclusions

Clean shall exclude derived bibliographies, `.ref`, `.git`, PDFs, binary files,
and files covered by supported Git ignore rules from citation usage discovery.

### REQ-033: Downward clean scope

Clean shall scan downward from the invocation directory and shall never search its
parents or siblings, even when the repository was discovered above it.

### REQ-034: Optional clean paths

Explicit clean paths shall form a union of narrower scopes and shall be rejected
if they escape the invocation directory.

### REQ-035: Clean execution modes

`--dry-run` shall take precedence over `--yes`; destructive clean shall remove
only unused references and shall support confirmation or cancellation.

### REQ-036: Empty clean scope

Clean shall prominently report when its scope contains no eligible text files.

## Import

### REQ-037: Bibliographic field import

Import shall preserve citation keys and convert supported common fields, structured
authors, Unicode, keywords, notes, DOI values, page ranges, and preferred container
titles into reference metadata.

### REQ-038: Import without attachments

Imported bibliography entries shall create references without PDFs and shall
ignore source attachment fields.

### REQ-039: Import dates

Import shall derive a publication year from a valid bibliography `date` field when
an explicit year is absent.

### REQ-040: Parse-before-mutation

A malformed bibliography shall fail with line and column context before any
reference is imported.

### REQ-041: Best-effort entry import

After successful file parsing, invalid entries and conflicts shall be diagnosed
per entry, valid later entries shall still be imported, and an incomplete import
shall return non-success.

### REQ-042: Import collision safety

Import shall neither overwrite an existing citation key nor silently rename a
conflicting or duplicated source key.

### REQ-043: Import and export CLI status

The import CLI shall summarize successful imports and advertise partial failure;
successfully imported references shall be immediately available to show, search,
and export.

## BibTeX and BibLaTeX entry types

### REQ-044: Supported standard entry types

Import shall recognize the supported standard BibLaTeX/Biber entry types:
`article`, `book`, `mvbook`, `inbook`, `bookinbook`, `suppbook`, `booklet`,
`collection`, `mvcollection`, `incollection`, `suppcollection`, `dataset`,
`manual`, `misc`, `online`, `patent`, `periodical`, `suppperiodical`,
`proceedings`, `mvproceedings`, `inproceedings`, `reference`, `mvreference`,
`inreference`, `report`, `set`, `software`, `thesis`, `unpublished`, and `xdata`.

### REQ-045: Entry-type alias normalization

Import shall normalize `conference` to `inproceedings`; `electronic` and `www` to
`online`; `mastersthesis` and `phdthesis` to `thesis`; and `techreport` to
`report`.

### REQ-046: Case-insensitive entry types

BibTeX and BibLaTeX entry-type matching, including alias matching, shall be
case-insensitive.

### REQ-047: Unknown entry types

An unknown but syntactically valid bibliography entry type shall be imported as
`misc` with a warning that identifies the unsupported source type.

### REQ-048: Comment entries

`@comment` entries shall be ignored, including when the directive uses different
letter casing, and shall not create references or warnings.

### REQ-049: BibTeX strings and bracing

The bibliography parser shall expand defined string macros and preserve the text
of balanced nested braces while converting supported fields.

## Export

### REQ-050: Deterministic BibLaTeX export

BibLaTeX export shall be deterministic and ordered by citation key.

### REQ-051: BibLaTeX rendering

Export shall preserve citation keys and Unicode, correctly render structured
authors and supported fields, and escape BibLaTeX-sensitive text.

### REQ-052: Page rendering

Export shall normalize numeric page ranges for BibLaTeX while preserving
non-numeric page text rather than blindly rewriting it.

## Doctor

### REQ-053: Source-proof diagnostics

Doctor shall warn when a reference has no PDF and shall report an empty or
non-file configured PDF path as an error.

### REQ-054: Structural and metadata diagnostics

Doctor shall diagnose invalid repository layout, invalid citation-key directories,
missing or malformed YAML, and invalid domain metadata.

### REQ-055: DOI diagnostics

Doctor shall distinguish malformed DOI values from duplicate normalized DOI values.


### REQ-117: URL diagnostics and offline operation
By default doctor shall check every stored URL through the shared reachability checker, report reachable and redirected URLs informationally, and report HTTP/network failures as warnings. `--no-network` shall skip every URL request without skipping local validation; strict mode makes URL warnings fail.

### REQ-056: Doctor policy and status

Doctor shall return success for a healthy repository, distinguish warnings from
errors in its counts and exit status, and make warnings fail under `--strict`.

## DOI metadata

### REQ-057: CSL conversion

DOI lookup shall convert complete CSL article metadata, structured contributors,
and valid issued dates into the reference metadata model.

### REQ-058: CSL type mapping

CSL conversion shall map supported publication types and use the documented
fallback for unknown CSL types.

### REQ-059: Invalid CSL responses

DOI lookup shall reject responses missing required bibliographic fields or
containing malformed publication dates.

### REQ-060: DOI request format

The DOI provider shall request CSL JSON and parse a successful CSL JSON response.

### REQ-061: DOI failure categories

DOI lookup shall expose distinguishable not-found, rate-limit, server, malformed
response, and transport/retrieval failures.

### REQ-062: DOI timeout

DOI lookup shall apply its configured timeout and report timeout as a retrieval
failure.

### REQ-063: DOI redirects

DOI lookup shall follow HTTP redirects to a successful metadata response.

## CLI and output behavior

### REQ-064: Stable command help

Top-level help, version output, and core subcommand help shall expose the supported
command surface, options, and relevant safety semantics.

### REQ-065: End-to-end command composition

Initialization, add, list, search, show, rename, remove, import, and export shall
compose through their documented CLI workflows without hidden state.

### REQ-066: Output and exit conventions

Normal results shall be written to stdout, diagnostics to stderr, and command
failures or partial failures shall return a non-zero status.

### REQ-067: JSON envelope

JSON list and search results shall use the common versioned success envelope;
structured failures shall be written only to stderr with an error code and
relevant context.

### REQ-068: Non-interactive JSON removal

JSON-mode removal shall require explicit `--yes` confirmation rather than prompt.

## Recently added references

### REQ-069: Persisted reference creation time

Every successfully created reference shall store an unambiguous UTC `added_at`
timestamp in its versioned `ref.yaml` state through the shared repository creation
path. Existing references without this property shall remain valid, and rename or
other non-creation operations shall preserve it.

### REQ-070: Recently added query

`ref last` shall return up to the requested positive number of references having
persisted creation metadata, ordered by `added_at` descending and citation key
ascending for ties. It shall exclude legacy references without `added_at`, and an
empty result shall succeed silently.

### REQ-071: Plain last output

Human-readable `ref last` output shall contain exactly one citation key per line,
without headers, labels, timestamps, or explanatory text.

### REQ-072: Structured last output

JSON `ref last` output shall use the common versioned success envelope and expose
the selected references as objects containing `citation_key`, without exposing
their creation timestamps.

### REQ-073: Human reference summaries

Human-readable `ref list` and `ref search` results shall use one shared reference
summary representation. Each reference shall be a separate block headed by its
citation key, followed by indented, consistently aligned labels for its title,
authors when present, publication year when present, and reference type. Blocks
shall be separated by one blank line and shall not use a column-oriented table or
depend on terminal-width calculations. Unicode values shall be preserved.

### REQ-074: Summary color and redirection

The shared human reference summary may style citation keys and labels when stdout
is an interactive terminal and color is enabled. It shall emit no terminal control
sequences when stdout is redirected or piped, or when `NO_COLOR` is present, so
plain results remain suitable for stdout redirection.

### REQ-075: Human and JSON presentation separation

Human reference-summary formatting and color shall not alter list or search JSON
output, which shall continue to use the existing schema, fields, values, and
versioned envelope without terminal control sequences.

## Custom properties

### REQ-121: Repository and identity

`ref custom` shall discover the nearest repository, use exact validated citation
keys and read the current files on every invocation, including manual edits.

### REQ-122: Field declarations

`.ref/config.yaml` may contain a `custom_fields` map. Each field shall require
`type` (string, integer or boolean) and may specify a string `description` and a
nonempty `enum` of distinct values matching that type. Integer fields alone may
have inclusive `minimum` and `maximum` bounds. The minimum cannot exceed the
maximum and all enum members shall meet the bounds. Unknown attributes, invalid
types and inconsistent constraints shall prevent schema discovery and writes.
Diagnostics shall identify the configuration file, field and reason. Duplicate
YAML keys in configuration or metadata shall be detected before overwriting values.

### REQ-123: Storage and names

Properties shall be stored only under `custom` in a reference's `ref.yaml`.
Declaration, storage and CLI keys shall match `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`
case-sensitively and exclude built-in field names, their hyphenated equivalents,
`custom` and `citation-key`. The `cust-` prefix shall permanently belong to
user-defined properties, including declared ones.

### REQ-124: Declared writes

`ref custom <KEY> <PROPERTY> <VALUE>` shall require a declaration, parse and
validate the supplied argument before writing, and succeed silently in plain mode.
Strings shall preserve whitespace and explicit empty arguments, subject to exact
case-sensitive enum matching. Integers shall accept signed 64-bit decimal input
and booleans shall accept only `true` or `false`. Undeclared fields shall prompt
guidance to declare the field or use `--lenient`.

### REQ-125: Lenient writes

Only writes shall accept `--lenient`. This flag shall permit an undeclared key's
argument to be stored as a string while retaining name validation and enforcing
all constraints on declared fields.

### REQ-126: Inspection

`ref custom <KEY>` shall list stored properties in ascending key order as
`key: value` lines, escaping multiline strings and displaying empty strings as
`""`. Adding a property key shall print the actual stored value and one newline
even if a declaration changed or was removed. Boolean text shall be lowercase.
`ref custom --list-fields` shall list definitions by ascending key with types,
descriptions and constraints. Empty maps shall produce no plain output.
Missing references and missing properties shall fail.

### REQ-127: Structured output and status

`ref custom` shall use the standard JSON envelopes. Single reads and writes
shall return `citation_key`, `property_key` and typed `value`. Reference-wide
reads shall return `citation_key` and `custom`. Field discovery shall return
`custom_fields` keyed by property. `ref show --json` shall include the typed
`custom` object, defaulting to `{}`. Custom commands shall exit 0 on success,
1 for data or lookup errors and 2 for usage errors. Failures shall use stderr
and leave stdout empty.

### REQ-128: Repository validation

`ref doctor` shall report malformed maps and definitions, forbidden names,
unsupported YAML types and values violating current definitions as errors
without requiring `--strict`. Diagnostics shall identify the file, property,
expected type or constraint and applicable citation key. Valid undeclared scalar
values shall remain valid after a declaration is removed.

### REQ-129: Safe updates

A write shall validate the target property independently of unrelated declaration
violations. It shall update only the selected reference's metadata atomically,
preserve all other data and attachments, and avoid rewriting identical values.
Concurrent updates shall both survive or one shall explicitly fail. Validation
or write failures shall leave previous metadata intact.

### REQ-130: Compatibility and isolation

Missing maps shall behave as empty maps without migration. Unknown root metadata
fields shall remain invalid. Metadata rewrites shall preserve custom values.
Custom properties shall not affect citation keys, reference search, cleanup,
BibLaTeX export or existing bibliography imports.

### REQ-131: Documentation and schema

The README and `ref custom --help` shall document scalar types, declarations,
lenient writes, reads, statuses and the compatibility notice covering project
semantics, future format changes, release notes and the permanent `cust-`
reservation. `schema/ref.schema.json` shall describe the static map shape.
Project-specific constraints shall be enforced at runtime.
