# ref

`ref` is a command-line reference manager for scientific writing. It stores each reference as a readable YAML file with one optional PDF in your project's `.ref` directory. Review metadata changes in Git and generate BibLaTeX when you build your paper.

## Installation

Install with Homebrew:

```bash
brew install david-fruehwirth/ref/ref
```

As a fallback, install stable Rust, clone this repository, and install the binary from the checkout:

```bash
cargo install --path .
```

## Quick start

From your writing project, add a reference without a PDF and export it for LaTeX:

```bash
ref init
ref add --no-pdf --title "Relevance Feedback in Information Retrieval" \
  --author "Joseph J., Rocchio" --year 1971
ref search rocchio
ref export --output references.bib
```

Use `\addbibresource{references.bib}` in your LaTeX preamble and cite the paper with `\cite{Rocchio1971RelevanceFeedback}`. Edit the reference in `.ref`, not the generated bibliography.

Already have a bibliography? After `ref init`, run `ref import existing.bib` to keep your citation keys.

## Documentation

- [Command manual](docs/manual/README.md) — examples for every command, or run `ref help add` in your terminal.
- [Adding papers](docs/manual/add.md) and [citing websites](docs/manual/online.md)
- [Thesis workflow, Git and CI](docs/manual/workflow.md)
- [Repository layout](docs/manual/repository.md) and [metadata fields](docs/manual/metadata.md)
- [Contributing](CONTRIBUTION.md)
