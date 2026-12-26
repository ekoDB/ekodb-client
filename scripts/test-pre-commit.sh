#!/usr/bin/env bash
# Regression tests for scripts/pre-commit (docs-only fast path vs full path).
set -euo pipefail

# Git exports repository-local environment variables while invoking hooks.
# Clear them so nested commands operate only on the temporary fixture repo.
for git_var in $(git rev-parse --local-env-vars); do
    unset "$git_var"
done

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
HOOK="$ROOT/scripts/pre-commit"

test_root=$(mktemp -d "${TMPDIR:-/tmp}/ekodb-pre-commit-test.XXXXXX")
trap 'rm -rf "$test_root"' EXIT HUP INT TERM

repo="$test_root/repo"
calls_log="$test_root/make-calls.log"
fail_target_file="$test_root/fail-target"

git init --quiet "$repo"
git -C "$repo" config user.email "pre-commit-test@example.invalid"
git -C "$repo" config user.name "Pre-Commit Test"
mkdir -p "$repo/.git/hooks" "$repo/ekodb_client/src" "$repo/docs"
git -C "$repo" config core.hooksPath "$repo/.git/hooks"

cat > "$repo/Makefile" <<EOF
.PHONY: examples-ls-check test-ls-check doc-snippets-check fmt lint build test

define record
	@printf '%s\n' "\$(1)" >> "$calls_log"
	@if [ -f "$fail_target_file" ] && [ "\$\$(cat "$fail_target_file")" = "\$(1)" ]; then \
		echo "forced failure: \$(1)" >&2; \
		exit 1; \
	fi
endef

examples-ls-check:
	\$(call record,examples-ls-check)

test-ls-check:
	\$(call record,test-ls-check)

doc-snippets-check:
	\$(call record,doc-snippets-check)

fmt:
	\$(call record,fmt)

lint:
	\$(call record,lint)

build:
	\$(call record,build)

test:
	\$(call record,test)
EOF

cat > "$repo/ekodb_client/CHANGELOG.md" <<'EOF'
# Changelog

All notable changes will be documented in this file.

## [1.0.0] - 2026-01-01

### Added

- Initial release.
EOF

printf 'pub fn sample() {}\n' > "$repo/ekodb_client/src/lib.rs"
printf '# Guide\n\nInitial guide.\n' > "$repo/docs/guide.md"
printf '# Old Doc\n\nTo be deleted.\n' > "$repo/docs/old.md"

git -C "$repo" add Makefile ekodb_client/CHANGELOG.md ekodb_client/src/lib.rs docs/guide.md docs/old.md
git -C "$repo" commit --quiet -m "chore: initial fixture"

reset_case() {
    : > "$calls_log"
    rm -f "$fail_target_file"
    git -C "$repo" reset --quiet --hard HEAD
    git -C "$repo" clean --quiet -fd
}

run_hook() {
    (cd "$repo" && bash "$HOOK")
}

assert_called() {
    local target="$1"
    local label="$2"
    if ! grep -Fxq -- "$target" "$calls_log"; then
        echo "FAIL [$label]: expected make target '$target' to run; log was:" >&2
        cat "$calls_log" >&2
        exit 1
    fi
}

assert_not_called() {
    local target="$1"
    local label="$2"
    if grep -Fxq -- "$target" "$calls_log"; then
        echo "FAIL [$label]: expected make target '$target' NOT to run; log was:" >&2
        cat "$calls_log" >&2
        exit 1
    fi
}

# 1. Isolated CHANGELOG.md change takes the docs-only fast path and skips SDK build/test.
reset_case
cat > "$repo/ekodb_client/CHANGELOG.md" <<'EOF'
# Changelog

All notable changes will be documented in this file.

## [Unreleased]

### Fixed

- Add docs-only fast path for changelog commits.

## [1.0.0] - 2026-01-01

### Added

- Initial release.
EOF
git -C "$repo" add ekodb_client/CHANGELOG.md
run_hook >/dev/null
assert_called "examples-ls-check" "changelog-only"
assert_called "test-ls-check" "changelog-only"
assert_called "doc-snippets-check" "changelog-only"
assert_not_called "fmt" "changelog-only"
assert_not_called "lint" "changelog-only"
assert_not_called "build" "changelog-only"
assert_not_called "test" "changelog-only"

# 2. Docs file with spaces under docs/ takes the fast path cleanly.
reset_case
printf '# User Guide\n\nDocument with spaces in its path.\n' > "$repo/docs/my guide.md"
git -C "$repo" add -- "docs/my guide.md"
run_hook >/dev/null
assert_called "examples-ls-check" "docs-spaces"
assert_called "test-ls-check" "docs-spaces"
assert_called "doc-snippets-check" "docs-spaces"
assert_not_called "build" "docs-spaces"
assert_not_called "test" "docs-spaces"

# 3. Deleted markdown file under docs/ takes the fast path cleanly.
reset_case
git -C "$repo" rm --quiet docs/old.md
run_hook >/dev/null
assert_called "examples-ls-check" "deleted-doc"
assert_not_called "build" "deleted-doc"
assert_not_called "test" "deleted-doc"

# 4. Docs-only path rejects malformed CHANGELOG heading (## Unreleased missing brackets).
reset_case
cat > "$repo/ekodb_client/CHANGELOG.md" <<'EOF'
# Changelog

All notable changes will be documented in this file.

## Unreleased

### Fixed

- Broken heading syntax.

## [1.0.0] - 2026-01-01

### Added

- Initial release.
EOF
git -C "$repo" add ekodb_client/CHANGELOG.md
if run_hook >/dev/null 2>&1; then
    echo "FAIL [bad-changelog-heading]: hook accepted malformed CHANGELOG heading" >&2
    exit 1
