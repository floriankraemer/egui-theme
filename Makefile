.PHONY: check coupling audit gallery

check: coupling audit
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked

coupling: # cargo install --locked cargo-coupling
	cargo coupling --check --no-git --max-critical=0 --max-circular=0 --min-grade=C src

audit: # cargo install --locked cargo-audit
	cargo audit --deny warnings

gallery:
	cargo run --release --example gallery
