# Cutting a release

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

Each release archive includes `LICENSE` and `THIRD-PARTY-NOTICES.txt`.
CI and the release workflow generate the notices from `Cargo.lock` for the
supported macOS and Linux targets. The Homebrew formula installs both files
in the package's shared data directory.
