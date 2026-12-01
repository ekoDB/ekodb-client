#!/bin/bash
set -e

echo "🐍 Publishing Python Client to PyPI"
echo "===================================="

# Get paths
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# Load .env file if it exists
if [ -f "$REPO_ROOT/.env" ]; then
    echo "🔐 Loading environment variables from .env..."
    set -a
    source "$REPO_ROOT/.env"
    set +a
    echo "✅ Environment variables loaded"
    echo ""
fi

# Navigate to the Python client directory
cd "$REPO_ROOT/ekodb-client-py"

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "❌ Error: Cargo.toml not found in ekodb-client-py directory"
    exit 1
fi

# Get current version
VERSION=$(grep '^version = ' Cargo.toml | head -1 | cut -d'"' -f2)
echo "📦 Current version: $VERSION"

# Check the tools and the PyPI credentials before building anything
echo ""
source "$SCRIPT_DIR/publish-preflight.sh"
preflight_python_tools "$REPO_ROOT" || exit 1
preflight_pypi || exit 1
preflight_docker || exit 1
VENV_PY="$REPO_ROOT/.venv/bin/python"
echo ""

# Run Rust tests
echo "🧪 Running Rust tests..."
cd ../ekodb_client
cargo test --lib
cd ../ekodb-client-py

# Build the package for multiple platforms
echo ""
echo "🔨 Building wheels for multiple platforms..."
echo ""

# Clean old wheels
echo "🧹 Cleaning old wheels..."
rm -rf target/wheels/*

# Build for Linux (via Docker). The repository is mounted so that the
# ekodb_client dependency can be found.
echo "🐧 Building for Linux (via Docker)..."
docker run --rm \
    -v "$REPO_ROOT":/workspace \
    -w /workspace/ekodb-client-py \
    ghcr.io/pyo3/maturin build --release --manylinux 2_28 --no-default-features --features rustls
echo "✅ Linux wheel built"

# Build for macOS (current platform) + source distribution
echo ""
echo "🍎 Building for macOS + source distribution..."
"$VENV_PY" -m maturin build --release --no-default-features --features rustls --sdist
echo "✅ macOS wheel and source distribution built"

# List built wheels
echo ""
echo "📦 Built wheels:"
ls -lh target/wheels/

# Test build in a virtual environment
echo ""
echo "🧪 Testing build..."
# Install only the platform-specific wheel (exclude Linux wheels on macOS)
WHEEL=$(ls -t target/wheels/*.whl | grep -v manylinux | grep -v musllinux | head -1)
if [ -z "$WHEEL" ]; then
    echo "❌ No compatible wheel found for current platform" >&2
    exit 1
fi
WHEEL_TEST_ENV=$(mktemp -d "${TMPDIR:-/tmp}/ekodb-publish-wheel.XXXXXX")
trap 'rm -rf "$WHEEL_TEST_ENV"' EXIT
python3 -m venv "$WHEEL_TEST_ENV"
"$WHEEL_TEST_ENV/bin/python" -m pip install "$WHEEL"
"$WHEEL_TEST_ENV/bin/python" -I -c "import ekodb_client; print('✅ Import successful')"
rm -rf "$WHEEL_TEST_ENV"
trap - EXIT

# Confirm publication
echo ""
echo "⚠️  Ready to publish ekodb-client v$VERSION to PyPI"
echo ""
echo "Publishing to PyPI (production):"
read -p "Do you want to continue? (y/N): " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "❌ Publication cancelled"
    exit 1
fi

# Publish to PyPI using twine (uploads all wheels)
echo ""
echo "🚀 Publishing all wheels to PyPI..."
if [ -n "${MATURIN_PYPI_TOKEN:-}" ]; then
    # Passed in the environment, so that the token is not a process argument.
    TWINE_USERNAME=__token__ TWINE_PASSWORD="$MATURIN_PYPI_TOKEN" \
        "$VENV_PY" -m twine upload --skip-existing target/wheels/*
else
    # twine reads ~/.pypirc
    "$VENV_PY" -m twine upload --skip-existing target/wheels/*
fi

echo ""
echo "✅ Successfully published ekodb-client v$VERSION to PyPI!"
echo "📦 Users can install with: pip install ekodb-client"
echo "📚 Package page: https://pypi.org/project/ekodb-client/"
echo ""
echo "Note: It may take a few minutes for the package to be available."
