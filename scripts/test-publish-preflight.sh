#!/usr/bin/env bash
# Runs the publish scripts against stubbed tools in a fixture repository. Nothing
# real is built or published: PATH holds the stubs and the system directories
# only, and every stub is checked to resolve first.
set -uo pipefail

SOURCE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(mktemp -d "${TMPDIR:-/tmp}/ekodb-publish-test.XXXXXX")"
trap 'rm -rf "$ROOT"' EXIT HUP INT TERM

REPO="$ROOT/repo"
BIN="$ROOT/bin"
STATE="$ROOT/state"
LOG="$STATE/calls"
FAILURES=0

stub() { # stub PATH <<body
    { printf '#!/bin/bash\n'; cat; } >"$1"
    chmod 755 "$1"
}

reset() {
    rm -rf "$REPO" "$BIN" "$STATE" "$ROOT/home"
    mkdir -p "$REPO/scripts" "$REPO/ekodb_client" "$REPO/ekodb-client-py" \
        "$REPO/ekodb-client-ts" "$REPO/ekodb-client-kt" "$REPO/.venv/bin" "$BIN" "$STATE" "$ROOT/home"
    cp "$SOURCE"/publish-*.sh "$SOURCE/check-publish-ready.sh" "$REPO/scripts/"
    printf 'version = "1.2.3"\n' >"$REPO/ekodb_client/Cargo.toml"
    printf 'version = "1.2.3"\n' >"$REPO/ekodb-client-py/Cargo.toml"
    printf '{"name":"@ekodb/fixture","version":"1.2.3","scripts":{"test":"fixture"}}\n' >"$REPO/ekodb-client-ts/package.json"
    printf 'version = "1.2.3"\n' >"$REPO/ekodb-client-kt/build.gradle.kts"
    : >"$LOG"

    stub "$BIN/npm" <<'EOF'
echo "npm $*" >>"$STATE/calls"
case "$1" in
    whoami) [ -f "$STATE/npm-user" ] && cat "$STATE/npm-user" || exit 1 ;;
    login) [ -f "$STATE/npm-login-fails" ] && exit 1; echo someone >"$STATE/npm-user" ;;
    run) mkdir -p dist ;;
    test) [ -f "$STATE/npm-test-fails" ] && exit 1; grep -q '"test"' package.json || exit 1 ;;
esac
exit 0
EOF
    stub "$BIN/node" <<'EOF'
case "$2" in *version*) echo 1.2.3 ;; *) echo @ekodb/fixture ;; esac
EOF
    stub "$BIN/cargo" <<'EOF'
echo "cargo $*" >>"$STATE/calls"
[ "$1" = test ] && [ -f "$STATE/cargo-test-fails" ] && exit 1
if [ "$1" = login ] && [ "${2:-}" != --help ]; then
    [ -f "$STATE/cargo-login-fails" ] && exit 1
    mkdir -p "$CARGO_HOME" && : >"$CARGO_HOME/credentials.toml"
fi
EOF
    stub "$BIN/docker" <<'EOF'
echo "docker $*" >>"$STATE/calls"
[ -f "$STATE/docker-down" ] && [ "$1" = info ] && exit 1
[ -f "$STATE/docker-build-fails" ] && [ "$1" = run ] && exit 1
exit 0
EOF
    stub "$BIN/sleep" <<'EOF'
exit 0
EOF
    stub "$BIN/open" <<'EOF'
echo "open $*" >>"$STATE/calls"
EOF
    stub "$BIN/pip" <<'EOF'
echo "bare-pip $*" >>"$STATE/calls"
exit 127
EOF
    # The system python3 only makes the throwaway wheel-test environment here.
    stub "$BIN/python3" <<'EOF'
echo "python3 $*" >>"$STATE/calls"
if [ "$1 $2" = "-m venv" ]; then
    [ -f "$STATE/wheel-venv-fails" ] && exit 1
    mkdir -p "$3/bin"
    # As a real environment does, activating it puts its own tools on PATH.
    printf 'deactivate() { :; }\nPATH="$PWD/%s/bin:$PATH"\n' "$3" >"$3/bin/activate"
    for tool in python pip; do
        printf '#!/bin/bash\necho "wheel-%s $*" >>"$STATE/calls"\n[ "$1 ${2:-}" = "-I -c" ] && [ -f "$STATE/wheel-import-fails" ] && exit 1\n[ "$1 ${2:-}" = "-m pip" ] && [ -f "$STATE/wheel-install-fails" ] && exit 1\nexit 0\n' "$tool" >"$3/bin/$tool"
        chmod 755 "$3/bin/$tool"
    done
