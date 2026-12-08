.PHONY: check contracts
contracts:
	python3 scripts/contracts.py --lint

check: contracts
	cargo fmt -- --check
	cargo clippy --locked --offline --workspace --all-targets -- -D warnings
	cargo test --locked --offline --workspace
	$(MAKE) -C apps/web check
