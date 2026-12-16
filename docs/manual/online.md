# Website and online citations

## URL-based creation and checking

`ref add --url https://example.org/page` creates an `online`, no-PDF scaffold. It first validates the URL and checks it with a bounded 10-second request, follows up to five redirects, prefers `HEAD`, and confirms any `HEAD` client error with a minimal `GET` because some servers return misleading statuses for `HEAD`. A final 2xx is reachable; a GET-confirmed 4xx, 5xx, timeout, and connection/DNS/TLS failures abort without creating files. Explicit `--title`, `--author`, `--year`, `--key`, tags, container title, and publisher override or augment the scaffold. PDF, DOI, `--no-pdf`, and a non-`online` type conflict with URL mode.

Authors are validly empty. Ordinary authorless adds need an explicit `--key`; URL adds instead generate a deterministic key from the host, current UTC year, and `Online`, without inventing a person or organization. The placeholder title (`[Edit title for …]`) explicitly asks for editing, and `urldate` is set to the successful UTC access date.

## Publication and access dates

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

## Checking stored URLs

`ref doctor` checks stored URLs by default. Reachable and redirected results are informational; client/server errors, timeouts, and connection/DNS/TLS failures are warnings (and therefore fail `--strict`). Use `ref doctor --no-network` to retain all local integrity checks while making no URL requests.

[Back to the manual](README.md)
