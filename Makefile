#############################################
# A thin wrapper around cargo
#
# Don't use this for production builds - just
# eliminates keystrokes while developing

all: build

#############################################
### numstore-rs

.PHONY: build
build:
	cargo build

.PHONY: release
release:
	cargo build --release

.PHONY: test
test:
	cargo test

# Runs in build/ so the example databases stay out of the source tree
.PHONY: examples
examples:
	mkdir -p build
	cd build && for e in ../examples/*.rs; do \
		n=$$(basename $$e .rs); echo "== $$n"; \
		cargo run --manifest-path ../Cargo.toml --example $$n || exit 1; \
	done

.PHONY: doc
doc:
	cargo doc --no-deps

.PHONY: package
package:
	cargo package --allow-dirty

#############################################
### Housekeeping

.PHONY: format
format:
	-cargo fmt --all

.PHONY: lint
lint:
	cargo clippy --all-targets -- -D warnings

.PHONY: clean
clean:
	cargo clean
	rm -rf build
	find . -path ./numstore -prune -o -type f \( -name '*.db' -o -name '*.nsdb' -o -name '*.wal' \) -exec rm -f {} +