fi
EOF
    stub "$REPO/.venv/bin/python" <<'EOF'
echo "venv-python $* user=${TWINE_USERNAME:-} password=${TWINE_PASSWORD:+set}" >>"$STATE/calls"
[ -f "$STATE/pip-fails" ] && [ "$2" = pip ] && exit 1
if [ "$2 ${3:-}" = "maturin build" ]; then
    mkdir -p target/wheels
    if [ -f "$STATE/no-compatible-wheel" ]; then
        : >target/wheels/fixture-manylinux.whl
    else
        : >target/wheels/fixture-macos.whl
    fi
fi
exit 0
EOF
    stub "$REPO/ekodb-client-kt/gradlew" <<'EOF'
echo "kotlin-gradlew $*" >>"$STATE/calls"
[ "$1" = test ] && [ -f "$STATE/kotlin-test-fails" ] && exit 1
exit 0
EOF
}

# run ANSWERS COMMAND...: run COMMAND in the fixture with only stubbed tools.
run() {
    local answers="$1"
    shift
    OUTPUT="$(cd "$REPO" && printf '%s' "$answers" | env -i HOME="$ROOT/home" \
        CARGO_HOME="$ROOT/home/cargo" STATE="$STATE" TMPDIR="$ROOT" \
        PATH="$BIN:/usr/bin:/bin" ${EXTRA[@]+"${EXTRA[@]}"} "$@" 2>&1)"
    STATUS=$?
}

# at_terminal ANSWERS COMMAND: call preflight functions as if a person were there.
at_terminal() {
    run "$1" bash -c 'source scripts/publish-preflight.sh
        preflight_has_terminal() { return 0; }
        '"$2"
}

ok() { printf 'ok   %s\n' "$1"; }
bad() {
    printf 'FAIL %s\n%s\n--- calls\n%s\n' "$1" "$OUTPUT" "$(cat "$LOG")"
    FAILURES=$((FAILURES + 1))
}
check() { # check NAME TEST...
    local name="$1"
    shift
    if "$@"; then ok "$name"; else bad "$name"; fi
}
called() { grep -qE -- "$1" "$LOG"; }
not_called() { ! grep -qE -- "$1" "$LOG"; }
says() { [[ "$OUTPUT" == *"$1"* ]]; }
status() { [ "$STATUS" -eq "$1" ]; }
failed() { [ "$STATUS" -ne 0 ]; }
wheel_env_removed() { ! compgen -G "$ROOT/ekodb-publish-wheel.*" >/dev/null; }

PUBLISHING='npm publish|cargo publish|twine upload'
EXTRA=()

reset
for tool in npm node cargo docker open pip python3 sleep; do
    run '' bash -c "command -v $tool"
    if [ "$OUTPUT" != "$BIN/$tool" ]; then
        echo "FAIL the $tool stub does not resolve first ($OUTPUT); stopping."
        exit 1
    fi
done
ok "every stub resolves first"

# A missing login stops the whole run before anything is built or published.
reset
EXTRA=(MATURIN_PYPI_TOKEN=pypi-fixture CARGO_REGISTRY_TOKEN=fixture)
run 'y' bash scripts/publish-all.sh --rust --python --typescript
check "no terminal, npm logged out: the run fails" failed
check "no terminal, npm logged out: says how to log in" says "npm login"
check "no terminal, npm logged out: says nothing was published" says "Nothing was published"
check "no terminal, npm logged out: nothing published" not_called "$PUBLISHING"
check "no terminal, npm logged out: nothing built or tested" not_called 'cargo (test|build|package)|maturin build'
check "no terminal: never starts a login" not_called 'npm login'

# Every missing login is reported in one run.
reset
EXTRA=()
run '' bash scripts/publish-all.sh --rust --python --typescript
check "all missing: npm reported" says "npm login"
check "all missing: crates.io reported" says "cargo login"
check "all missing: PyPI reported" says "MATURIN_PYPI_TOKEN"

# At a terminal the login is asked for.
reset
at_terminal '' 'preflight_npm'
check "npm at a terminal: succeeds" status 0
check "npm at a terminal: runs npm login" called '^npm login'

reset
: >"$STATE/npm-login-fails"
at_terminal '' 'preflight_npm'
check "npm login fails: preflight fails" failed

reset
echo someone >"$STATE/npm-user"
at_terminal '' 'preflight_npm'
check "npm already logged in: succeeds" status 0
check "npm already logged in: no login" not_called 'npm login'

