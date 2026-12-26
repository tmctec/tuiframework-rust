.DEFAULT_GOAL := help
CARGO ?= cargo
PYTHON ?= python3
FRAMEWORK ?= ../tuiframework
STICKERS ?= ../../x85446/stickers
FLEX_DEMOS := 1 2 3 6 7 8 9 10 11 12 13
DEMO_TARGETS := $(addprefix demo-,$(FLEX_DEMOS))
.PHONY: all help prereqs build run demo $(DEMO_TARGETS) test lint fmt-check conformance parity-report-check source-parity-check reference reference-check test-terminal quickstart showcase docs docs-run

##@ Build
all: build docs ## Build the library, examples and Rust API documentation
build: ## Build the Rust library and interactive examples
	$(CARGO) build --locked --all-targets
prereqs: ## Show the Rust and Python toolchains
	@$(CARGO) --version
	@rustc --version
	@$(PYTHON) --version

##@ Examples
showcase: ## Open the framework example with the settings editor and catalog
	@$(CARGO) run --quiet --locked --example example-demo
run: demo ## Open the interactive flexbox gallery
demo: ## Browse the eleven flexbox examples
	@$(CARGO) run --quiet --locked --example gallery
$(DEMO_TARGETS): demo-%:
	@$(CARGO) run --quiet --locked --example gallery -- $*

##@ Tests
test: ## Run all Cargo tests and documentation examples
	$(CARGO) test --locked --all-targets
	$(CARGO) test --locked --doc
lint: ## Check all Rust targets with Clippy
	$(CARGO) clippy --locked --all-targets -- -D warnings
fmt-check: ## Check Rust formatting
	$(CARGO) fmt --all -- --check
conformance: ## Run Rust conformance tests using local fixtures offline
	$(CARGO) test --locked --offline --tests --examples
parity-report-check: ## Verify the published per-fixture Rust evidence offline
	$(PYTHON) conformance/report.py --check
source-parity-check: ## Require passing Rust tests for all in-scope Go framework and layout entries
	$(PYTHON) conformance/check-source-evidence.py --require-complete
	$(PYTHON) conformance/check-layout-evidence.py
reference: ## Regenerate reference fixtures using Go and the pinned local repositories
	$(PYTHON) conformance/regenerate.py --framework "$(FRAMEWORK)" --stickers "$(STICKERS)"
	$(PYTHON) tests/layout_oracle/regenerate.py --stickers "$(STICKERS)"
reference-check: ## Compare regenerated Go fixtures with the committed reference data
	$(PYTHON) conformance/regenerate.py --framework "$(FRAMEWORK)" --stickers "$(STICKERS)" --check
	$(PYTHON) tests/layout_oracle/regenerate.py --stickers "$(STICKERS)" --check
test-terminal: ## Exercise the gallery and each numbered target in a pseudo-terminal
	@$(CARGO) build --quiet --locked --example gallery
	$(PYTHON) conformance/gallery_pty.py

##@ Docs
quickstart: ## Build the documented external client offline and check its terminal session
	$(PYTHON) conformance/check-scaffold.py
docs: ## Generate the Rust API reference and compiled documentation examples
	$(CARGO) doc --locked --no-deps
docs-run: ## Serve the local Rust API reference on port 8000
	@./makehelp.sh preview-docs "$(CARGO)" "$(PYTHON)"

##@ Help
help: ## List commands and individual flexbox demos
	@awk 'BEGIN {FS=":.*## "} /^##@/ {print "\n" substr($$0,5)} /^[a-z][a-z-]*:.*## / {printf "  %-18s %s\n", $$1, $$2}' $(MAKEFILE_LIST)
	@echo "  Individual demos: $(DEMO_TARGETS)"
	@echo "  Rust and Cargo run the demos. Python 3 runs the terminal tests."
	@echo "  Go and the pinned source checkouts are required only to regenerate reference fixtures."
