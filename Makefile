.DEFAULT_GOAL := help

.PHONY: help
help:
	@printf '%s\n' 'make test: run the test suite' 'make clean: remove local build outputs'

.PHONY: test

# Builds use Forge when it is on PATH (the buildlib forge tool installs it),
# and plain cargo otherwise.
CARGO ?= $(if $(shell command -v forge 2>/dev/null),forge,cargo)
test:
	$(CARGO) test --locked --workspace --all-features

.PHONY: clean
clean:
	@for parent in ./book; do \
	  if test -L "$$parent"; then \
	    printf 'make clean: %s must be a local directory\n' "$$parent" >&2; exit 1; \
	  fi; \
	done
	@for artifact in ./target ./book/book; do \
	  if test -L "$$artifact" || { test -e "$$artifact" && ! test -d "$$artifact"; }; then \
	    printf 'make clean: %s must be a local build directory\n' "$$artifact" >&2; exit 1; \
	  fi; \
	done
	rm -rf -- ./target ./book/book
