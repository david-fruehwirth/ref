# `ref edit`

Open a reference's `ref.yaml` using `$VISUAL`, falling back to `$EDITOR`:

```bash
ref edit Rocchio1971RelevanceFeedback
```

`ref` validates the metadata after the editor exits. If validation fails, it reports an error but preserves the edited file so it can be corrected.

See the [metadata field reference](metadata.md).

[Back to the manual](README.md)
