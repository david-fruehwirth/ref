# Writing a thesis with `ref`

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

[Back to the manual](README.md)
