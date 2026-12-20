MAKEFILEDIR := $(shell dirname $(realpath $(firstword $(MAKEFILE_LIST))))
PROJECT_ROOT := $(MAKEFILEDIR)
PROJECT_NAME ?= $(notdir $(PROJECT_ROOT))
WS_ROOT := $(realpath $(PROJECT_ROOT)/..)
PROJECT_PY_DIR := $(PROJECT_ROOT)/py
PROJECT_GO_DIR := $(PROJECT_ROOT)/go
OS := $(shell uname)
ARCH := $(shell uname -m)

# A part is a language's directory with its make file in it: the
# project has the parts whose directories are there.  Each part's
# file defines <part>-lint, -test, -check, -full-test, -full-check
# and -clean; the full- targets add the long tests.
PARTS := $(foreach part,py go node rs,\
	$(if $(wildcard $(PROJECT_ROOT)/$(part)/*.mk),$(part)))
include $(foreach part,$(PARTS),\
	$(wildcard $(PROJECT_ROOT)/$(part)/*.mk))

lint: $(PARTS:%=%-lint)
test: $(PARTS:%=%-test)
check: $(PARTS:%=%-check)
full-test: $(PARTS:%=%-full-test)
full-check: $(PARTS:%=%-full-check)

all: full-check

artifact-clean:
	rm -rf $(PROJECT_ROOT)/artifacts

clean: $(PARTS:%=%-clean) artifact-clean

.PHONY: lint test check full-test full-check list-parts



# `make help`: the targets in daily use.
.DEFAULT_GOAL := help

help: help-head $(PARTS:%=%-help)

help-head:
	@echo 'make help: the targets in daily use.  make list-targets lists'
	@echo 'them all.'
	@echo ''
	@echo 'Parts here: $(strip $(PARTS))'
	@echo 'A part is a language directory with its make file; deleting'
	@echo 'the directory drops the part.'
	@echo ''
	@echo 'A command picks the parts, all or one (check, py-check), and'
	@echo 'the length, quick or full (check, full-check); full adds the'
	@echo 'long tests.'
	@echo ''
	@echo 'Every part at once'
	@echo '  check               the fast gates of every part: lint,'
	@echo '                      types, tests'
	@echo '  full-check          check, and the long tests; make all is'
	@echo '                      full-check'
	@echo '  test                the tests of every part; full-test adds'
	@echo '                      the long ones'
	@echo '  lint                the linters of every part'
	@echo '  clean               what every part built, and artifacts/'

.PHONY: help help-head

list-parts:
	@echo $(PARTS)
