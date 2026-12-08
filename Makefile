.PHONY: check contracts
contracts:
	python3 scripts/contracts.py --lint

check: contracts
	cargo fmt -- --check
	cargo clippy --locked --offline --workspace --all-targets -- -D warnings
	cargo test --locked --offline --workspace
	npm test --prefix pay-sdk
	$(MAKE) -C apps/web check

PROFILE ?= deployments/testnet.json
.PHONY: e2e
e2e:
	cargo run --locked --offline -p pay-deliver -- status $(PROFILE)
