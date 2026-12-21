# Rust rules.  Build output is per platform, outside the repository,
# because the host and the container share this tree.
PROJECT_RS_DIR := $(PROJECT_ROOT)/rs
RS_TARGET_DIR := $(WS_ROOT)/external/rs/$(ARCH)/target
CARGO := CARGO_TARGET_DIR=$(RS_TARGET_DIR) cargo

rs-build:
	cd $(PROJECT_RS_DIR) && $(CARGO) build

rs-test:
	cd $(PROJECT_RS_DIR) && $(CARGO) test

rs-fmt:
	cd $(PROJECT_RS_DIR) && $(CARGO) fmt

rs-fmt-check:
	cd $(PROJECT_RS_DIR) && $(CARGO) fmt --check

rs-lint:
	cd $(PROJECT_RS_DIR) && $(CARGO) clippy --all-targets -- -D warnings

rs-check: rs-fmt-check rs-lint rs-test rs-parity

# The long tests join here; until there are some, the full targets
# run the plain ones.
rs-full-test: rs-test
rs-full-check: rs-check

# The Rust reader against the Python one.  PYTHON is an interpreter
# with apconf's dependencies; DIRS are profile directories.
PYTHON ?= $(PY_VENV_BIN)/python
PARITY_PARAMS ?= {"project_root": "/proj", "proc_id": 7}
DIRS ?= $(wildcard $(PROJECT_ROOT)/test_config/*)
rs-parity:
	cd $(PROJECT_RS_DIR) && $(CARGO) build --example dump
	PYTHONPATH=$(PROJECT_PY_DIR)/src $(PYTHON) $(PROJECT_RS_DIR)/parity.py \
		$(RS_TARGET_DIR)/debug/examples/dump '$(PARITY_PARAMS)' $(DIRS)

rs-clean:
	rm -rf $(RS_TARGET_DIR)

.PHONY: rs-build rs-test rs-fmt rs-fmt-check rs-lint rs-check rs-parity rs-full-test \
	rs-full-check rs-clean

# `make help`: this part's targets.
rs-help:
	@echo ''
	@echo 'Rust (rs/)'
	@echo '  rs-check            fmt-check, lint, test, parity'
	@echo '  rs-full-check       as rs-check: no long tests yet'
	@echo '  rs-test             cargo test'
	@echo '  rs-full-test        as rs-test: no long tests yet'
	@echo '  rs-lint             clippy, warnings as errors'
	@echo '  rs-build            cargo build'
	@echo '  rs-fmt              format at 72 columns'
	@echo '  rs-parity           the Rust reader against the Python one'
	@echo '  rs-clean            remove what the part built'

.PHONY: rs-help
