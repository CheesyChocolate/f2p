.DEFAULT_GOAL := build

PREFIX = /usr/local
BIN = target/release/f2p

fmt:
	cargo fmt

lint: fmt
	cargo clippy --all-targets -- -D warnings

test:
	cargo test

build: lint
	cargo build --release --locked

clean:
	cargo clean

# Run `make` first, then `sudo -A make install` (root never builds).
install:
	@test -x $(BIN) || { echo "$(BIN) missing, run 'make' first"; exit 1; }
	mkdir -p $(DESTDIR)$(PREFIX)/bin
	rm -f $(DESTDIR)$(PREFIX)/bin/f2p
	cp $(BIN) $(DESTDIR)$(PREFIX)/bin/f2p
	chmod 755 $(DESTDIR)$(PREFIX)/bin/f2p

uninstall:
	rm -f $(DESTDIR)$(PREFIX)/bin/f2p

.PHONY: fmt lint test build clean install uninstall
