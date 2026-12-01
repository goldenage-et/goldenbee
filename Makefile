PYTHON ?= python3

.PHONY: help setup dev check check-rust check-web check-docs check-schemas check-links

help:
	@echo "Goldenbee"
	@echo ""
	@echo "  make setup         Install JavaScript workspace dependencies"
	@echo "  make dev           Run the Gateway and web shell"
	@echo "  make check         Run Rust, web and documentation checks"
	@echo "  make check-rust    Rust format, Clippy and tests"
	@echo "  make check-web     TypeScript typecheck, lint, tests and build"
	@echo "  make check-docs    Validate schemas and local documentation links"
	@echo "  make check-schemas Validate schema JSON"
	@echo "  make check-links   Validate relative Markdown links"

setup:
	bun install

dev:
	@./scripts/dev.sh

check: check-rust check-web check-docs

check-rust:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace

check-web:
	bun run typecheck
	bun run lint
	bun test
	bun run build

check-docs: check-schemas check-links

check-schemas:
	@for file in schema/*.json; do \
		$(PYTHON) -m json.tool "$$file" >/dev/null || exit 1; \
	done
	@echo "schemas: ok"

check-links:
	@$(PYTHON) scripts/check-links.py
