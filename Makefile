PYTHON ?= python3

.PHONY: help check check-schemas check-links

help:
	@echo "Goldenbee"
	@echo ""
	@echo "  make check         Validate schemas and local documentation links"
	@echo "  make check-schemas Validate schema JSON"
	@echo "  make check-links   Validate relative Markdown links"
	@echo ""
	@echo "Rust and TypeScript checks are added with the Phase 0 scaffold."

check: check-schemas check-links

check-schemas:
	@for file in schema/*.json; do \
		$(PYTHON) -m json.tool "$$file" >/dev/null || exit 1; \
	done
	@echo "schemas: ok"

check-links:
	@$(PYTHON) scripts/check-links.py
