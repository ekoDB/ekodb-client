# Makefile for ekoDB Client Libraries

SHELL := /bin/bash
.SHELLFLAGS := -o pipefail -c

# Environment variables
CARGO := cargo
PYTHON_FEATURES ?=
CLIENT_DIR := ekodb_client
CLIENT_PY_DIR := ekodb-client-py
CLIENT_TS_DIR := ekodb-client-ts
CLIENT_GO_DIR := ekodb-client-go
CLIENT_KT_DIR := ekodb-client-kt

# Project-local virtualenv interpreter (absolute, so it survives `cd` into subdirs)
VENV_PY := $(CURDIR)/.venv/bin/python

# pip's "A new release of pip is available" notice depends on the local pip
# version, so it leaked into the committed example transcripts and churned them
# on every regeneration. Exported so every pip invocation below inherits it.
export PIP_DISABLE_PIP_VERSION_CHECK := 1

# Test inventory: the exact per-language + total test counts, written by
# `make test` (which runs the suites and parses each framework's real count) and
# validated by `make test-ls-check`. Everything that shows a count (this help,
# the CI summary) reads from here instead of hardcoding, so the numbers can
# never drift. `?` if the inventory hasn't been generated yet.
TESTS_INVENTORY := tests_list.txt
RUST_TEST_COUNT  := $(shell awk -F': ' '/^Rust:/{print $$2}'       $(TESTS_INVENTORY) 2>/dev/null)
TS_TEST_COUNT    := $(shell awk -F': ' '/^TypeScript:/{print $$2}' $(TESTS_INVENTORY) 2>/dev/null)
PY_TEST_COUNT    := $(shell awk -F': ' '/^Python:/{print $$2}'     $(TESTS_INVENTORY) 2>/dev/null)
KT_TEST_COUNT    := $(shell awk -F': ' '/^Kotlin:/{print $$2}'     $(TESTS_INVENTORY) 2>/dev/null)
TOTAL_TEST_COUNT := $(shell awk -F': ' '/^Total:/{print $$2}'      $(TESTS_INVENTORY) 2>/dev/null)

# Absolute path one level above the monorepo root (e.g. /Users/<you>/Development/),
# derived dynamically from $(CURDIR) (make's working directory, the ekodb-client
# dir when invoked normally) so it is correct on any machine. Captured
# example output (`make test-examples*`) is piped through SCRUB_PATHS before being
# written to the checked-in `.md` logs, so a developer's home directory never
# leaks into the repo — paths come out monorepo-relative (e.g. `ekoDB/...`).
# The prefix is passed via the environment and matched LITERALLY (perl `\Q…\E`),
# not as a regex, so metacharacters in a developer's path (a dotted username, a
# `+`, etc.) can neither over-match nor break the substitution.
# Perl autoflush keeps this middle stage from delaying live report output until
# its block buffer fills.
SCRUB_PREFIX := $(dir $(patsubst %/,%,$(dir $(CURDIR))))
SCRUB_PATHS = SCRUB_PREFIX='$(SCRUB_PREFIX)' perl -pe 'BEGIN { $$| = 1 } s/\Q$$ENV{SCRUB_PREFIX}\E//g; s/\e\[[0-?]*[ -\/]*[@-~]//g; s/\\(?:033|u001b)\[[0-9;]*m//g; s/[ \t]+(?=\r?$$)//'
EXAMPLE_TIMEOUT_SECONDS ?= 300
RUN_WITH_TIMEOUT = perl '$(CURDIR)/scripts/run-with-timeout.pl' '$(EXAMPLE_TIMEOUT_SECONDS)'

