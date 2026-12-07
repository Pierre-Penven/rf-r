.PHONY: check fmt clippy test example doc coverage audit deny msrv docs-check docs bench

check: fmt clippy test example doc coverage audit deny msrv docs-check

fmt:
	cargo fmt --all --check

clippy:
	cargo clippy --locked --all-targets --all-features -- -D warnings

test:
	cargo test --locked --all-features

example:
	cargo run --locked --example geo_link_budget

doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps

coverage:
	cargo llvm-cov --locked --all-features --fail-under-lines 100

audit:
	cargo audit

# Licences, bans and sources (policy in deny.toml); advisories are covered by `audit`
deny:
	cargo deny --all-features --locked check licenses bans sources

# Library only: the dev-only criterion dependency needs Rust 1.86
msrv:
	cargo +1.85 check --locked --lib

docs-check:
	@bash scripts/docs/check_docs.sh
	@python3 scripts/docs/check_links.py .
	@python3 scripts/docs/check_doc_examples.py src

docs: docs-check
	@echo "Documentation checks passed"

bench:
	cargo bench
