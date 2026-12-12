# `ref migrate-pdfs`

Repositories from versions that stored `.ref/refs/<key>/paper.pdf` require an
explicit migration. Preview every move, then apply it:

```bash
ref migrate-pdfs --dry-run
ref migrate-pdfs
```

Migration refuses destination collisions and never overwrites an existing file.

[Back to the manual](README.md)