fi
assert_not_called "test" "bad-changelog-heading"

# 5. Docs-only path rejects mutating a frozen released CHANGELOG block.
reset_case
cat > "$repo/ekodb_client/CHANGELOG.md" <<'EOF'
# Changelog

All notable changes will be documented in this file.

## [Unreleased]

### Fixed

- Valid unreleased entry.

## [1.0.0] - 2026-01-01

### Added

- Retroactively edited release note.
EOF
git -C "$repo" add ekodb_client/CHANGELOG.md
if run_hook >/dev/null 2>&1; then
    echo "FAIL [frozen-changelog]: hook allowed modifying a released CHANGELOG block" >&2
    exit 1
fi
assert_not_called "test" "frozen-changelog"

# 6. Docs-only path rejects broken markdown formatting (unclosed fence + bad heading).
reset_case
cat > "$repo/docs/guide.md" <<'EOF'
# Guide

##MissingSpace

```rust
let broken = true;
EOF
git -C "$repo" add docs/guide.md
# Overwrite working tree with valid content to prove the hook checks STAGED bytes.
printf '# Guide\n\nValid working tree.\n' > "$repo/docs/guide.md"
if run_hook >/dev/null 2>&1; then
    echo "FAIL [bad-markdown-staged]: hook accepted broken staged Markdown" >&2
    exit 1
fi
assert_not_called "test" "bad-markdown-staged"

# 7. When prettier is installed, docs-only path rejects prettier-unformatted Unreleased text
#    even while keeping released blocks untouched.
if command -v prettier >/dev/null 2>&1; then
    reset_case
    cat > "$repo/ekodb_client/CHANGELOG.md" <<'EOF'
# Changelog

All notable changes will be documented in this file.

## [Unreleased]

###   Fixed

-  Badly spaced markdown entry with way too much text on a single line that exceeds eighty columns by quite a lot and must be rejected.

## [1.0.0] - 2026-01-01

### Added

- Initial release.
EOF
    git -C "$repo" add ekodb_client/CHANGELOG.md
    if run_hook >/dev/null 2>&1; then
        echo "FAIL [prettier-changelog]: hook accepted unformatted Unreleased Markdown" >&2
        exit 1
    fi
    assert_not_called "test" "prettier-changelog"
fi

# 8. Docs-only path rejects secrets on added lines without echoing the secret.
reset_case
synthetic_header=$(printf '%s%s' '-----BEGIN RSA ' 'PRIVATE KEY-----')
synthetic_key=$(printf '%s%s' 'AKIA' '0123456789ABCDEF')
printf '# Guide\n\n%s\n%s\n' "$synthetic_header" "$synthetic_key" > "$repo/docs/guide.md"
git -C "$repo" add docs/guide.md
set +e
secret_out=$(run_hook 2>&1)
secret_rc=$?
set -e
if [ "$secret_rc" -eq 0 ]; then
    echo "FAIL [secret-guard]: hook accepted staged secret material" >&2
    exit 1
fi
if grep -Fq -- "$synthetic_key" <<< "$secret_out"; then
    echo "FAIL [secret-guard]: hook echoed matched secret value in output" >&2
    exit 1
fi
assert_not_called "test" "secret-guard"

# 9. Docs-only path rejects merge conflict markers.
reset_case
printf '# Guide\n\n%s\nfoo\n=======\nbar\n%s\n' '<<<<<<< HEAD' '>>>>>>> branch' > "$repo/docs/guide.md"
git -C "$repo" add docs/guide.md
if run_hook >/dev/null 2>&1; then
    echo "FAIL [conflict-marker]: hook accepted merge conflict markers" >&2
    exit 1
fi
assert_not_called "test" "conflict-marker"

# 10. Docs-only path fails when an inventory guard fails.
reset_case
printf '# Guide\n\nUpdated text.\n' > "$repo/docs/guide.md"
git -C "$repo" add docs/guide.md
printf 'examples-ls-check\n' > "$fail_target_file"
if run_hook >/dev/null 2>&1; then
    echo "FAIL [inventory-fail]: hook passed when examples-ls-check failed" >&2
    exit 1
fi
assert_not_called "test" "inventory-fail"

# 11. Staging any code file (even alongside CHANGELOG.md) runs the full path.
reset_case
printf 'pub fn sample() -> u32 { 1 }\n' > "$repo/ekodb_client/src/lib.rs"
cat > "$repo/ekodb_client/CHANGELOG.md" <<'EOF'
# Changelog

All notable changes will be documented in this file.

## [Unreleased]

### Changed

- Return 1 from sample.

## [1.0.0] - 2026-01-01

### Added

- Initial release.
EOF
git -C "$repo" add ekodb_client/src/lib.rs ekodb_client/CHANGELOG.md
run_hook >/dev/null
assert_called "examples-ls-check" "code-and-changelog"
assert_called "fmt" "code-and-changelog"
assert_called "lint" "code-and-changelog"
assert_called "build" "code-and-changelog"
assert_called "test" "code-and-changelog"

# 12. Renaming a code file into docs/ must still run the full path (--no-renames).
reset_case
git -C "$repo" mv ekodb_client/src/lib.rs docs/moved-lib.md
run_hook >/dev/null
assert_called "build" "rename-code-to-docs"
assert_called "test" "rename-code-to-docs"

# 13. Empty index (no staged files) runs the full path instead of falsely claiming docs-only.
reset_case
run_hook >/dev/null
assert_called "build" "empty-staged"
assert_called "test" "empty-staged"

echo "Pre-commit hook docs-only and full-path tests passed."