reset
at_terminal '' 'preflight_crates'
check "crates.io at a terminal: succeeds" status 0
check "crates.io at a terminal: runs cargo login" called '^cargo login$'

reset
: >"$STATE/cargo-login-fails"
at_terminal '' 'preflight_crates'
check "cargo login fails: preflight fails" failed

reset
EXTRA=(CARGO_REGISTRY_TOKEN=fixture)
at_terminal '' 'preflight_crates'
check "crates.io token set: succeeds" status 0
check "crates.io token set: no login" not_called '^cargo login$'
EXTRA=()

reset
at_terminal $'pypi-typed\n' 'preflight_pypi && bash -c "printf token=%s \"\${MATURIN_PYPI_TOKEN:+exported}\""'
check "PyPI token typed at the terminal: accepted and exported" says "token=exported"
check "PyPI token is never printed" bash -c '[[ "$1" != *pypi-typed* ]]' _ "$OUTPUT"

reset
at_terminal $'nonsense\n' 'preflight_pypi'
check "PyPI answer that is no token: refused" failed

reset
: >"$ROOT/home/.pypirc"
run '' bash -c 'source scripts/publish-preflight.sh; preflight_pypi'
check "PyPI configuration file: accepted" status 0

reset
: >"$STATE/pip-fails"
run '' bash -c 'source scripts/publish-preflight.sh; preflight_python_tools "$PWD"'
check "Python tools cannot be installed: preflight fails" failed

reset
run '' bash -c 'source scripts/publish-preflight.sh; preflight_kotlin'
check "Sonatype credentials missing: preflight fails" failed
check "Sonatype credentials missing: names them" says "OSSRH_USERNAME"

reset
EXTRA=(OSSRH_USERNAME=someone)
run '' bash -c 'source scripts/publish-preflight.sh; preflight_kotlin'
check "Sonatype credentials set: succeeds" status 0

# The Python publish never calls bare pip, and uses the repository's .venv.
reset
EXTRA=(MATURIN_PYPI_TOKEN=pypi-fixture)
run 'y' bash scripts/publish-python.sh
check "Python publish: succeeds" status 0
check "Python publish: no bare pip" not_called '(bare|wheel)-pip'
check "Python publish: the wheel is installed by the test environment's python" called '^wheel-python -m pip install '
check "Python publish: installs tools into .venv" called 'venv-python -m pip install .*maturin.*twine'
check "Python publish: builds with the .venv maturin" called 'venv-python -m maturin build'
check "Python publish: uploads with the .venv twine" called 'venv-python -m twine upload .*user=__token__ password=set'
check "Python publish: the token is no argument" not_called 'pypi-fixture'
check "Python publish: removes its temporary wheel environment" wheel_env_removed

reset
EXTRA=()
: >"$ROOT/home/.pypirc"
run 'y' bash scripts/publish-python.sh
check "Python publish with a configuration file: uploads" called 'venv-python -m twine upload '
check "Python publish with a configuration file: passes no credentials" not_called 'upload .*(-p |user=__token__)'

reset
EXTRA=(MATURIN_PYPI_TOKEN=pypi-fixture)
run 'y' bash scripts/publish-python.sh
check "Python publish: the Linux wheel is built with rustls" \
    called 'docker run .*maturin build --release --manylinux 2_28 --no-default-features --features rustls'
check "Python publish: the macOS wheel and sdist are built with rustls" \
    called 'venv-python -m maturin build --release --no-default-features --features rustls --sdist'

# Required package validation failures stop before publication.
reset
echo someone >"$STATE/npm-user"
run 'y' bash scripts/publish-typescript.sh
check "TypeScript publish: succeeds after tests" status 0
check "TypeScript publish: runs tests" called '^npm test$'
check "TypeScript publish: uploads the package" called '^npm publish --access public$'

for test_state in failed missing; do
    for combined in false true; do
        reset
        echo someone >"$STATE/npm-user"
        if [ "$test_state" = failed ]; then
            : >"$STATE/npm-test-fails"
        else
            printf '{"name":"@ekodb/fixture","version":"1.2.3"}\n' >"$REPO/ekodb-client-ts/package.json"
        fi
        if [ "$combined" = true ]; then
            run 'yy' bash scripts/publish-all.sh --typescript
        else
            run 'y' bash scripts/publish-typescript.sh
        fi
        check "TypeScript tests $test_state (combined=$combined): fails" failed
        check "TypeScript tests $test_state (combined=$combined): no pack or upload" not_called '^npm (pack|publish)'
        check "TypeScript tests $test_state (combined=$combined): no publication confirmation" \
            bash -c '[[ "$1" != *"Ready to publish"* ]]' _ "$OUTPUT"
    done
