# Publishing ekoDB Client Packages

This directory contains scripts to publish ekoDB client packages to their
respective package registries.

## Prerequisites

### All Languages

- Ensure all tests pass: `make test-ci`
- Update version numbers in package manifests
- Update CHANGELOG.md with release notes

### What is checked before publishing

Validation failures stop the selected publisher before its upload confirmation.
TypeScript requires a successful `npm test`; a missing test script also fails.
Python requires a compatible local wheel, a successful installation in a fresh
temporary environment, and a successful `ekodb_client` import. That environment
is removed on success or failure. The combined publisher reports a selected
package's validation failure as a failed publication; it can still complete
other selected packages, so a combined run is not an atomic release.

Before anything is built or published, `publish-all.sh` and the Rust, Python and
TypeScript scripts check the tools and credentials of each registry selected
(`publish-preflight.sh`). At a terminal a missing login is asked for:
`npm login`, `cargo login`, or the PyPI token, which is kept for that run only.
Without a terminal the script stops and says what to run. Maven Central has no
login command, so missing Sonatype credentials stop the run. When
`publish-all.sh` is missing anything, it publishes nothing.

npm's login is verified. A crates.io or PyPI token is only checked to be
present; an expired one fails at the upload.

The Python publish also needs Docker for the Linux wheel: it is started where
that can be done, and without it nothing is published. `make deploy-client-py`
and `make deploy-all` run the same script.

### Rust (crates.io)

- Install Rust: https://rustup.rs/
- Login to crates.io: `cargo login`
- Get API token from: https://crates.io/settings/tokens

### Go (GitHub/pkg.go.dev)

- Git repository initialized
- Remote set to: `git@github.com:ekoDB/ekodb-client-go.git`
- **Note:** Go client should be in a separate public repository

### Python (PyPI)

- The script installs `maturin` and `twine` into the repository's `.venv`
- Create PyPI API token: https://pypi.org/manage/account/token/
- Set token: `export MATURIN_PYPI_TOKEN=pypi-...`
- Or create `~/.pypirc`:
  ```ini
  [pypi]
  username = __token__
  password = pypi-...
  ```
- Maturin builds the wheels and twine uploads them

### TypeScript (npm)

- Install Node.js: https://nodejs.org/
- Login to npm: `npm login`
- For scoped packages (@ekodb/ekodb-client), ensure you have access

## Quick Start

### Publish All Packages

```bash
./scripts/publish-all.sh --all
```

### Publish Individual Packages

```bash
# Rust only
./scripts/publish-all.sh --rust

# Python only
./scripts/publish-all.sh --python

# TypeScript only
./scripts/publish-all.sh --typescript

# Go only
./scripts/publish-all.sh --go

# Multiple packages
./scripts/publish-all.sh --rust --python
```

### Direct Script Execution

```bash
# Rust
./scripts/publish-rust.sh

# Go
./scripts/publish-go.sh

# Python
./scripts/publish-python.sh

# TypeScript
./scripts/publish-typescript.sh
```

## Publishing Workflow

Release caps must be rebase-merged to `main`. The
[release workflow](../.github/workflows/release.yml) requires an exact cap
subject. A squash that appends the PR number changes it and does not trigger a
release. The
[shared cap selector](https://github.com/ekoDB/ekodb-workflows-public/blob/main/scripts/release-cap-at-commit.sh)
also recognizes a cap at the second parent of a two-parent merge, so that form
can publish; rebase-merge remains the repository convention and supported
release path.

### 1. Pre-Release Checklist

- [ ] All tests passing
- [ ] Version numbers updated
- [ ] CHANGELOG.md updated
- [ ] README.md examples tested
- [ ] Documentation reviewed

### 2. Version Numbers

Update version in each package manifest:

**Rust** (`ekodb_client/Cargo.toml`):

```toml
[package]
version = "0.1.0"
```

**Go** (`ekodb-client-go`, a separate repository): collapse its `[Unreleased]`
into `## [X.Y.Z] - YYYY-MM-DD` and rebase-merge the `chore(*): vX.Y.Z` cap to
its `main`; CI cuts the tag and publishes the Release. No tag is created by
hand.

**Python** (`ekodb-client-py/Cargo.toml`):

```toml
[package]
version = "0.1.0"
```

**TypeScript** (`ekodb-client-ts/package.json`):

```json
{
  "version": "0.1.0"
}
```

### 3. Run Publishing Script

```bash
# Test in dry-run mode first (where available)
./scripts/publish-rust.sh  # Has --dry-run built in

# Publish for real
./scripts/publish-all.sh --all
```

### 4. Verify Publication

**Rust:**

- https://crates.io/crates/ekodb_client
- https://docs.rs/ekodb_client

**Go:**

- https://pkg.go.dev/github.com/ekoDB/ekodb-client-go

**Python:**

- https://pypi.org/project/ekodb-client/

**TypeScript:**

- https://www.npmjs.com/package/@ekodb/ekodb-client

### 5. Post-Release

- [ ] Collapse `[Unreleased]` in `ekodb_client/CHANGELOG.md` into
      `## [X.Y.Z] - YYYY-MM-DD` (that date shape exactly) in the cap commit
- [ ] Rebase-merge the version cap (`chore(*): vX.Y.Z`) to `main`; CI cuts the
      tag and publishes the GitHub Release, nothing to do by hand
- [ ] Announce on social media/blog
- [ ] Update documentation website
- [ ] Monitor for issues

## Troubleshooting

### Rust: "failed to verify package tarball"

```bash
# Allow dirty working directory
cargo publish --allow-dirty
```

### Go: "repository not found"

```bash
# Ensure the repository is public and pushed
git remote -v
git push origin main
# The tag is cut by CI when the version cap merges to main; check that
# repository's release workflow run rather than pushing a tag by hand.
```

### Python: "invalid authentication credentials"

```bash
# Check your PyPI token
echo $MATURIN_PYPI_TOKEN

# Or re-login
maturin publish --username __token__ --password pypi-...
```

### TypeScript: "need to login"

```bash
# Login to npm
npm login

# Check login status
npm whoami
```

### TypeScript: "scope not found"

```bash
# For scoped packages, ensure public access
npm publish --access public
```

## Version Strategy

We follow [Semantic Versioning](https://semver.org/):

- **MAJOR** (1.0.0): Breaking changes
- **MINOR** (0.1.0): New features, backwards compatible
- **PATCH** (0.0.1): Bug fixes, backwards compatible

### Pre-1.0.0 Releases

- 0.1.0 - Initial public release
- 0.2.0 - Feature additions
- 0.2.1 - Bug fixes

## CI/CD Integration

These scripts can be integrated into CI/CD pipelines:

```yaml
# .github/workflows/publish.yml
name: Publish Packages

on:
  push:
    tags:
      - "v*"

jobs:
  publish:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Publish Rust
        run: ./scripts/publish-rust.sh
        env:
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_TOKEN }}

      - name: Publish Python
        run: ./scripts/publish-python.sh
        env:
          MATURIN_PYPI_TOKEN: ${{ secrets.PYPI_TOKEN }}

      - name: Publish TypeScript
        run: ./scripts/publish-typescript.sh
        env:
          NPM_TOKEN: ${{ secrets.NPM_TOKEN }}
```

## Support

For issues with publishing:

- Check package registry status pages
- Review authentication credentials
- Ensure version numbers are incremented
- Check for existing versions

For questions, contact the ekoDB team.