# Color codes for pretty output
CYAN := \033[36m
GREEN := \033[32m
YELLOW := \033[33m
RED := \033[31m
RESET := \033[0m

.PHONY: all build build-release build-client build-python-client build-typescript-client build-examples check-client-examples example-parity-check test test-hooks test-benchmarks test-example-env test-ls test-ls-check test-ci test-client test-examples test-examples-direct test-examples-client test-examples-rust test-examples-python test-examples-go test-examples-typescript test-examples-javascript test-examples-transactions test-examples-scripts test-examples-scripts-crud test-examples-swr test-examples-ts-swr test-examples-py-swr test-examples-go-swr test-examples-rust-swr test-examples-kt-swr function-stage-contract-check doc-snippets doc-snippets-check kotlin-verification-check clean check fmt fmt-rust fmt-rust-client fmt-rust-examples fmt-python fmt-go fmt-typescript fmt-md format install install-rust install-python install-typescript install-go venv python-example-deps ensure-jvm ensure-ruff ensure-cargo check-toolchains setup install-hooks deps-check deps-update deps-update-kotlin lock-kotlin deploy-client deploy-client-rust deploy-client-py deploy-client-py-simple deploy-client-go deploy-client-ts bump-version sync-versions bump-client-py docs-client

# Color codes for Worthington jet
MAGENTA := \033[35m
PURPLE := \033[35m
BLUE := \033[34m
BOLD := \033[1m
DIM := \033[2m

# Worthington jet
JET := "                    $(MAGENTA)●$(RESET)\n                    $(PURPLE)█$(RESET)\n                $(BLUE)▄▀▄$(PURPLE)█▀█$(BLUE)▄▀▄$(RESET)"

# ASCII Banner for ekoDB (matches CLI banner)
BANNER := "$(BOLD) ██████═╗ ██╗  ██╗  ██████╗  ████████╗ ████████╗$(RESET)\n$(BOLD)██╔═══██╝ ██║ ██╔╝ ██╔═══██╗  ██╔═══██║ ██╔═══██╗$(RESET)\n$(BOLD)████████╗ █████╔╝  ██║   ██║  ██║   ██║████████╔╝$(RESET)\n$(BOLD)██╔═════╝ ██╔═██╗  ██║   ██║  ██║   ██║ ██╔═══██╗$(RESET)\n$(BOLD)████████╗ ██║  ██╗ ╚██████╔╝ ████████║ ████████╔╝$(RESET)\n$(BOLD)╚═══════╝ ╚═╝  ╚═╝  ╚═════╝  ╚═══════╝ ╚═══════╝$(RESET)"

# Language Sub-Banner
LANGUAGES := \
	"🦀 Rust  •  🐍 Python  •  📘 TypeScript  •  🟣 Kotlin" "\n"

# Default target
all: build

help:
	@echo $(JET)
	@echo ""
	@echo $(BANNER)
	@echo ""
	@echo $(LANGUAGES)
	@echo ""
	@echo "✨ $(CYAN)ekoDB - Client Libraries ✨$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📌 $(CYAN)BUILD & DEVELOPMENT$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  ⚙️  $(GREEN)make install$(RESET)            - Install ALL client libraries (Rust, Python, TS, Go)"
	@echo "     $(GREEN)make install-rust$(RESET)       - Install Rust client only"
	@echo "     $(GREEN)make install-python$(RESET)     - Install Python client only"
	@echo "     $(GREEN)make install-typescript$(RESET) - Install TypeScript client only"
	@echo "     $(GREEN)make install-go$(RESET)         - Install Go client only"
	@echo "  🛠️  $(GREEN)make setup$(RESET)              - Set up the project (fetch deps, create .env)"
	@echo "  🛠️  $(GREEN)make build$(RESET)              - Build ALL client libraries (Rust, Python, TS, Kotlin)"
	@echo "  🚀 $(GREEN)make build-release$(RESET)      - Build Rust client (release mode)"
	@echo "  🦀 $(GREEN)make build-client$(RESET)       - Build Rust client only"
	@echo "  🐍 $(GREEN)make build-python-client$(RESET) - Build Python client only"
	@echo "  📘 $(GREEN)make build-typescript-client$(RESET) - Build TypeScript client only"
	@echo "  🟣 $(GREEN)make build-kotlin-client$(RESET) - Build Kotlin client only"
	@echo "  🧪 $(GREEN)make test$(RESET)               - Run ALL unit tests (all client languages)"
	@echo "  📚 $(GREEN)make docs$(RESET)               - Generate Rust client documentation"
	@echo "  🖌️  $(GREEN)make fmt$(RESET)                - Format all code (Rust + Python + Go + TS + Markdown)"

	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "🧪 $(CYAN)UNIT TESTING$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  🧪 $(GREEN)make test$(RESET)           - Run ALL unit tests (Rust+TS+Python+Kotlin = $(or $(TOTAL_TEST_COUNT),?) tests)"
	@echo "  🦀 $(GREEN)make test-rust$(RESET)      - Run Rust client tests ($(or $(RUST_TEST_COUNT),?) tests)"
	@echo "  📘 $(GREEN)make test-typescript$(RESET) - Run TypeScript client tests ($(or $(TS_TEST_COUNT),?) tests)"
	@echo "  🐍 $(GREEN)make test-python$(RESET)    - Run Python client tests ($(or $(PY_TEST_COUNT),?) tests)"
	@echo "  🟣 $(GREEN)make test-kotlin$(RESET)    - Run Kotlin client tests ($(or $(KT_TEST_COUNT),?) tests)"
	@echo "  🤖 $(GREEN)make test-ci$(RESET)        - Run optimized CI tests"
	@echo "  🔐 $(GREEN)make test-rust-pqc$(RESET) - Test with the pqc alias feature"
	@echo "  🔐 $(GREEN)make test-python-pqc$(RESET) - Rebuild/test Python with the pqc alias"
	@echo "  🔐 $(GREEN)make lint-pqc$(RESET) - Lint with the pqc alias"
	@echo "  🔐 $(GREEN)make test-pqc-native-tls$(RESET) - Check coexistence with native-tls"
	@echo "  🔐 $(GREEN)make check-pqc-examples$(RESET) - Compile examples with the pqc alias"
	@echo "  🔐 $(GREEN)make check-tls-profiles$(RESET) - Check the default TLS tree and native-tls builds"
	@echo "  🔐 $(GREEN)make audit-rust$(RESET) - Check every Rust lockfile for advisories"
	@echo "  📋 $(GREEN)make test-ls-check$(RESET)  - Validate the test inventory ($(TESTS_INVENTORY))"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "🔗 $(CYAN)INTEGRATION TESTING$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  🔗 $(GREEN)make test-examples$(RESET) - Run ALL integration tests (includes transactions)"
	@echo "  🦀 $(GREEN)make test-examples-rust$(RESET) (or rs) - Run Rust examples"
	@echo "     $(GREEN)make test-examples-rs-direct$(RESET) - Rust direct HTTP/WebSocket"
	@echo "     $(GREEN)make test-examples-rs-client$(RESET) - Rust client library"
	@echo "  🐍 $(GREEN)make test-examples-python$(RESET) (or py) - Run Python examples"
	@echo "     $(GREEN)make test-examples-py-direct$(RESET) - Python direct HTTP/WebSocket"
	@echo "     $(GREEN)make test-examples-py-client$(RESET) - Python client library"
	@echo "  🔷 $(GREEN)make test-examples-go$(RESET) - Run Go examples"
	@echo "     $(GREEN)make test-examples-go-direct$(RESET) - Go direct HTTP/WebSocket"
	@echo "     $(GREEN)make test-examples-go-client$(RESET) - Go client library"
	@echo "  📘 $(GREEN)make test-examples-typescript$(RESET) (or ts) - Run TypeScript examples"
	@echo "     $(GREEN)make test-examples-ts-client$(RESET) - TypeScript client library"
	@echo "  📦 $(GREEN)make test-examples-javascript$(RESET) (or js) - Run JavaScript examples"
	@echo "     $(GREEN)make test-examples-js-direct$(RESET) - JavaScript direct HTTP/WebSocket"
	@echo "     $(GREEN)make test-examples-js-client$(RESET) - JavaScript client library"
	@echo "  💳 $(GREEN)make test-examples-transactions$(RESET) - Run transaction examples (Python, Go, JS, Rust, Kotlin)"
	@echo "  📜 $(GREEN)make test-examples-functions(RESET) - Run all Functions examples (http_functions + crud_functions)"
	@echo "  📚 $(GREEN)make test-examples-functions-crud$(RESET) - Run CRUD Functions examples only (all languages)"
	@echo "  🤖 $(GREEN)make test-examples-rag$(RESET) - Run RAG Conversation System examples (Rust, Python, TypeScript)"
	@echo "  🌐 $(GREEN)make test-examples-swr$(RESET) - Run SWR (Stale-While-Revalidate) edge cache examples (all languages)"
	@echo "     $(GREEN)make test-examples-ts-swr$(RESET) - TypeScript SWR examples only"
	@echo "     $(GREEN)make test-examples-py-swr$(RESET) - Python SWR examples only"
	@echo "     $(GREEN)make test-examples-go-swr$(RESET) - Go SWR examples only"
	@echo "     $(GREEN)make test-examples-rust-swr$(RESET) - Rust SWR examples only"
	@echo "     $(GREEN)make test-examples-kt-swr$(RESET) - Kotlin SWR examples only"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "🚀 $(CYAN)DEPLOYMENT$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  🚀 $(GREEN)make deploy-all$(RESET)         - Deploy ALL clients (Rust + Python + TS + Kotlin)"
	@echo "  🦀 $(GREEN)make deploy-client-rust$(RESET) - Deploy Rust client (uses scripts/publish-rust.sh)"
	@echo "  🐍 $(GREEN)make deploy-client-py$(RESET)   - Deploy Python client (Linux+macOS+source, uses scripts/publish-python.sh)"
	@echo "  🐍 $(GREEN)make deploy-client-py-simple$(RESET) - Same as deploy-client-py"
	@echo "  📘 $(GREEN)make deploy-client-ts$(RESET)   - Deploy TypeScript client (uses scripts/publish-typescript.sh)"
	@echo "  🟣 $(GREEN)make deploy-client-kt$(RESET)   - Deploy Kotlin client to Maven Central (uses scripts/publish-kotlin.sh)"
	@echo "  🔷 $(GREEN)make deploy-client-go$(RESET)   - Show Go client deployment instructions"
	@echo "  🔢 $(GREEN)make bump-version$(RESET)       - Bump version for ALL clients (Rust + Python + TS + Kotlin)"
	@echo "  🔁 $(GREEN)make sync-versions$(RESET)      - Propagate the Rust source-of-truth version to all manifests + README snippets (runs on 'make fmt')"
	@echo "  🔢 $(GREEN)make bump-client-py$(RESET)     - Bump Python client version only"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📜 $(CYAN)SCRIPTS$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  📝 $(GREEN)./scripts/publish-rust.sh$(RESET)       - Publish Rust client (with tests & dry-run)"
	@echo "  📝 $(GREEN)./scripts/publish-python.sh$(RESET)     - Publish Python client (Linux+macOS+source)"
	@echo "  📝 $(GREEN)./scripts/publish-typescript.sh$(RESET) - Publish TypeScript client"
	@echo "  📝 $(GREEN)./scripts/publish-all.sh$(RESET)        - Publish all clients"
	@echo "  📝 $(GREEN)./scripts/check-publish-ready.sh$(RESET) - Check if ready to publish"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "🛠️ $(CYAN)DEVELOPMENT TOOLS$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  🖌️  $(GREEN)make fmt$(RESET)          - Format all code (Rust + Python + Go + TS + Markdown)"
	@echo "  🖌️  $(GREEN)make format$(RESET)       - Format all code (alias for fmt)"
	@echo "  📦 $(GREEN)make deps-check-all$(RESET) - Check for outdated dependencies (Rust + Python + TS + Kotlin)"
	@echo "  📦 $(GREEN)make deps-update-all$(RESET) - Upgrade all dependencies (bumps Cargo.toml)"
	@echo "     $(GREEN)make deps-check$(RESET)       - Check Rust dependencies only"
	@echo "     $(GREEN)make deps-update$(RESET)      - Upgrade Rust dependencies only"
	@echo "     $(GREEN)make deps-check-rust$(RESET)  - Detailed Rust dependency check"
	@echo "     $(GREEN)make deps-check-python$(RESET) - Check Python/pip dependencies"
	@echo "     $(GREEN)make deps-check-typescript$(RESET) - Check TypeScript/npm dependencies"
	@echo "     $(GREEN)make deps-check-kotlin$(RESET) - Check Kotlin/Gradle dependencies"
	@echo "     $(GREEN)make lock-kotlin$(RESET)      - Refresh the Kotlin lockfiles and checksums after a dependency change"
	@echo "  📋 $(GREEN)make examples-ls$(RESET)  - Generate comprehensive examples inventory"
	@echo "  🔍 $(GREEN)make examples-ls-check$(RESET) - Validate examples inventory against committed snapshot"
	@echo "  🔄 $(GREEN)make examples-ls-badge$(RESET) - Update README badge with current example count"
	@echo "  🦀 $(GREEN)make fmt-rust$(RESET)     - Format all Rust code (client + examples)"
	@echo "     $(GREEN)make fmt-rust-client$(RESET)   - Format ekodb_client only"
	@echo "     $(GREEN)make fmt-rust-examples$(RESET) - Format Rust examples only"
	@echo "  🐍 $(GREEN)make fmt-python$(RESET)   - Format Python code (client + examples)"
	@echo "  🔷 $(GREEN)make fmt-go$(RESET)       - Format Go code (client + examples)"
	@echo "  📘 $(GREEN)make fmt-typescript$(RESET) - Format TypeScript/JavaScript code"
	@echo "  📝 $(GREEN)make fmt-md$(RESET)       - Format Markdown files only"
	@echo "  📎 $(GREEN)make doc-snippets$(RESET) - Rewrite the compiled copies of the SDK documents' code samples"
	@echo "     $(GREEN)make doc-snippets-check$(RESET) - Fail if those copies no longer match the documents"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "⚙️  $(CYAN)ENVIRONMENT$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "  💡 See .env or example.env file for environment variables"

# Workspace targets
build-client:
	@echo "🛠️  $(CYAN)Building client library...$(RESET)"
	$(CARGO) build -p ekodb_client
	@echo "✅ $(GREEN)Client build complete!$(RESET)"

test-client:
	@echo "🧪 $(CYAN)Testing client library...$(RESET)"
	$(CARGO) test -p ekodb_client
	@echo "✅ $(GREEN)Client tests complete!$(RESET)"

docs-client:
	@echo "📚 $(CYAN)Generating client library documentation...$(RESET)"
	$(CARGO) doc -p ekodb_client --no-deps --open
	@echo "✅ $(GREEN)Client documentation generated!$(RESET)"

# Alias for docs-client
docs: docs-client

# Build targets - builds all client libraries
build: ensure-hooks build-client build-python-client build-typescript-client build-kotlin-client
	@echo "✅ $(GREEN)All client libraries built!$(RESET)"

build-release:
	@echo "🚀 $(CYAN)Building release version (Rust client only)...$(RESET)"
	$(CARGO) build -p ekodb_client --release
	@echo "✅ $(GREEN)Release build complete!$(RESET)"

# Build all examples across all languages
build-examples: check-toolchains ensure-jvm example-parity-check
	@echo "🔨 $(CYAN)Building ALL examples...$(RESET)"
	@$(MAKE) --no-print-directory check-client-examples
	@echo "✅ $(GREEN)All examples built successfully!$(RESET)"

check-client-examples: build-python-client build-typescript-client build-kotlin-client
	@cd examples/typescript && npm install
	@scripts/run-client-examples.sh check rust
	@scripts/run-client-examples.sh check python
	@scripts/run-client-examples.sh check go
	@scripts/run-client-examples.sh check typescript
	@scripts/run-client-examples.sh check javascript
	@scripts/run-client-examples.sh check kotlin

example-parity-check:
	@python3 scripts/check-example-parity.py

# The code samples of the SDK documents (the SDK READMEs, the Kotlin quick start
# and COMPRESSION.md) are compiled by each SDK's own unit suite, so a sample that
# no longer matches a signature fails `make test` and CI. scripts/doc-snippets.py
# writes the sources the suites compile and describes how a sample is read.
# `doc-snippets` rewrites those sources after a document changes;
# `doc-snippets-check` fails while they are out of date.
doc-snippets:
	@python3 scripts/doc-snippets.py

doc-snippets-check:
	@python3 scripts/doc-snippets.py --check

# Client-example runners discover every scenario from the filesystem. Adding a
# new example therefore adds it to the live runner automatically; the parity
# check above ensures the five SDK implementations expose the same scenario set.
test-examples-rust-client: build-client
	@scripts/run-client-examples.sh run rust

test-examples-python-client: build-python-client python-example-deps
	@VENV_PY=$(VENV_PY) scripts/run-client-examples.sh run python

test-examples-go-client:
	@scripts/run-client-examples.sh run go

test-examples-typescript-client: build-typescript-client
	@cd examples/typescript && npm install
	@scripts/run-client-examples.sh run typescript

test-examples-javascript-client: build-typescript-client
	@cd examples/javascript && npm install
	@cd examples/typescript && npm install && npm run build
	@scripts/run-client-examples.sh run javascript

test-examples-kotlin-client: build-kotlin-client ensure-jvm
	@scripts/run-client-examples.sh run kotlin

test-examples-kotlin: ensure-jvm
	@echo "make test-examples-kotlin" > examples/kotlin/test-examples-kt.md
	@set -o pipefail; $(MAKE) --no-print-directory --silent test-examples-kotlin-client 2>&1 | $(SCRUB_PATHS) | tee -a examples/kotlin/test-examples-kt.md
	@echo "✅ $(GREEN)All Kotlin integration tests complete!$(RESET)"

# Client library deployment targets
deploy-client: deploy-client-rust
	@echo "✅ $(GREEN)All client libraries deployed!$(RESET)"

deploy-all: ## Deploy all client libraries (Rust, Python, TypeScript, Kotlin)
	@echo "🚀 $(CYAN)Deploying all client libraries...$(RESET)"
	@./scripts/publish-all.sh --all
	@echo "✅ $(GREEN)All client libraries deployed!$(RESET)"

# Version changes belong to this target; sync-versions owns downstream manifests.
export SDK_RELEASE_VERSION_INPUT := $(VERSION)
bump-version:
	@set -eu; \
	CURRENT_VERSION=$$(awk -F'"' '/^version = / { print $$2; exit }' ekodb_client/Cargo.toml); \
	NEW_VERSION="$${SDK_RELEASE_VERSION_INPUT:-}"; \
	if [ -z "$$NEW_VERSION" ]; then \
		NEW_VERSION=$$(python3 -c 'import sys; a,b,c=map(int,sys.argv[1].split("-")[0].split(".")); print(f"{a}.{b}.{c+1}")' "$$CURRENT_VERSION"); \
	fi; \
	bash scripts/sync-versions.sh --check-version "$$NEW_VERSION"; \
	[ "$$(grep -c '^## \[Unreleased\]$$' ekodb_client/CHANGELOG.md)" = 1 ] || { echo 'Expected one ## [Unreleased] heading' >&2; exit 2; }; \
	sed -i.bak "s/^version = \"[^\"]*\"/version = \"$$NEW_VERSION\"/" ekodb_client/Cargo.toml; \
	rm -f ekodb_client/Cargo.toml.bak; \
	$(MAKE) --no-print-directory sync-versions; \
	for manifest in Cargo.toml ekodb-client-py/Cargo.toml examples/rust/Cargo.toml; do \
		if [ -f "$$manifest" ]; then $(CARGO) update --workspace --manifest-path "$$manifest" --offline >/dev/null; fi; \
	done; \
	for package in ekodb-client-ts examples/typescript examples/javascript; do \
		if [ -f "$$package/package-lock.json" ]; then npm --prefix "$$package" install --package-lock-only --ignore-scripts --offline --no-audit --no-fund >/dev/null; fi; \
	done; \
	release_date=$$(date -u +%Y-%m-%d); \
	sed -i.bak "s/^## \[Unreleased\]$$/## [$$NEW_VERSION] - $$release_date/" ekodb_client/CHANGELOG.md; \
	rm -f ekodb_client/CHANGELOG.md.bak; \
	if [ "$${NEW_VERSION#*-}" != "$$NEW_VERSION" ]; then prefix='pre-release '; else prefix=''; fi; \
	printf 'Suggested commit subject: chore(*): %sv%s\n' "$$prefix" "$$NEW_VERSION"

bump-client-py:
	@echo "🔢 $(CYAN)Bumping Python client version...$(RESET)"
	@CURRENT_VERSION=$$(grep '^version = ' ekodb-client-py/Cargo.toml | head -1 | cut -d'"' -f2); \
	echo ""; \
	read -p "Enter new version (e.g. current version: '$$CURRENT_VERSION'): " NEW_VERSION; \
	if [ -z "$$NEW_VERSION" ]; then \
		echo "$(RED)❌ No version provided$(RESET)"; \
		exit 1; \
	fi; \
	echo "Updating ekodb-client-py/Cargo.toml..."; \
	sed -i '' "s/^version = \"$$CURRENT_VERSION\"/version = \"$$NEW_VERSION\"/" ekodb-client-py/Cargo.toml; \
	echo "Updating ekodb-client-py/pyproject.toml..."; \
	sed -i '' "s/^version = \"$$CURRENT_VERSION\"/version = \"$$NEW_VERSION\"/" ekodb-client-py/pyproject.toml; \
	echo "$(GREEN)✅ Version bumped to $$NEW_VERSION$(RESET)"; \
	echo "$(YELLOW)💡 Files updated:$(RESET)"; \
	echo "  - ekodb-client-py/Cargo.toml"; \
	echo "  - ekodb-client-py/pyproject.toml"

deploy-client-rust:
	@./scripts/publish-rust.sh

# Python deployment (Linux + macOS + source). One publisher: deploy-all runs the
# same script.
deploy-client-py:
	@./scripts/publish-python.sh

deploy-client-py-simple: deploy-client-py

deploy-client-ts:
	@./scripts/publish-typescript.sh

deploy-client-kt:
	@echo "🟣 $(CYAN)Publishing Kotlin client to Maven Central...$(RESET)"
	@chmod +x scripts/publish-kotlin.sh
	@./scripts/publish-kotlin.sh

deploy-client-kotlin: deploy-client-kt

# Test targets - runs ALL unit tests across all client libraries
test: function-stage-contract-check example-parity-check doc-snippets-check kotlin-verification-check ensure-hooks test-hooks test-benchmarks test-example-env test-bump-version examples-ls-check build-python-client ensure-jvm
	@RUST_COUNT=0; TS_COUNT=0; PY_COUNT=0; KT_COUNT=0; \
	echo "🦀 $(CYAN)Running Rust client tests...$(RESET)"; \
	RUST_OUTPUT=$$($(CARGO) test -p ekodb_client 2>&1); RUST_STATUS=$$?; \
	echo "$$RUST_OUTPUT"; \
	RUST_COUNT=$$(echo "$$RUST_OUTPUT" | grep -E "^test result:" | grep -oE "[0-9]+ passed" | awk '{sum+=$$1} END {print sum}'); \
	if [ $$RUST_STATUS -ne 0 ]; then echo "❌ $(RED)Rust tests FAILED (exit $$RUST_STATUS)$(RESET)"; exit $$RUST_STATUS; fi; \
	echo "✅ $(GREEN)Rust tests complete!$(RESET)"; \
	echo "📘 $(CYAN)Running TypeScript client tests...$(RESET)"; \
	TS_OUTPUT=$$(cd $(CLIENT_TS_DIR) && npm test 2>&1); TS_STATUS=$$?; \
	echo "$$TS_OUTPUT"; \
	TS_COUNT=$$(echo "$$TS_OUTPUT" | sed 's/\x1b\[[0-9;]*m//g' | grep -oE "Tests\s+[0-9]+ passed" | grep -oE "[0-9]+" | head -1); \
	if [ $$TS_STATUS -ne 0 ]; then echo "❌ $(RED)TypeScript tests FAILED (exit $$TS_STATUS)$(RESET)"; exit $$TS_STATUS; fi; \
	echo "✅ $(GREEN)TypeScript tests complete!$(RESET)"; \
	echo "🐍 $(CYAN)Running Python client tests...$(RESET)"; \
	PY_OUTPUT=$$(cd $(CLIENT_PY_DIR) && $(VENV_PY) -m pytest tests/ -v 2>&1); PY_STATUS=$$?; \
	echo "$$PY_OUTPUT"; \
	PY_COUNT=$$(echo "$$PY_OUTPUT" | grep -oE "[0-9]+ passed" | grep -oE "[0-9]+"); \
	if [ $$PY_STATUS -ne 0 ]; then echo "❌ $(RED)Python tests FAILED (exit $$PY_STATUS)$(RESET)"; exit $$PY_STATUS; fi; \
	echo "✅ $(GREEN)Python tests complete!$(RESET)"; \
	echo "🟣 $(CYAN)Running Kotlin client tests...$(RESET)"; \
	(cd $(CLIENT_KT_DIR) && ./gradlew test --quiet); KT_STATUS=$$?; \
	KT_COUNT=$$(find $(CLIENT_KT_DIR)/build/test-results/test -name '*.xml' -exec grep -o "<testcase " {} \; 2>/dev/null | wc -l | tr -d ' '); \
	if [ $$KT_STATUS -ne 0 ]; then echo "❌ $(RED)Kotlin tests FAILED (exit $$KT_STATUS)$(RESET)"; exit $$KT_STATUS; fi; \
	echo "✅ $(GREEN)Kotlin tests complete!$(RESET)"; \
	echo ""; \
	echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"; \
	echo "✅ $(GREEN)All unit tests complete!$(RESET)"; \
	echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"; \
	RUST_COUNT=$${RUST_COUNT:-0}; TS_COUNT=$${TS_COUNT:-0}; PY_COUNT=$${PY_COUNT:-0}; KT_COUNT=$${KT_COUNT:-0}; \
	TOTAL=$$((RUST_COUNT + TS_COUNT + PY_COUNT + KT_COUNT)); \
	{ echo "# ekodb-client test inventory — generated by 'make test'; do NOT hand-edit."; \
	  echo "# Exact per-framework pass counts (Rust includes doc tests). 'make test-ls-check'"; \
	  echo "# checks presence, format and Total==sum only (run 'make test' to refresh). Help + CI read from this."; \
	  echo "Rust: $$RUST_COUNT"; echo "TypeScript: $$TS_COUNT"; echo "Python: $$PY_COUNT"; \
	  echo "Kotlin: $$KT_COUNT"; echo "Total: $$TOTAL"; } > $(TESTS_INVENTORY); \
	printf "  🦀 Rust:       %3d tests\n" "$$RUST_COUNT"; \
	printf "  📘 TypeScript: %3d tests\n" "$$TS_COUNT"; \
	printf "  🐍 Python:     %3d tests\n" "$$PY_COUNT"; \
	printf "  🟣 Kotlin:     %3d tests\n" "$$KT_COUNT"; \
	echo "  ─────────────────────"; \
	printf "  📊 Total:      %3d tests\n" "$$TOTAL"; \
	echo ""

# Regenerate the test inventory (runs the suites; `make test` does this as a
# side effect — this is just an explicit alias).
test-ls: test

# Prompt-to-Backend benchmark harness: stdlib unit and contract tests. They call
# no model and write to no database, so they are safe in CI.
test-benchmarks:
	@echo "📊 $(CYAN)Running benchmark harness tests (no live model or database calls)...$(RESET)"
	@python3 -m unittest discover -s benchmarks/prompt_to_backend/tests -t . -v
	@echo "✅ $(GREEN)Benchmark harness tests passed!$(RESET)"

# Sanity-check the committed inventory: present, all count lines, and the total
# equals the sum. (A full count check happens whenever `make test` regenerates
# it.) Cheap enough to run in CI without the toolchains.
test-ls-check: kotlin-verification-check
	@test -f $(TESTS_INVENTORY) || { echo "$(RED)$(TESTS_INVENTORY) missing — run 'make test'.$(RESET)"; exit 1; }
	@R=$$(awk -F': ' '/^Rust:/{print $$2}' $(TESTS_INVENTORY)); \
	 T=$$(awk -F': ' '/^TypeScript:/{print $$2}' $(TESTS_INVENTORY)); \
	 P=$$(awk -F': ' '/^Python:/{print $$2}' $(TESTS_INVENTORY)); \
	 K=$$(awk -F': ' '/^Kotlin:/{print $$2}' $(TESTS_INVENTORY)); \
	 TT=$$(awk -F': ' '/^Total:/{print $$2}' $(TESTS_INVENTORY)); \
	 if [ -z "$$R" ] || [ -z "$$T" ] || [ -z "$$P" ] || [ -z "$$K" ] || [ -z "$$TT" ]; then \
	   echo "$(RED)$(TESTS_INVENTORY) is malformed (missing a count line).$(RESET)"; exit 1; fi; \
	 S=$$((R + T + P + K)); \
	 if [ "$$S" != "$$TT" ]; then \
	   echo "$(RED)Inventory Total ($$TT) != sum of per-language ($$S) — run 'make test' to regenerate.$(RESET)"; exit 1; fi; \
	 echo "✅ $(GREEN)Test inventory OK (Total $$TT = $$R+$$T+$$P+$$K).$(RESET)"

function-stage-contract-check:
	@python3 scripts/check-function-stage-parity.py

test-rust: function-stage-contract-check doc-snippets-check
	@echo "🦀 $(CYAN)Running Rust client tests...$(RESET)"
	@$(CARGO) test -p ekodb_client
	@echo "✅ $(GREEN)Rust tests complete!$(RESET)"

test-typescript: function-stage-contract-check doc-snippets-check
	@echo "📘 $(CYAN)Running TypeScript client tests...$(RESET)"
	@cd $(CLIENT_TS_DIR) && npm test
	@echo "✅ $(GREEN)TypeScript tests complete!$(RESET)"

test-python: function-stage-contract-check doc-snippets-check build-python-client
	@echo "🐍 $(CYAN)Running Python client tests...$(RESET)"
	@cd $(CLIENT_PY_DIR) && $(VENV_PY) -m pytest tests/ -v
	@echo "✅ $(GREEN)Python tests complete!$(RESET)"

test-kotlin: function-stage-contract-check doc-snippets-check kotlin-verification-check ensure-jvm
	@echo "🟣 $(CYAN)Running Kotlin client tests...$(RESET)"
	@cd $(CLIENT_KT_DIR) && ./gradlew test --quiet
	@echo "✅ $(GREEN)Kotlin tests complete!$(RESET)"

test-ci: function-stage-contract-check example-parity-check
	@echo "🧪 $(CYAN)Running CI-safe tests (optimized for CI/CD pipelines)...$(RESET)"
	@echo "📦 $(CYAN)Testing ekodb_client...$(RESET)"
	$(CARGO) test -p ekodb_client --lib
	@echo "✅ $(GREEN)CI tests complete!$(RESET)"

# ============================================================================
# Integration Test Targets - Examples
# ============================================================================
#
# Example Structure:
#   - Direct API: Raw HTTP/WebSocket calls
#   - Client Library: Using language-specific client libraries
#
# Available targets:
# ============================================================================
# Example Tests
# ============================================================================
# Usage:
#   All examples:           make test-examples
#   Direct API only:        make test-examples-direct
#   Client libraries only:  make test-examples-client
#
# Per-language (both direct + client):
#   Rust:       make test-examples-rust     (or test-examples-rs)
#   Python:     make test-examples-python   (or test-examples-py)
#   Go:         make test-examples-go
#   TypeScript: make test-examples-typescript (or test-examples-ts)
#   JavaScript: make test-examples-javascript (or test-examples-js)
#
# Per-language direct or client only:
#   make test-examples-{language}-direct
#   make test-examples-{language}-client
# ============================================================================

# Run all examples (all languages, both direct and client, including transactions)
test-examples: examples-ls-check example-parity-check
	@echo "make test-examples" > examples/test-examples.md
	@set -o pipefail; source scripts/load-root-env.sh && \
		$(MAKE) --no-print-directory --silent test-examples-rust test-examples-python test-examples-go test-examples-typescript test-examples-javascript test-examples-kotlin test-examples-rag test-examples-swr test-examples-fcomp test-examples-subscribe 2>&1 | $(SCRUB_PATHS) | tee -a examples/test-examples.md
	@echo "✅ $(GREEN)All integration tests complete!$(RESET)"

# Run direct API examples (using raw HTTP/WebSocket calls, including transactions)
test-examples-direct: test-examples-rust-direct test-examples-python-direct test-examples-go-direct test-examples-javascript-direct
	@echo "✅ $(GREEN)Direct API examples complete!$(RESET)"

# Run client library examples (using language-specific clients)
test-examples-client: test-examples-rust-client test-examples-python-client test-examples-go-client test-examples-typescript-client test-examples-javascript-client test-examples-kotlin-client
	@echo "✅ $(GREEN)All client library examples complete!$(RESET)"

# Run transaction examples (all languages with direct API support)
test-examples-transactions: python-example-deps ensure-jvm
	@echo ""
	@echo "💳 $(CYAN)Running Transaction Examples (Direct API)...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "🐍 $(YELLOW)Python Transactions...$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) transactions.py
	@echo ""
	@echo "🔷 $(YELLOW)Go Transactions...$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run transactions.go
	@echo ""
	@echo "� $(YELLOW)JavaScript Transactions...$(RESET)"
	@cd examples/javascript && $(RUN_WITH_TIMEOUT) node transactions.js
	@echo ""
	@echo "🦀 $(YELLOW)Rust Transactions...$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example transactions --quiet
	@echo ""
	@echo "🟣 $(YELLOW)Kotlin Transactions...$(RESET)"
	@if [ -f .env ]; then . ./.env; fi && \
		{ JH=$$(/usr/libexec/java_home -v 17 2>/dev/null) && export JAVA_HOME=$$JH && export PATH=$$JH/bin:$$PATH || true; } && \
		cd examples/kotlin && API_BASE_URL=$$API_BASE_URL API_BASE_KEY=$$API_BASE_KEY $(RUN_WITH_TIMEOUT) ./gradlew run -PmainClass="io.ekodb.client.examples.ClientTransactionsKt" --quiet
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All transaction examples completed successfully!$(RESET)"

# ============================================================================
# Functions Examples (http_functions + crud_functions)
# ============================================================================
test-examples-functions: python-example-deps
	@echo ""
	@echo "📜 $(CYAN)Running Functions Examples (Direct API)...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "🐍 $(YELLOW)Python Functions (http_functions + crud_functions)...$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) http_functions.py && $(RUN_WITH_TIMEOUT) $(VENV_PY) crud_functions.py
	@echo ""
	@echo "🔷 $(YELLOW)Go Functions (http_functions + crud_functions)...$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run http_functions.go && $(RUN_WITH_TIMEOUT) go run crud_functions.go
	@echo ""
	@echo "📦 $(YELLOW)JavaScript Functions (http_functions + crud_functions)...$(RESET)"
	@cd examples/javascript && $(RUN_WITH_TIMEOUT) node http_functions.js && $(RUN_WITH_TIMEOUT) node crud_functions.js
	@echo ""
	@echo "🦀 $(YELLOW)Rust Functions (http_functions + crud_functions)...$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example http_functions --quiet && $(RUN_WITH_TIMEOUT) cargo run --example crud_functions --quiet
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All Functions examples completed successfully!$(RESET)"

# Run only CRUD Functions examples
test-examples-functions-crud: python-example-deps
	@echo ""
	@echo "📚 $(CYAN)Running CRUD Functions Examples (Direct API)...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "🐍 $(YELLOW)Python CRUD Functions...$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) crud_functions.py
	@echo ""
	@echo "🔷 $(YELLOW)Go CRUD Functions...$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run crud_functions.go
	@echo ""
	@echo "📦 $(YELLOW)JavaScript CRUD Functions...$(RESET)"
	@cd examples/javascript && $(RUN_WITH_TIMEOUT) node crud_functions.js
	@echo ""
	@echo "🦀 $(YELLOW)Rust CRUD Functions...$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example crud_functions --quiet
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All CRUD Functions examples completed successfully!$(RESET)"

# ============================================================================
# RAG Conversation System Examples
# ============================================================================
test-examples-rag:
	@echo "make test-examples-rag" > test-examples-rag.md
	@set -o pipefail; source scripts/load-root-env.sh && $(MAKE) --no-print-directory --silent run-rag-examples 2>&1 | $(SCRUB_PATHS) | tee -a test-examples-rag.md
	@echo "✅ $(GREEN)All RAG examples complete! Output saved to test-examples-rag.md$(RESET)"

run-rag-examples: build-python-client python-example-deps ensure-jvm
	@echo ""
	@echo "🤖 $(CYAN)RAG Conversation System Examples$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "$(YELLOW)Prerequisites:$(RESET)"
	@echo "  1. ekoDB server running (make run in ekodb/)"
	@echo "  2. OPENAI_API_KEY set in server environment"
	@echo "  3. API_BASE_URL and API_BASE_KEY exported in your shell"
	@echo ""
	@echo "$(CYAN)Building Rust client library...$(RESET)"
	@cd ekodb_client && cargo build --release --quiet
	@echo "✓ Rust client built"
	@echo ""
	@echo "✓ Python client built and installed into .venv (via build-python-client prerequisite)"
	@echo ""
	@echo "$(CYAN)Building TypeScript client library...$(RESET)"
	@cd ekodb-client-ts && npm run build --silent
	@echo "✓ TypeScript client built"
	@echo ""
	@echo "$(CYAN)Installing TypeScript client in examples...$(RESET)"
	@cd examples/typescript && npm install --silent
	@echo "✓ TypeScript client installed"
	@echo ""
	@echo "$(CYAN)Building TypeScript example...$(RESET)"
	@cd examples/typescript && npm run build --silent
	@echo "✓ TypeScript example built"
	@echo ""
	@echo "$(CYAN)Building Go client library...$(RESET)"
	@cd ../ekodb-client-go && go build -o /dev/null .
	@echo "✓ Go client built"
	@echo ""
	@echo "$(CYAN)Building Go RAG example...$(RESET)"
	@cd examples/go && go build -o /dev/null rag_conversation_system.go
	@echo "✓ Go example built"
	@echo ""
	@echo "$(CYAN)Building Kotlin client library...$(RESET)"
	@cd ekodb-client-kt && ./gradlew build -x test --quiet
	@echo "✓ Kotlin client built"
	@echo ""
	@echo "$(CYAN)Building Kotlin RAG example...$(RESET)"
	@cd examples/kotlin && ./gradlew build -PmainClass="io.ekodb.client.examples.RagConversationSystemKt" -x test --quiet
	@echo "✓ Kotlin example built"
	@echo ""
	@echo "$(CYAN)Running Rust RAG Example...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example rag_conversation_system --quiet
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Python RAG Example...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) rag_conversation_system.py
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running TypeScript RAG Example...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/typescript && $(RUN_WITH_TIMEOUT) node dist/rag_conversation_system.js
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Go RAG Example...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run rag_conversation_system.go
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Kotlin RAG Example...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/kotlin && if [ -f .env ]; then set -a && . ./.env && set +a; fi && $(RUN_WITH_TIMEOUT) ./gradlew run -PmainClass="io.ekodb.client.examples.RagConversationSystemKt" --quiet
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)RAG Examples Complete!$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "$(GREEN)What you just saw across 5 languages:$(RESET)"
	@echo "  ✓ Embeddings generated via ekoDB Functions"
	@echo "  ✓ Hybrid search (semantic + keyword)"
	@echo "  ✓ Text search with stemming"
	@echo "  ✓ Cross-conversation context retrieval"
	@echo "  ✓ Simple client helpers wrapping powerful AI"
	@echo ""
	@echo "$(CYAN)Mission: AI for All 🚀$(RESET) - Making RAG accessible to everyone!"
	@echo ""

# ============================================================================
# SWR (Stale-While-Revalidate) Edge Cache Examples
# ============================================================================
.PHONY: test-examples-swr test-examples-ts-swr test-examples-py-swr test-examples-go-swr test-examples-rust-swr test-examples-kt-swr

test-examples-swr:
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "🌐 $(CYAN)Testing SWR (Stale-While-Revalidate) Pattern Examples$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@source scripts/load-root-env.sh && $(MAKE) test-examples-ts-swr test-examples-py-swr test-examples-go-swr test-examples-rust-swr test-examples-kt-swr
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All SWR Examples Complete!$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "$(GREEN)What you just saw - ekoDB as Edge Cache:$(RESET)"
	@echo "  ✓ FindById → Check cache"
	@echo "  ✓ If/Else → Conditional execution"
	@echo "  ✓ HttpRequest → External API calls"
	@echo "  ✓ Insert with TTL → Auto-expiring cache"
	@echo "  ✓ Sub-millisecond cache hits"
	@echo "  ✓ No Redis, no CDN, no cache invalidation logic needed"
	@echo ""
	@echo "$(CYAN)Your DATABASE is your EDGE! 🚀$(RESET)"
	@echo ""

test-examples-ts-swr: build-typescript-client
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running TypeScript SWR Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/typescript && $(RUN_WITH_TIMEOUT) npx tsx client_swr_pattern.ts
	@cd examples/typescript && $(RUN_WITH_TIMEOUT) npx tsx client_edge_cache.ts
	@echo "✅ $(GREEN)TypeScript SWR examples complete!$(RESET)"

test-examples-py-swr: build-python-client python-example-deps
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Python SWR Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) swr_pattern.py
	@echo "✅ $(GREEN)Python SWR examples complete!$(RESET)"

test-examples-go-swr:
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Go SWR Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run swr_pattern.go
	@echo "✅ $(GREEN)Go SWR examples complete!$(RESET)"

test-examples-rust-swr: build-client
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Rust SWR Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example swr_pattern
	@echo "✅ $(GREEN)Rust SWR examples complete!$(RESET)"

test-examples-rust-fcomp: build-client
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Rust Function Composition Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example client_function_composition
	@echo "✅ $(GREEN)Rust function composition examples complete!$(RESET)"

test-examples-rs-fcomp: test-examples-rust-fcomp

# ============================================================================
# Function Composition Examples (CallFunction)
# ============================================================================
.PHONY: test-examples-fcomp test-examples-ts-fcomp test-examples-py-fcomp test-examples-go-fcomp test-examples-js-fcomp test-examples-kt-fcomp

test-examples-fcomp:
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "🔗 $(CYAN)Testing Function Composition Examples$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@source scripts/load-root-env.sh && $(MAKE) test-examples-rust-fcomp test-examples-ts-fcomp test-examples-py-fcomp test-examples-go-fcomp test-examples-js-fcomp
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All Function Composition Examples Complete!$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "$(GREEN)What you just saw - CallFunction composability:$(RESET)"
	@echo "  ✓ Reusable Function building blocks"
	@echo "  ✓ Functions calling other Functions"
	@echo "  ✓ Clean SWR patterns via composition"
	@echo "  ✓ Multi-level nesting (arbitrary depth)"
	@echo "  ✓ No code duplication"
	@echo "  ✓ Single source of truth"
	@echo ""
	@echo "$(CYAN)Build complex workflows from simple pieces! 🚀$(RESET)"
	@echo ""

test-examples-ts-fcomp: build-typescript-client
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running TypeScript Function Composition Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/typescript && $(RUN_WITH_TIMEOUT) npx tsx client_function_composition.ts
	@echo "✅ $(GREEN)TypeScript function composition examples complete!$(RESET)"

test-examples-py-fcomp: build-python-client python-example-deps
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Python Function Composition Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) client_function_composition.py
	@echo "✅ $(GREEN)Python function composition examples complete!$(RESET)"

test-examples-go-fcomp:
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Go Function Composition Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run client_function_composition.go
	@echo "✅ $(GREEN)Go function composition examples complete!$(RESET)"

test-examples-js-fcomp: build-javascript-client
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running JavaScript Function Composition Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/javascript && $(RUN_WITH_TIMEOUT) node client_function_composition.js
	@echo "✅ $(GREEN)JavaScript function composition examples complete!$(RESET)"

test-examples-kt-fcomp: ensure-jvm
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Kotlin Function Composition Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@if [ -f .env ]; then \
		. ./.env && \
		{ JH=$$(/usr/libexec/java_home -v 17 2>/dev/null) && export JAVA_HOME=$$JH && export PATH=$$JH/bin:$$PATH || true; } && \
		cd examples/kotlin && \
		API_BASE_URL=$$API_BASE_URL WS_BASE_URL=$$WS_BASE_URL API_BASE_KEY=$$API_BASE_KEY $(RUN_WITH_TIMEOUT) ./gradlew run -PmainClass=io.ekodb.client.examples.ClientFunctionCompositionKt --no-daemon; \
	else \
		echo "$(RED)✗ .env file not found$(RESET)"; \
		exit 1; \
	fi
	@echo "✅ $(GREEN)Kotlin function composition examples complete!$(RESET)"

test-examples-kt-swr: ensure-jvm
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(CYAN)Running Kotlin SWR Examples...$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@if [ -f .env ]; then \
		. ./.env && \
		{ JH=$$(/usr/libexec/java_home -v 17 2>/dev/null) && export JAVA_HOME=$$JH && export PATH=$$JH/bin:$$PATH || true; } && \
		cd examples/kotlin && \
		API_BASE_URL=$$API_BASE_URL WS_BASE_URL=$$WS_BASE_URL API_BASE_KEY=$$API_BASE_KEY $(RUN_WITH_TIMEOUT) ./gradlew run -PmainClass=io.ekodb.client.examples.SwrPatternKt --no-daemon; \
	else \
		echo "$(RED)✗ .env file not found$(RESET)"; \
		exit 1; \
	fi
	@echo "✅ $(GREEN)Kotlin SWR examples complete!$(RESET)"

# ============================================================================
# TTL Verification Tests (verify TTL expiration actually works)
# ============================================================================
.PHONY: test-examples-ttl test-examples-ttl-rust test-examples-ttl-go test-examples-ttl-js test-examples-ttl-py test-examples-ttl-ts

test-examples-ttl:
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "⏰ $(CYAN)TTL Expiration Verification Tests$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "$(YELLOW)These tests VERIFY that TTL expiration actually works by:$(RESET)"
	@echo "  1. Inserting documents with short TTL (3 seconds)"
	@echo "  2. Verifying documents exist immediately"
	@echo "  3. Waiting for TTL to expire"
	@echo "  4. Verifying documents are GONE"
	@echo ""
	@$(MAKE) test-examples-ttl-rust test-examples-ttl-go test-examples-ttl-js test-examples-ttl-py test-examples-ttl-ts
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All TTL Verification Tests Passed!$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"

test-examples-ttl-rust: build-client
	@echo ""
	@echo "🦀 $(YELLOW)Rust TTL Verification Tests...$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example ttl_expiration_test
	@echo "✅ $(GREEN)Rust TTL tests complete!$(RESET)"

test-examples-ttl-go:
	@echo ""
	@echo "🔷 $(YELLOW)Go TTL Verification Tests...$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run document_ttl.go
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run websocket_ttl.go
	@echo "✅ $(GREEN)Go TTL tests complete!$(RESET)"

test-examples-ttl-js:
	@echo ""
	@echo "📦 $(YELLOW)JavaScript TTL Verification Tests...$(RESET)"
	@cd examples/javascript && $(RUN_WITH_TIMEOUT) node document_ttl.js
	@cd examples/javascript && $(RUN_WITH_TIMEOUT) node websocket_ttl.js
	@echo "✅ $(GREEN)JavaScript TTL tests complete!$(RESET)"

test-examples-ttl-py: build-python-client python-example-deps
	@echo ""
	@echo "🐍 $(YELLOW)Python TTL Verification Tests...$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) document_ttl.py
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) websocket_ttl.py
	@echo "✅ $(GREEN)Python TTL tests complete!$(RESET)"

test-examples-ttl-ts: build-typescript-client
	@echo ""
	@echo "📘 $(YELLOW)TypeScript TTL Verification Tests...$(RESET)"
	@cd examples/typescript && $(RUN_WITH_TIMEOUT) npx tsx ttl_expiration_test.ts
	@echo "✅ $(GREEN)TypeScript TTL tests complete!$(RESET)"

# ============================================================================
# WebSocket Subscription Tests (real-time mutation notifications)
# ============================================================================
.PHONY: test-examples-subscribe test-examples-subscribe-rust test-examples-subscribe-go test-examples-subscribe-py test-examples-subscribe-ts test-examples-subscribe-kt

test-examples-subscribe:
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📡 $(CYAN)WebSocket Subscription Tests$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo ""
	@echo "$(YELLOW)These tests verify real-time WebSocket subscriptions by:$(RESET)"
	@echo "  1. Authenticating and connecting via WebSocket"
	@echo "  2. Subscribing to a collection"
	@echo "  3. Inserting records via REST to trigger notifications"
	@echo "  4. Verifying MutationNotification push messages arrive"
	@echo "  5. Unsubscribing and cleaning up"
	@echo ""
	@source scripts/load-root-env.sh && $(MAKE) test-examples-subscribe-rust test-examples-subscribe-go test-examples-subscribe-py test-examples-subscribe-ts test-examples-subscribe-kt
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "✅ $(GREEN)All WebSocket Subscription Tests Passed!$(RESET)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"

test-examples-subscribe-rust: build-client
	@echo ""
	@echo "🦀 $(YELLOW)Rust WebSocket Subscription Test...$(RESET)"
	@cd examples/rust && $(RUN_WITH_TIMEOUT) cargo run --example client_websocket_subscribe
	@echo "✅ $(GREEN)Rust subscription test complete!$(RESET)"

test-examples-subscribe-go:
	@echo ""
	@echo "🔷 $(YELLOW)Go WebSocket Subscription Test...$(RESET)"
	@cd examples/go && $(RUN_WITH_TIMEOUT) go run client_websocket_subscribe.go
	@echo "✅ $(GREEN)Go subscription test complete!$(RESET)"

test-examples-subscribe-py: python-example-deps
	@echo ""
	@echo "🐍 $(YELLOW)Python WebSocket Subscription Test...$(RESET)"
	@cd examples/python && $(RUN_WITH_TIMEOUT) $(VENV_PY) client_websocket_subscribe.py
	@echo "✅ $(GREEN)Python subscription test complete!$(RESET)"

test-examples-subscribe-ts: build-typescript-client
	@echo ""
	@echo "📘 $(YELLOW)TypeScript WebSocket Subscription Test...$(RESET)"
	@cd examples/typescript && $(RUN_WITH_TIMEOUT) npx tsx client_websocket_subscribe.ts
	@echo "✅ $(GREEN)TypeScript subscription test complete!$(RESET)"

test-examples-subscribe-kt: ensure-jvm
	@echo ""
	@echo "🟣 $(YELLOW)Kotlin WebSocket Subscription Test...$(RESET)"
	@if [ -f .env ]; then \
		. ./.env && \
		{ JH=$$(/usr/libexec/java_home -v 17 2>/dev/null) && export JAVA_HOME=$$JH && export PATH=$$JH/bin:$$PATH || true; } && \
		cd examples/kotlin && \
		API_BASE_URL=$$API_BASE_URL WS_BASE_URL=$$WS_BASE_URL API_BASE_KEY=$$API_BASE_KEY $(RUN_WITH_TIMEOUT) ./gradlew run -PmainClass=io.ekodb.client.examples.ClientWebsocketSubscribeKt --no-daemon; \
	else \
		echo "$(RED)✗ .env file not found$(RESET)"; \
		exit 1; \
	fi
	@echo "✅ $(GREEN)Kotlin subscription test complete!$(RESET)"

# ============================================================================
# Rust Examples (both direct + client)
# ============================================================================
test-examples-rust:
	@echo "make test-examples-rust" > examples/rust/test-examples-rs.md
	@set -o pipefail; $(MAKE) --no-print-directory --silent test-examples-rust-direct test-examples-rust-client 2>&1 | $(SCRUB_PATHS) | tee -a examples/rust/test-examples-rs.md
	@echo "✅ $(GREEN)All Rust integration tests complete!$(RESET)"

test-examples-rs: test-examples-rust
test-examples-rs-direct: test-examples-rust-direct
test-examples-rs-client: test-examples-rust-client

test-examples-rust-direct:
	@echo "🧪 $(CYAN)Running Rust examples (direct HTTP/WebSocket)...$(RESET)"
	@source scripts/load-root-env.sh && cd examples/rust && \
		for example in simple_crud simple_websocket batch_operations kv_operations collection_management document_ttl websocket_ttl http_functions transactions; do \
			$(RUN_WITH_TIMEOUT) cargo run --example "$$example" || exit $$?; \
		done
	@echo "✅ $(GREEN)Rust direct examples complete!$(RESET)"

# ============================================================================
# Python Examples (both direct + client)
# ============================================================================
test-examples-python:
	@echo "make test-examples-python" > examples/python/text-examples-py.md
	@set -o pipefail; $(MAKE) --no-print-directory --silent test-examples-python-direct test-examples-python-client 2>&1 | $(SCRUB_PATHS) | tee -a examples/python/text-examples-py.md
	@echo "✅ $(GREEN)All Python integration tests complete!$(RESET)"

test-examples-py: test-examples-python
test-examples-py-direct: test-examples-python-direct
test-examples-py-client: test-examples-python-client

test-examples-python-direct: build-python-client python-example-deps
	@echo "🧪 $(CYAN)Running Python examples (direct HTTP/WebSocket)...$(RESET)"
	@source scripts/load-root-env.sh && cd examples/python && $(VENV_PY) test_runner.py
	@echo "✅ $(GREEN)Python direct examples complete!$(RESET)"

# Create the project-local .venv if missing (portable across macOS and Ubuntu)
venv:
	@if [ ! -d .venv ]; then \
		python3 -m venv .venv || { \
			rm -rf .venv; \
			echo "$(RED)Could not create .venv — Python's venv module is unavailable.$(RESET)"; \
			echo "$(YELLOW)  Ubuntu/Debian: sudo apt install python3-venv$(RESET)"; \
			echo "$(YELLOW)  macOS:         brew install python (or use the python.org installer)$(RESET)"; \
			exit 1; \
		}; \
	fi

# Ensure third-party deps required to RUN the Python examples are present in .venv.
# Canonical list lives in examples/requirements.txt (which excludes ekodb_client —
# that is installed separately from source by build-python-client).
python-example-deps: venv
	@echo "📦 $(CYAN)Ensuring Python example dependencies in .venv...$(RESET)"
	@$(VENV_PY) -m pip install --quiet -r examples/requirements.txt

# Verify a Java 17+ runtime is available to launch Gradle (the wrapper is pinned to
# Gradle 9.7.1, which requires JDK 17+ to run). The JDK 17 *toolchain* used to compile
# is auto-provisioned by the foojay plugin (settings.gradle.kts); this checks the
# launcher JVM, which must already exist on a fresh machine.
ensure-jvm:
	@JAVA_CMD=""; \
	if command -v java >/dev/null 2>&1; then JAVA_CMD=java; \
	elif [ -n "$$JAVA_HOME" ] && [ -x "$$JAVA_HOME/bin/java" ]; then JAVA_CMD="$$JAVA_HOME/bin/java"; fi; \
	if [ -z "$$JAVA_CMD" ]; then \
		echo "$(RED)No Java runtime found — Gradle needs a JVM to launch.$(RESET)"; \
		echo "$(YELLOW)  Ubuntu/Debian: sudo apt install openjdk-17-jdk$(RESET)"; \
		echo "$(YELLOW)  macOS:         brew install openjdk@17$(RESET)"; \
		exit 1; \
	fi; \
	VER=$$("$$JAVA_CMD" -version 2>&1 | awk -F'"' '/version/ {print $$2; exit}'); \
	MAJOR=$${VER%%.*}; \
	if [ "$$MAJOR" = "1" ]; then MAJOR=$$(echo "$$VER" | cut -d. -f2); fi; \
	case "$$MAJOR" in ''|*[!0-9]*) MAJOR=0 ;; esac; \
	if [ "$$MAJOR" -lt 17 ]; then \
		echo "$(RED)Java 17+ is required to run Gradle 9.7.1 (found '$$VER').$(RESET)"; \
		echo "$(YELLOW)  Ubuntu/Debian: sudo apt install openjdk-17-jdk$(RESET)"; \
		echo "$(YELLOW)  macOS:         brew install openjdk@17$(RESET)"; \
		exit 1; \
	fi

# Verify the Rust toolchain (cargo) is available — maturin compiles the native
# Python extension with it, so building the wheel fails without it.
ensure-cargo:
	@command -v cargo >/dev/null 2>&1 || { \
		echo "$(RED)Rust toolchain not found — maturin needs cargo to build the native extension.$(RESET)"; \
		echo "$(YELLOW)  Install via rustup (recommended, all platforms): https://rustup.rs$(RESET)"; \
		echo "$(YELLOW)  Ubuntu/Debian alt: sudo apt install cargo$(RESET)"; \
		exit 1; \
	}

# Verify the language toolchains the build needs are installed, with OS-specific
# guidance when something is missing. Makes a from-scratch machine fail fast and clear.
check-toolchains:
	@MISSING=""; \
	for tool in cargo python3 npm go; do \
		command -v $$tool >/dev/null 2>&1 || MISSING="$$MISSING $$tool"; \
	done; \
	if [ -n "$$MISSING" ]; then \
		echo "$(RED)Missing required toolchain(s):$$MISSING$(RESET)"; \
		if [ "$$(uname)" = "Darwin" ]; then \
			echo "$(YELLOW)  macOS (Homebrew): brew install rust python node go$(RESET)"; \
		else \
			echo "$(YELLOW)  Ubuntu/Debian:    sudo apt install python3 python3-venv npm golang-go$(RESET)"; \
			echo "$(YELLOW)  Rust:             install via rustup — https://rustup.rs$(RESET)"; \
		fi; \
		exit 1; \
	fi
	@echo "✅ $(GREEN)All required toolchains present.$(RESET)"

build-python-client: venv ensure-cargo
	@echo "🐍 $(CYAN)Building Python client package...$(RESET)"
	@echo "🔧 $(CYAN)Ensuring maturin is available in .venv...$(RESET)"
	@$(VENV_PY) -m pip install --quiet --upgrade maturin || { \
		echo "$(RED)Failed to install maturin into .venv$(RESET)"; \
		exit 1; \
	}
	@echo "🔨 $(CYAN)Building wheel...$(RESET)"
	@cd ekodb-client-py && $(VENV_PY) -m maturin build --release $(if $(PYTHON_FEATURES),--features "$(PYTHON_FEATURES)")
	@echo "📦 $(CYAN)Installing Python wheel into .venv...$(RESET)"
	@WHEEL=$$(ls -t ekodb-client-py/target/wheels/*.whl | head -1); \
	if [ -n "$$WHEEL" ]; then \
		$(VENV_PY) -m pip install --force-reinstall "$$WHEEL"; \
	else \
		echo "$(RED)No compatible wheel found for current platform$(RESET)"; \
		exit 1; \
	fi
	@echo "🧪 $(CYAN)Ensuring test dependencies (pytest) in .venv...$(RESET)"
	@$(VENV_PY) -m pip install --quiet pytest pytest-asyncio
	@echo "✅ $(GREEN)Python client package built and installed!$(RESET)"

# ============================================================================
# Go Examples (both direct + client)
# ============================================================================
test-examples-go:
	@echo "make test-examples-go" > examples/go/test-examples-go.md
	@set -o pipefail; $(MAKE) --no-print-directory --silent test-examples-go-direct test-examples-go-client 2>&1 | $(SCRUB_PATHS) | tee -a examples/go/test-examples-go.md
	@echo "✅ $(GREEN)All Go integration tests complete!$(RESET)"

test-examples-go-direct:
	@echo "🧪 $(CYAN)Running Go examples (direct HTTP/WebSocket)...$(RESET)"
	@source scripts/load-root-env.sh && cd examples/go && go run test_runner.go
	@echo "✅ $(GREEN)Go direct examples complete!$(RESET)"

# ============================================================================
# TypeScript Examples (client only - no direct examples)
# ============================================================================
test-examples-typescript:
	@echo "make test-examples-typescript" > examples/typescript/test-examples-ts.md
	@set -o pipefail; $(MAKE) --no-print-directory --silent test-examples-typescript-client 2>&1 | $(SCRUB_PATHS) | tee -a examples/typescript/test-examples-ts.md
	@echo "✅ $(GREEN)All TypeScript integration tests complete!$(RESET)"

test-examples-ts: test-examples-typescript
test-examples-ts-client: test-examples-typescript-client

build-typescript-client:
	@echo "📦 $(CYAN)Building TypeScript client library...$(RESET)"
	@cd ekodb-client-ts && npm install && npm run build
	@echo "✅ $(GREEN)TypeScript client built!$(RESET)"

# JavaScript uses the TypeScript client (npm package)
build-javascript-client: build-typescript-client

# ============================================================================
# JavaScript Examples (both direct + client)
# ============================================================================
test-examples-javascript:
	@echo "make test-examples-javascript" > examples/javascript/test-examples-js.md
	@set -o pipefail; $(MAKE) --no-print-directory --silent test-examples-javascript-direct test-examples-javascript-client 2>&1 | $(SCRUB_PATHS) | tee -a examples/javascript/test-examples-js.md
	@echo "✅ $(GREEN)All JavaScript integration tests complete!$(RESET)"

test-examples-js: test-examples-javascript
test-examples-js-direct: test-examples-javascript-direct
test-examples-js-client: test-examples-javascript-client

test-examples-javascript-direct:
	@echo "🧪 $(CYAN)Running JavaScript examples (direct HTTP/WebSocket)...$(RESET)"
	@source scripts/load-root-env.sh && cd examples/javascript && npm install && node test-runner.js
	@echo "✅ $(GREEN)JavaScript direct examples complete!$(RESET)"

# ============================================================================
# Kotlin Examples (client + transactions)
# ============================================================================
test-examples-kt: test-examples-kotlin

build-kotlin-client: ensure-jvm
	@echo "🟣 $(CYAN)Building Kotlin client library...$(RESET)"
	@cd ekodb-client-kt && { JH=$$(/usr/libexec/java_home -v 17 2>/dev/null) && export JAVA_HOME=$$JH && export PATH=$$JH/bin:$$PATH || true; } && ./gradlew build --no-daemon
	@echo "✅ $(GREEN)Kotlin client built!$(RESET)"

# Clean targets
clean:
	@echo "🧹 $(YELLOW)Cleaning build artifacts...$(RESET)"
	$(CARGO) clean
	@echo "✅ $(GREEN)Clean complete!$(RESET)"

# Development targets
check:
	@echo "📋 $(CYAN)Running cargo check...$(RESET)"
	$(CARGO) check
	@echo "✅ $(GREEN)Check complete!$(RESET)"

# Format all code (Rust + Python + Go + TypeScript + Markdown) - this is the main formatting target
fmt: sync-versions examples-ls examples-ls-badge fmt-rust fmt-python fmt-go fmt-typescript fmt-md
	@# Last, after every formatter: the formatters rewrite the samples in the
	@# documents and the copies made from them, and the copies must match.
	@$(MAKE) --no-print-directory doc-snippets
	@echo "✅ $(GREEN)All formatting complete!$(RESET)"

# Propagate the Rust source-of-truth version to every client manifest and README
# install snippet. Non-interactive and idempotent (see scripts/sync-versions.sh),
# so it is safe as a `fmt` prerequisite: a synced tree is unchanged and any drift
# surfaces as a diff. To CHANGE the version, edit ekodb_client/Cargo.toml or run
# the interactive `make bump-version`, then `make fmt`.
sync-versions:
	@chmod +x scripts/sync-versions.sh
	@./scripts/sync-versions.sh

# Format all Rust code (client + examples)
fmt-rust: fmt-rust-client fmt-rust-examples
	@echo "✅ $(GREEN)All Rust formatting complete!$(RESET)"

# Format individual Rust projects
fmt-rust-client:
	@echo "🖌️  $(CYAN)Formatting ekodb_client...$(RESET)"
	@cd ekodb_client && cargo fmt
	@cd ekodb-client-py && cargo fmt
	@echo "✅ $(GREEN)ekodb_client formatted!$(RESET)"

fmt-rust-examples:
	@echo "🖌️  $(CYAN)Formatting Rust examples...$(RESET)"
	@cd examples/rust && cargo fmt
	@echo "✅ $(GREEN)Rust examples formatted!$(RESET)"

# Format Python code (client + examples)
fmt-python: venv
	@echo "🐍 $(CYAN)Formatting Python code...$(RESET)"
	@if ! $(VENV_PY) -m black --version >/dev/null 2>&1; then \
		echo "$(YELLOW)Installing black into the project virtual environment...$(RESET)"; \
		$(VENV_PY) -m pip install --quiet 'black>=26.10.1'; \
	fi
	@$(VENV_PY) -m black ekodb-client-py/ examples/python/ benchmarks/ --line-length 88 --exclude 'target|venv|\.venv|test_env'
	@echo "✅ $(GREEN)Python formatting complete with project-local black!$(RESET)"

# Format Go code (client + examples)
fmt-go:
	@echo "🔷 $(CYAN)Formatting Go code...$(RESET)"
	@if command -v gofmt > /dev/null; then \
		gofmt -w examples/go/; \
		echo "✅ $(GREEN)Go formatting complete with gofmt!$(RESET)"; \
		echo "💡 $(YELLOW)Note: Go client is in separate repo: github.com/ekoDB/ekodb-client-go$(RESET)"; \
	else \
		echo "$(YELLOW)gofmt not found. Please install Go.$(RESET)"; \
	fi

# Format TypeScript/JavaScript code (client + examples)
fmt-typescript:
	@echo "📘 $(CYAN)Formatting TypeScript/JavaScript code...$(RESET)"
	@if command -v prettier > /dev/null; then \
		prettier --write "ekodb-client-ts/**/*.{ts,js,json}" "examples/typescript/**/*.{ts,js,json}" --ignore-path .gitignore; \
		echo "✅ $(GREEN)TypeScript/JavaScript formatting complete!$(RESET)"; \
	else \
		echo "$(YELLOW)prettier not found. Installing...$(RESET)"; \
		if command -v npm > /dev/null; then \
			npm install -g prettier; \
			prettier --write "ekodb-client-ts/**/*.{ts,js,json}" "examples/typescript/**/*.{ts,js,json}" --ignore-path .gitignore; \
			echo "✅ $(GREEN)prettier installed and TypeScript formatting complete!$(RESET)"; \
		else \
			echo "$(RED)npm not found. Please install Node.js and npm$(RESET)"; \
		fi; \
	fi

fmt-md:
	@echo "📝 $(CYAN)Formatting Markdown files...$(RESET)"
	@if command -v prettier > /dev/null; then \
		prettier --write "**/*.md" --prose-wrap always --print-width 80; \
		echo "✅ $(GREEN)Markdown formatting complete!$(RESET)"; \
	elif command -v markdownlint > /dev/null; then \
		find . -name "*.md" -not -path "./target/*" -not -path "./node_modules/*" -not -name "test-examples*.md" -exec markdownlint --fix {} \; 2>/dev/null || true; \
		echo "✅ $(GREEN)Markdown formatting complete with markdownlint!$(RESET)"; \
	else \
		echo "$(YELLOW)No markdown formatter found. Installing prettier...$(RESET)"; \
		if command -v npm > /dev/null; then \
			npm install -g prettier; \
			prettier --write "**/*.md" --prose-wrap always --print-width 80; \
			echo "✅ $(GREEN)Prettier installed and markdown formatting complete!$(RESET)"; \
		else \
			echo "$(RED)npm not found. Please install Node.js and npm, or install prettier/markdownlint manually$(RESET)"; \
			echo "$(YELLOW)Alternative: Install with 'npm install -g prettier' or 'npm install -g markdownlint-cli'$(RESET)"; \
		fi; \
	fi

# Alias for fmt - formats everything (Rust + Markdown + examples)
format: fmt

# ============================================================================
# Linting
# ============================================================================

# Lint all code
lint: lint-rust lint-typescript lint-python lint-kotlin
	@echo "✅ $(GREEN)All linting complete!$(RESET)"

# Rust: clippy
lint-rust:
	@echo "🦀 $(CYAN)Running clippy on Rust client...$(RESET)"
	$(CARGO) clippy --all-targets -- -D warnings
	@echo "✅ $(GREEN)Rust lint complete!$(RESET)"

# TypeScript: tsc --noEmit (catches unused imports, type errors)
lint-typescript:
	@echo "📘 $(CYAN)Running TypeScript lint...$(RESET)"
	@cd ekodb-client-ts && npm run lint
	@echo "✅ $(GREEN)TypeScript lint complete!$(RESET)"

# Python: ruff (catches unused imports, style issues)
# The pinned ruff version, sourced from ekodb-client-py/pyproject.toml [dev] so
# there is one source of truth. `ensure-ruff` installs exactly that version into
# .venv on demand, so `make lint` provisions its own linter and can never
# silently skip Python lint — mirroring the Go repos' `ensure-golangci-lint` and
# this Makefile's `ensure-jvm` preflight, and giving local == CI for free.
RUFF_VERSION := $(shell if [ -f "$(CLIENT_PY_DIR)/pyproject.toml" ]; then grep -oE 'ruff==[0-9.]+' "$(CLIENT_PY_DIR)/pyproject.toml" | head -1 | cut -d= -f3; fi)

ensure-ruff: venv
	@if [ -z "$(RUFF_VERSION)" ]; then \
		echo "❌ $(RED)Could not read the pinned ruff version from $(CLIENT_PY_DIR)/pyproject.toml [dev].$(RESET)"; \
		echo "$(YELLOW)   Expected a line like: ruff==X.Y.Z$(RESET)"; exit 1; \
	fi
	@if ! $(VENV_PY) -m ruff --version 2>/dev/null | grep -qwF "$(RUFF_VERSION)"; then \
		echo "📦 $(YELLOW)Installing ruff $(RUFF_VERSION) into .venv...$(RESET)"; \
		$(VENV_PY) -m pip install --quiet "ruff==$(RUFF_VERSION)"; \
	fi

lint-python: ensure-ruff
	@echo "🐍 $(CYAN)Running Python lint (ruff $(RUFF_VERSION), pinned)...$(RESET)"
	@$(VENV_PY) -m ruff check $(CLIENT_PY_DIR)/python/ $(CLIENT_PY_DIR)/tests/ benchmarks/
	@echo "✅ $(GREEN)Python lint complete!$(RESET)"

# Kotlin: ktlint (relaxed ruleset in ekodb-client-kt/.editorconfig; engine
# version pinned in build.gradle.kts). `ktlintFormat` autofixes.
lint-kotlin: kotlin-verification-check ensure-jvm
	@echo "🟣 $(CYAN)Running ktlint on Kotlin client...$(RESET)"
	@cd $(CLIENT_KT_DIR) && ./gradlew ktlintCheck --console=plain
	@echo "✅ $(GREEN)Kotlin lint complete!$(RESET)"

# ============================================================================
# Lint auto-fix
# ============================================================================

# Apply every linter's auto-fixes across all languages, then run `make lint` to
# verify and `make fmt` to format. NOTE: not everything is auto-fixable, e.g.
# ruff E402 (import not at top of file) and `tsc` type errors need a manual edit;
# `make lint` will still flag those, so always run it afterwards.
lint-fix: lint-fix-rust lint-fix-python lint-fix-kotlin lint-fix-typescript
	@echo "✅ $(GREEN)Lint auto-fixes applied. Run 'make lint' to verify (some issues are not auto-fixable) and 'make fmt' to format.$(RESET)"

lint-fix-rust:
	@echo "🦀 $(CYAN)Auto-fixing Rust (clippy --fix)...$(RESET)"
	$(CARGO) clippy --all-targets --fix --allow-dirty --allow-staged
	@echo "✅ $(GREEN)Rust lint-fix complete!$(RESET)"

lint-fix-python: ensure-ruff
	@echo "🐍 $(CYAN)Auto-fixing Python (ruff check --fix, $(RUFF_VERSION))...$(RESET)"
	-@$(VENV_PY) -m ruff check --fix $(CLIENT_PY_DIR)/python/ $(CLIENT_PY_DIR)/tests/ benchmarks/
	@echo "💡 $(YELLOW)Note: some ruff rules (e.g. E402 import-not-at-top) are NOT auto-fixable; run 'make lint-python' to see what remains.$(RESET)"
	@echo "✅ $(GREEN)Python lint-fix complete!$(RESET)"

lint-fix-kotlin: ensure-jvm
	@echo "🟣 $(CYAN)Auto-fixing Kotlin (ktlintFormat)...$(RESET)"
	@cd $(CLIENT_KT_DIR) && ./gradlew ktlintFormat --console=plain
	@echo "✅ $(GREEN)Kotlin lint-fix complete!$(RESET)"

# TypeScript lint is `tsc --noEmit` (type checking) and has no auto-fixer;
# type errors need a manual edit. Formatting (prettier) is handled by `make fmt`,
# so lint-fix leaves TS alone rather than reformatting unrelated files.
lint-fix-typescript:
	@echo "📘 $(YELLOW)TypeScript lint is type-only (tsc); nothing to auto-fix. Run 'make lint-typescript' for type errors and 'make fmt' to format.$(RESET)"

# Install all client libraries
install: check-toolchains install-rust install-python install-typescript install-go
	@echo "✅ $(GREEN)All client libraries installed!$(RESET)"

# Install individual client libraries
install-rust:
	@echo "🦀 $(CYAN)Installing Rust client...$(RESET)"
	@cd ekodb_client && cargo build --release
	@echo "✅ $(GREEN)Rust client installed!$(RESET)"

install-python: venv ensure-cargo
	@echo "🐍 $(CYAN)Installing Python client...$(RESET)"
	@echo "🔧 $(CYAN)Ensuring maturin is available in .venv...$(RESET)"
	@$(VENV_PY) -m pip install --quiet --upgrade maturin || { \
		echo "$(RED)Failed to install maturin into .venv$(RESET)"; \
		exit 1; \
	}
	@echo "🔨 $(CYAN)Building wheel...$(RESET)"
	@cd ekodb-client-py && $(VENV_PY) -m maturin build --release
	@echo "📦 $(CYAN)Installing Python wheel into .venv...$(RESET)"
	@WHEEL=$$(ls -t ekodb-client-py/target/wheels/*.whl | head -1); \
	if [ -n "$$WHEEL" ]; then \
		$(VENV_PY) -m pip install --force-reinstall "$$WHEEL"; \
	else \
		echo "$(RED)No compatible wheel found for current platform$(RESET)"; \
		exit 1; \
	fi
	@echo "✅ $(GREEN)Python client installed! Activate with: $(CYAN)source .venv/bin/activate$(RESET)"

install-typescript:
	@echo "📘 $(CYAN)Installing TypeScript client...$(RESET)"
	@cd ekodb-client-ts && npm install && npm run build
	@echo "✅ $(GREEN)TypeScript client installed!$(RESET)"

install-go:
	@echo "🔷 $(CYAN)Installing Go example dependencies...$(RESET)"
	@cd examples/go && go mod download
	@echo "✅ $(GREEN)Go example dependencies installed!$(RESET)"
	@echo "💡 $(YELLOW)Note: Go client is in separate repo: github.com/ekoDB/ekodb-client-go$(RESET)"

setup:
	@echo "🛠️  $(CYAN)Setting up the project...$(RESET)"
	cargo fetch
	cargo check
	@mkdir -p logs
	@if [ ! -f ".env" ] && [ -f ".env.example" ]; then \
		cp .env.example .env; \
		echo "$(YELLOW)Created .env from .env.example$(RESET)"; \
	fi
	@echo "✅ $(GREEN)Setup complete!$(RESET)"

install-hooks:
	@echo "🪝 $(CYAN)Installing Git hooks...$(RESET)"
	install -m 755 scripts/pre-commit .git/hooks/pre-commit
	@echo "✅ $(GREEN)Git hooks installed!$(RESET)"

# ============================================================================
# Dependency Management - All Packages
# ============================================================================

# Check for outdated dependencies (Rust only)
deps-check:
	@echo "📦 $(CYAN)Checking for outdated Rust dependencies...$(RESET)"
	@if command -v cargo-outdated > /dev/null; then \
		cargo outdated || echo "$(YELLOW)⚠️  cargo-outdated failed (may require newer Rust/cargo version)$(RESET)"; \
	else \
		echo "$(YELLOW)cargo-outdated is not installed.$(RESET)"; \
		echo "$(YELLOW)Run 'cargo install cargo-outdated' to install it.$(RESET)"; \
	fi
	@echo "✅ $(GREEN)Rust dependencies check complete!$(RESET)"

# Update dependencies — bumps Cargo.toml constraints and syncs Cargo.lock
deps-update:
	@if ! command -v cargo-upgrade >/dev/null 2>&1; then \
		echo "$(YELLOW)Installing cargo-edit (provides cargo upgrade)...$(RESET)"; \
		$(CARGO) install cargo-edit; \
	fi
	@echo "📦 $(CYAN)Upgrading Rust dependencies...$(RESET)"
	$(CARGO) upgrade
	$(CARGO) update
	@echo "✅ $(GREEN)Rust dependencies upgraded!$(RESET)"

# Check all packages for outdated dependencies
deps-check-all: deps-check-rust deps-check-python deps-check-typescript deps-check-kotlin
	@echo "✅ $(GREEN)All dependency checks complete!$(RESET)"

# Update all packages' dependencies
deps-update-all: deps-update-rust deps-update-python deps-update-typescript deps-update-kotlin
	@echo "✅ $(GREEN)Dependency update steps complete; review Kotlin updates manually.$(RESET)"

# Rust dependency checks (workspace, Python bindings, and standalone examples)
deps-check-rust:
	@echo "🦀 $(CYAN)Checking Rust workspace dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Workspace Root & ekodb_client"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@if command -v cargo-outdated > /dev/null; then \
		cargo outdated || echo "$(YELLOW)⚠️  cargo-outdated failed (may require Rust 1.85+ for edition2024 deps)$(RESET)"; \
	else \
		echo "$(RED)❌ cargo-outdated not installed$(RESET)"; \
		echo "$(YELLOW)Run: cargo install cargo-outdated$(RESET)"; \
		exit 1; \
	fi
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Python Client (PyO3)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd ekodb-client-py && cargo outdated || echo "$(YELLOW)⚠️  cargo-outdated failed$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Rust Examples (examples/rust)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/rust && cargo outdated || echo "$(YELLOW)⚠️  cargo-outdated failed$(RESET)"
	@echo ""
	@echo "💡 $(YELLOW)Note: Some deps require edition2024 (Rust 1.85+) - editions are backward compatible$(RESET)"
	@echo "💡 $(YELLOW)Alternative: Use 'cargo tree -d' to check for duplicate dependencies$(RESET)"

# Python dependency checks
deps-check-python:
	@echo "🐍 $(CYAN)Checking Python dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Python (pip)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@pip3 list --outdated 2>/dev/null || echo "$(YELLOW)⚠️  pip3 not available$(RESET)"
	@echo ""
	@echo "$(YELLOW)💡 To update all: pip3 install --upgrade <package>$(RESET)"
	@echo "$(YELLOW)💡 To update dev deps: pip3 install --upgrade pytest pytest-asyncio$(RESET)"

# TypeScript dependency checks
deps-check-typescript:
	@echo "📘 $(CYAN)Checking TypeScript/npm dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 ekodb-client-ts"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@if [ -d "ekodb-client-ts" ]; then \
		cd ekodb-client-ts && npm outdated || true; \
		echo ""; \
		echo "$(YELLOW)💡 To update: cd ekodb-client-ts && npm update$(RESET)"; \
		echo "$(YELLOW)💡 For major updates: npm install -g npm-check-updates && ncu -u$(RESET)"; \
	else \
		echo "$(RED)❌ ekodb-client-ts directory not found$(RESET)"; \
	fi

# Kotlin dependency checks
deps-check-kotlin: ensure-jvm
	@echo "🟣 $(CYAN)Checking Kotlin/Gradle dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 ekodb-client-kt"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@if [ -d "ekodb-client-kt" ]; then \
		cd ekodb-client-kt && ./gradlew dependencyUpdates --no-daemon || { \
			echo "$(YELLOW)⚠️  dependencyUpdates plugin not configured$(RESET)"; \
			echo "$(YELLOW)Current versions in build.gradle.kts:$(RESET)"; \
			echo "  - Kotlin: $$(grep 'kotlin("jvm")' build.gradle.kts | grep -o 'version "[^"]*"' | cut -d'"' -f2)"; \
			echo "  - Coroutines: $$(grep 'kotlinx-coroutines-core' build.gradle.kts | grep -o '[0-9]\+\.[0-9]\+\.[0-9]\+')"; \
			echo "  - Serialization: $$(grep 'kotlinx-serialization-json' build.gradle.kts | grep -o '[0-9]\+\.[0-9]\+\.[0-9]\+')"; \
			echo "  - Ktor: $$(grep 'ktor-client-core' build.gradle.kts | grep -o '[0-9]\+\.[0-9]\+\.[0-9]\+')"; \
			echo ""; \
			echo "$(YELLOW)💡 To add dependencyUpdates plugin, add to build.gradle.kts:$(RESET)"; \
			echo "$(YELLOW)   plugins { id(\"com.github.ben-manes.versions\") version \"0.51.0\" }$(RESET)"; \
		}; \
	else \
		echo "$(RED)❌ ekodb-client-kt directory not found$(RESET)"; \
	fi

# Rust dependency updates (workspace, Python bindings, and standalone examples)
deps-update-rust:
	@if ! command -v cargo-upgrade >/dev/null 2>&1; then \
		echo "$(YELLOW)Installing cargo-edit (provides cargo upgrade)...$(RESET)"; \
		$(CARGO) install cargo-edit; \
	fi
	@echo "🦀 $(CYAN)Upgrading Rust workspace dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Workspace Root & ekodb_client"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	$(CARGO) upgrade
	$(CARGO) update
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Python Bindings (ekodb-client-py)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd ekodb-client-py && $(CARGO) upgrade && $(CARGO) update
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Rust Examples (examples/rust)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@cd examples/rust && $(CARGO) upgrade && $(CARGO) update
	@echo ""
	@echo "✅ $(GREEN)Rust dependencies upgraded!$(RESET)"

# Python dependency updates
deps-update-python:
	@echo "🐍 $(CYAN)Updating Python dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 Python (pip)"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@pip3 install --upgrade pip 2>/dev/null || true
	@pip3 install --upgrade pytest pytest-asyncio maturin 2>/dev/null || true
	@echo ""
	@echo "✅ $(GREEN)Python dev dependencies updated!$(RESET)"
	@echo "💡 $(YELLOW)Run 'make deps-check-python' to see all outdated packages$(RESET)"

# TypeScript dependency updates
deps-update-typescript:
	@echo "📘 $(CYAN)Updating TypeScript/npm dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 ekodb-client-ts"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@if [ -d "ekodb-client-ts" ]; then \
		cd ekodb-client-ts && npm update && npm audit fix || true; \
		echo ""; \
		echo "✅ $(GREEN)TypeScript dependencies updated!$(RESET)"; \
		echo "💡 $(YELLOW)For major updates: npm install -g npm-check-updates && cd ekodb-client-ts && ncu -u && npm install$(RESET)"; \
	else \
		echo "$(RED)❌ ekodb-client-ts directory not found$(RESET)"; \
	fi

# Kotlin dependency updates
deps-update-kotlin: ensure-jvm
	@echo "🟣 $(CYAN)Updating Kotlin/Gradle dependencies...$(RESET)"
	@echo ""
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "📦 ekodb-client-kt"
	@echo "$(CYAN)━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━$(RESET)"
	@echo "$(YELLOW)⚠️  Gradle requires manual dependency updates in build.gradle.kts$(RESET)"
	@echo "$(YELLOW)Run 'make deps-check-kotlin' to see available updates$(RESET)"
	@echo "$(YELLOW)After changing a Kotlin dependency, run 'make lock-kotlin' to refresh the locks and checksums$(RESET)"
	@echo ""
	@if [ -d "ekodb-client-kt" ]; then \
		cd ekodb-client-kt && ./gradlew dependencies --no-daemon --configuration runtimeClasspath || true; \
	else \
		echo "$(RED)❌ ekodb-client-kt directory not found$(RESET)"; \
	fi

# Refresh the Kotlin dependency locks (gradle.lockfile) and the sha256 verification metadata of both
# Kotlin builds after a dependency change (#386). Each run uses a new, empty Gradle home under the
# client's build directory, removed again when both builds finish, whether they pass or fail:
# Gradle records only what it downloads, so a warm cache would leave artifacts out of the metadata
# and a fresh machine would then fail verification. Because online Gradle resolves .module metadata
# without downloading the matching .pom, scripts/kotlin-verification-poms.py appends any missing
# .pom checksums from Maven Central / Gradle Plugin Portal so offline builds resolve cleanly (#546).
# The client is built first: the examples consume its jar. Network access is needed; the checked-in
# files then let a build run offline.
lock-kotlin: ensure-jvm ## Refresh the Kotlin lockfiles and verification metadata after a dependency change
	@mkdir -p $(CLIENT_KT_DIR)/build
	@home=$$(mktemp -d "$(CURDIR)/$(CLIENT_KT_DIR)/build/lock-kotlin-home.XXXXXX") || exit 1; \
	(cd $(CLIENT_KT_DIR) && GRADLE_USER_HOME="$$home" ./gradlew --no-daemon --write-locks --write-verification-metadata sha256 resolveAndLockAll build) && \
	(cd examples/kotlin && GRADLE_USER_HOME="$$home" ./gradlew --no-daemon --write-locks --write-verification-metadata sha256 resolveAndLockAll build -x test) && \
	python3 scripts/kotlin-verification-poms.py $(CLIENT_KT_DIR)/gradle/verification-metadata.xml examples/kotlin/gradle/verification-metadata.xml; \
	status=$$?; rm -rf "$$home"; exit $$status

kotlin-verification-check:
	@python3 scripts/kotlin-verification-poms.py --check $(CLIENT_KT_DIR)/gradle/verification-metadata.xml examples/kotlin/gradle/verification-metadata.xml

# ============================================================================
# Examples Inventory
# ============================================================================

ensure-hooks:
	@set -eu; \
	HOOK_PATH="$$(git rev-parse --git-path hooks/pre-commit)"; \
	if [ -L "$$HOOK_PATH" ] && [ ! -e "$$HOOK_PATH" ]; then \
		echo "❌ $(RED)Pre-commit hook is a dangling symlink: $$HOOK_PATH$(RESET)"; \
		exit 1; \
	fi; \
	if [ ! -e "$$HOOK_PATH" ]; then \
		echo "🔗 $(CYAN)Installing pre-commit hook...$(RESET)"; \
		GIT_COMMON_DIR="$$(git rev-parse --path-format=absolute --git-common-dir)"; \
		REPO_ROOT="$$(dirname "$$GIT_COMMON_DIR")"; \
		test -x "$$REPO_ROOT/scripts/pre-commit"; \
		ln -s "$$REPO_ROOT/scripts/pre-commit" "$$HOOK_PATH"; \
		echo "✅ $(GREEN)Pre-commit hook installed$(RESET)"; \
	fi

test-hooks:
	@scripts/test-ensure-hooks.sh
	@scripts/test-pre-commit.sh

test-example-env:
	@bash scripts/test-load-root-env.sh
	@bash scripts/test-scrub-paths.sh
	@bash scripts/test-run-with-timeout.sh
	@bash scripts/test-publish-preflight.sh
	@bash scripts/test-script-modes.sh --self-test
	@bash scripts/test-script-modes.sh
	@python3 scripts/test-kotlin-verification-poms.py

examples-ls:
	@echo "📋 $(CYAN)Generating examples inventory...$(RESET)"
	@chmod +x scripts/generate_examples_list.sh
	@./scripts/generate_examples_list.sh
	@echo "✅ $(GREEN)Examples list generated!$(RESET)"

examples-ls-check:
	@echo "🔍 $(CYAN)Checking examples inventory against committed snapshot...$(RESET)"
	@python3 scripts/check-example-parity.py
	@chmod +x scripts/generate_examples_list.sh
	@./scripts/generate_examples_list.sh --temp
	@if ! diff examples_list.txt examples_list.txt.tmp > /dev/null 2>&1; then \
		echo "$(RED)❌ Examples inventory has changed!$(RESET)"; \
		echo "$(YELLOW)Differences found:$(RESET)"; \
		diff examples_list.txt examples_list.txt.tmp || true; \
		echo "$(YELLOW)Run 'make examples-ls' to update the snapshot$(RESET)"; \
		rm -f examples_list.txt.tmp examples_list.json.tmp; \
		exit 1; \
	else \
		echo "$(GREEN)✅ Examples inventory is up to date!$(RESET)"; \
		rm -f examples_list.txt.tmp examples_list.json.tmp; \
	fi

examples-ls-badge:
	@echo "🔄 $(CYAN)Updating README badge with current example statistics...$(RESET)"
	@chmod +x scripts/update_examples_badge.sh
	@./scripts/update_examples_badge.sh
	@echo "✅ $(GREEN)README badge updated!$(RESET)"

# Count lines of code (across all client languages)
count:
	@echo "🔢 $(CYAN)Counting lines of code...$(RESET)"
	@find ./ekodb_client/src ./ekodb_client/tests ./ekodb-client-ts/src ./ekodb-client-ts/tests ./ekodb-client-py/ekodb_client ./ekodb-client-py/tests ./ekodb-client-kt/src ./examples \
		-type f \( -name '*.rs' -o -name '*.ts' -o -name '*.py' -o -name '*.kt' -o -name '*.go' \) 2>/dev/null | xargs wc -l

count-detailed:
	@echo "📊 $(CYAN)Detailed code statistics with tokei...$(RESET)"
	@if command -v tokei > /dev/null; then \
		tokei ./ekodb_client ./ekodb-client-ts ./ekodb-client-py ./ekodb-client-kt ./examples \
			--exclude target --exclude node_modules --exclude dist --exclude build --exclude __pycache__; \
	else \
		echo "$(RED)tokei is not installed. Please install tokei for detailed statistics.$(RESET)"; \
		echo "$(YELLOW)Run 'cargo install tokei' to install tokei.$(RESET)"; \
	fi

.PHONY: test-bump-version
test-bump-version:
	@bash scripts/test-bump-version.sh

# Hybrid TLS is the default build. `pqc` is a kept alias that also selects the
# rustls path when `native-tls` is enabled beside it.
.PHONY: lint-pqc test-rust-pqc test-python-pqc
lint-pqc:
	$(CARGO) clippy -p ekodb_client --all-targets --features pqc -- -D warnings

test-rust-pqc: function-stage-contract-check
	$(CARGO) test -p ekodb_client --features pqc

test-python-pqc:
	$(MAKE) test-python PYTHON_FEATURES=pqc

.PHONY: check-pqc-examples
check-pqc-examples:
	$(CARGO) check --manifest-path examples/rust/Cargo.toml --features ekodb_client/pqc --example client_simple_crud --example client_simple_websocket

.PHONY: test-pqc-native-tls
test-pqc-native-tls:
	$(CARGO) test -p ekodb_client --features pqc,native-tls tls::tests

# The default trees of the Rust SDK and the Python binding carry rustls and no
# `ring`, and both native-tls profiles compile. An unreadable tree fails, so an
# empty answer cannot pass.
.PHONY: check-tls-profiles
check-tls-profiles:
	@for crate in "-p ekodb_client" "--manifest-path ekodb-client-py/Cargo.toml"; do \
		tree="$$($(CARGO) tree $$crate -e normal --target all --prefix none)" || exit 1; \
		echo "$$tree" | grep -q '^rustls v' || { echo "rustls is missing from the default dependency tree ($$crate)"; exit 1; }; \
		if echo "$$tree" | grep -q '^ring v'; then echo "ring is in the default dependency tree ($$crate)"; exit 1; fi; \
	done
	$(CARGO) clippy -p ekodb_client --all-targets --features native-tls -- -D warnings
	$(CARGO) clippy -p ekodb_client --all-targets --no-default-features --features native-tls -- -D warnings

# Advisories for every Rust lockfile; needs `cargo install cargo-audit --version 0.22.1 --locked` (the version audit.yml installs).
.PHONY: audit-rust
audit-rust:
	@for lock in Cargo.lock ekodb-client-py/Cargo.lock examples/rust/Cargo.lock; do \
		echo "== $$lock"; \
		$(CARGO) audit --file "$$lock" || exit 1; \
	done
