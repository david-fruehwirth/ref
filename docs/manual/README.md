# `ref` manual

[Quick start](../../README.md#quick-start) · [Thesis workflow, Git and CI](workflow.md)

## Commands

Run `ref <command> --help` (or `ref help <command>`) for complete argument and option help.

| Command | Purpose |
| --- | --- |
| [`ref init`](init.md) | Initialize a `.ref` repository |
| [`ref add`](add.md) | Add a reference with a PDF, without one, from a DOI, or from a URL |
| [`ref list`](list.md) | List stored references |
| [`ref search`](search.md) | Search bibliographic metadata |
| [`ref last`](last.md) | Print recently added citation keys |
| [`ref show`](show.md) | Show one exact citation key |
| [`ref where`](where.md) | Print the path to a reference’s source PDF |
| [`ref open`](open.md) | Open a reference's source PDF |
| [`ref attach`](attach.md) | Attach a PDF to an existing reference |
| [`ref hash`](hash.md) | Refresh PDF SHA-256 integrity hashes |
| [`ref edit`](edit.md) | Edit YAML metadata |
| [`ref rename`](rename.md) | Change a citation key |
| [`ref remove` / `ref rm`](remove.md) | Remove a reference and its files |
| [`ref clean`](clean.md) | Find and remove unused references |
| [`ref migrate-pdfs`](migrate-pdfs.md) | Migrate legacy per-reference PDFs safely |
| [`ref import`](import.md) | Import a BibTeX/BibLaTeX bibliography |
| [`ref export`](export.md) | Generate BibLaTeX |
| [`ref doctor`](doctor.md) | Validate repository health and completeness |
| [`ref help`](help.md) | Show top-level or command-specific help |

## Guides

- [Repository layout, citation keys and PDF storage](repository.md)
- [Website and online citations](online.md)
- [`ref.yaml` field reference](metadata.md)
- [Machine-readable output with `--json`](json.md)
