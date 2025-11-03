# Release Process

1. Bump `Cargo.toml` version and record changes in `CHANGELOG.md`.
2. Fast-forward merge the release PR into `main` so the PR head SHA matches the release tag commit.
3. Confirm `cd/crates-publish` succeeds before publishing the GitHub Release.
