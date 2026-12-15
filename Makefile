.PHONY: generate check-phase12-removed-surfaces fmt test build ci

generate:
	MYCEL_GENERATE_PROTO=1 cargo build -p myceldb-proto

check-phase12-removed-surfaces:
	./scripts/check-phase12-removed-surfaces.sh

fmt:
	cargo fmt --check

test:
	cargo test

build:
	cargo build

ci: check-phase12-removed-surfaces fmt test build
