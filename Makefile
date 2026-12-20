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

list-parts:
	@echo $(PARTS)