done

for failure in wheel-venv-fails wheel-install-fails wheel-import-fails no-compatible-wheel; do
    for combined in false true; do
        reset
        EXTRA=(MATURIN_PYPI_TOKEN=pypi-fixture)
        : >"$STATE/$failure"
        if [ "$combined" = true ]; then
            run 'yy' bash scripts/publish-all.sh --python
        else
            run 'y' bash scripts/publish-python.sh
        fi
        check "Python $failure (combined=$combined): fails" failed
        check "Python $failure (combined=$combined): no upload" not_called 'twine upload'
        check "Python $failure (combined=$combined): no publication confirmation" \
            bash -c '[[ "$1" != *"Ready to publish"* ]]' _ "$OUTPUT"
        check "Python $failure (combined=$combined): removes its temporary wheel environment" wheel_env_removed
    done
done

# Existing Rust validation must propagate through both entry points as well.
for combined in false true; do
    reset
    EXTRA=(CARGO_REGISTRY_TOKEN=fixture)
    : >"$STATE/cargo-test-fails"
    if [ "$combined" = true ]; then
        run 'yy' bash scripts/publish-all.sh --rust
    else
        run 'y' bash scripts/publish-rust.sh
    fi
    check "Rust tests fail (combined=$combined): fails" failed
    check "Rust tests fail (combined=$combined): no build or upload" not_called '^cargo (build|package|publish)'
done

for combined in false true; do
    reset
    EXTRA=(OSSRH_USERNAME=fixture SIGNING_KEY=fixture)
    : >"$STATE/kotlin-test-fails"
    if [ "$combined" = true ]; then
        run 'yy' bash scripts/publish-all.sh --kotlin
    else
        run 'y' bash scripts/publish-kotlin.sh
    fi
    check "Kotlin tests fail (combined=$combined): fails" failed
    check "Kotlin tests fail (combined=$combined): no artifact build" not_called '^kotlin-gradlew (clean|sourcesJar)'
    check "Kotlin tests fail (combined=$combined): no success claim" \
        bash -c '[[ "$1" != *"Tests passed!"* ]]' _ "$OUTPUT"
done

reset
EXTRA=(MATURIN_PYPI_TOKEN=pypi-fixture CARGO_REGISTRY_TOKEN=fixture)
: >"$STATE/docker-down"
run 'y' bash scripts/publish-all.sh --rust --python
check "Docker not running: the run fails" failed
check "Docker not running: says so" says "Docker: not running"
check "Docker not running: nothing published" not_called "$PUBLISHING"

reset
: >"$STATE/docker-build-fails"
run 'y' bash scripts/publish-python.sh
check "Linux build fails: the publish fails" failed
check "Linux build fails: nothing uploaded" not_called 'twine upload'
EXTRA=()

# With nothing that could start Docker, there is nothing to wait for.
reset
: >"$STATE/docker-down"
run '' bash -c 'source scripts/publish-preflight.sh
    preflight_start_docker() { return 1; }
    preflight_docker'
check "Docker with no way to start it: fails" failed
check "Docker with no way to start it: does not wait" \
    [ "$(grep -c '^docker info' "$LOG")" -eq 2 ]

# The readiness report needs what the publisher needs.
reset
: >"$STATE/docker-down"
run '' bash scripts/check-publish-ready.sh
check "readiness: Docker not running is reported" says "Docker not running"
check "readiness: Docker not running means not ready" failed
check "readiness: does not start Docker" not_called '^open '
check "readiness: no maturin on PATH is required" \
    bash -c '[[ "$1" != *"maturin not installed"* ]]' _ "$OUTPUT"

# One Python publisher: each make target runs the script that deploy-all runs.
# make only prints its commands here.
for target in deploy-client-py deploy-client-py-simple; do
    OUTPUT="$(make -n -C "$SOURCE/.." "$target" 2>&1)"
    check "make $target runs publish-python.sh" says "scripts/publish-python.sh"
    check "make $target has no publish steps of its own" \
        bash -c '[[ "$1" != *"twine upload"* && "$1" != *"maturin build"* ]]' _ "$OUTPUT"
done

if [ "$FAILURES" -ne 0 ]; then
    echo "Publish preflight tests: $FAILURES failed."
    exit 1
fi
echo "Publish preflight tests passed."
