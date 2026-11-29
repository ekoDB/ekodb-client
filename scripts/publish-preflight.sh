#!/usr/bin/env bash
# Sourced by the publish scripts. Each function checks that one registry's tools
# and credentials are in place before anything is built or published. A missing
# login is asked for at a terminal; without one the function says what to run and
# returns non-zero.

preflight_has_terminal() { [ -t 0 ]; }

preflight_npm() {
    if ! command -v npm >/dev/null 2>&1; then
        echo "❌ npm: not installed (https://nodejs.org/)"
        return 1
    fi
    local user
    if ! user=$(npm whoami 2>/dev/null); then
        if ! preflight_has_terminal; then
            echo "❌ npm: not logged in. Run: npm login"
            return 1
        fi
        echo "🔐 npm: not logged in. Starting npm login..."
        if ! npm login || ! user=$(npm whoami 2>/dev/null); then
            echo "❌ npm: login failed. Run: npm login"
            return 1
        fi
    fi
    echo "✅ npm: logged in as $user"
}

preflight_crates() {
    if ! command -v cargo >/dev/null 2>&1; then
        echo "❌ crates.io: cargo not found (https://rustup.rs/)"
        return 1
    fi
    # cargo has no command that checks a token, so only its presence is checked.
    local home="${CARGO_HOME:-$HOME/.cargo}"
    if [ -n "${CARGO_REGISTRY_TOKEN:-}" ] || [ -n "${PUBLISH_CRATES_LOGGED_IN:-}" ] ||
        [ -f "$home/credentials.toml" ] || [ -f "$home/credentials" ]; then
        echo "✅ crates.io: credentials found"
        return 0
    fi
    if ! preflight_has_terminal; then
        echo "❌ crates.io: not logged in. Run: cargo login"
        return 1
    fi
    echo "🔐 crates.io: not logged in. Starting cargo login (token: https://crates.io/settings/tokens)..."
    if ! cargo login; then
        echo "❌ crates.io: login failed. Run: cargo login"
        return 1
    fi
    # A credential provider may keep the token outside the files checked above.
    export PUBLISH_CRATES_LOGGED_IN=1
    echo "✅ crates.io: logged in"
}

# PyPI has no login command: the token comes from MATURIN_PYPI_TOKEN, from
# ~/.pypirc, or is typed here and kept for this run only.
preflight_pypi() {
    if [ -n "${MATURIN_PYPI_TOKEN:-}" ]; then
        export MATURIN_PYPI_TOKEN
        echo "✅ PyPI: MATURIN_PYPI_TOKEN is set"
        return 0
    fi
    if [ -f "$HOME/.pypirc" ]; then
        echo "✅ PyPI: ~/.pypirc found"
        return 0
    fi
    local missing="Set MATURIN_PYPI_TOKEN or create ~/.pypirc (token: https://pypi.org/manage/account/token/)"
    if ! preflight_has_terminal; then
        echo "❌ PyPI: no credentials. $missing"
        return 1
    fi
    local token=""
    echo "🔐 PyPI: no credentials. Paste an API token (it is not shown or saved), or press Enter to stop."
    read -r -s -p "PyPI token: " token || true
    echo
    case "$token" in
        pypi-?*) ;;
        *)
            echo "❌ PyPI: that is not an API token (they start with pypi-). $missing"
            return 1
            ;;
    esac
    export MATURIN_PYPI_TOKEN="$token"
    echo "✅ PyPI: token accepted for this run"
}

# preflight_python_tools REPO_ROOT: maturin and twine in the repository's .venv.
# A bare pip is often not on PATH, and a system Python may refuse installs.
preflight_python_tools() {
    local python="$1/.venv/bin/python"
    if [ ! -x "$python" ] && ! python3 -m venv "$1/.venv"; then
        echo "❌ Python: could not create $1/.venv"
        return 1
    fi
    if ! "$python" -m pip install --quiet maturin twine; then
        echo "❌ Python: could not install maturin and twine into $1/.venv"
        return 1
    fi
    echo "✅ Python: maturin and twine ready in .venv"
}

# Starts Colima or Docker Desktop; non-zero when there is neither to start.
preflight_start_docker() {
    if command -v colima >/dev/null 2>&1; then
        echo "🔄 Docker is not running. Starting Colima..."
        colima start || true
    elif [ -d /Applications/Docker.app ]; then
        echo "🔄 Docker is not running. Starting Docker Desktop..."
        open -a Docker || true
    else
        return 1
    fi
}

# The Linux wheel is built in Docker. A release without it cannot be installed on
# Linux, so Docker must be running: it is started here where that can be done.
preflight_docker() {
    if ! command -v docker >/dev/null 2>&1; then
        echo "❌ Docker: not installed, so the Linux wheel cannot be built"
        return 1
    fi
    if ! docker info >/dev/null 2>&1; then
        if preflight_start_docker; then
            local try
            for try in {1..30}; do
                docker info >/dev/null 2>&1 && break
                sleep 2
            done
        fi
        if ! docker info >/dev/null 2>&1; then
            echo "❌ Docker: not running. Start it (for example: colima start) and run this again"
            return 1
        fi
    fi
    echo "✅ Docker: running"
}

# Maven Central has no login command either: say what is missing.
preflight_kotlin() {
    if [ -n "${OSSRH_USERNAME:-}" ] ||
        grep -q ossrhUsername "$HOME/.gradle/gradle.properties" 2>/dev/null; then
        echo "✅ Maven Central: Sonatype credentials found"
        return 0
    fi
    echo "❌ Maven Central: no Sonatype credentials. Set OSSRH_USERNAME and OSSRH_PASSWORD, or"
    echo "   ossrhUsername and ossrhPassword in ~/.gradle/gradle.properties (see PUBLISHING.md)"
    return 1
}
