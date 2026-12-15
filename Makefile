.PHONY: all build release run stealth test lint fmt check bench preview preview-atlas clean

all: lint test release

build:
	cargo build

release:
	cargo build --release

run:
	cargo run --release

stealth:
	cargo run --release -- --stealth --use-cwd

test:
	cargo test --all-targets

lint:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt --all

bench:
	cargo run --release --example bench_resource

preview-atlas:
	cargo run --release --locked -- -n 8 --board atlas --tour --mission tidal-core --theme ink --seed 42 --advance-ms 8050 --width 144 --height 40 --dump-svg assets/preview-atlas.svg

preview: preview-atlas
	cargo run --release -- -n 2 --layout grid --board minimal --personas patch,sidebar --mission nebula-db --seed 9 --advance-ms 19200 --width 226 --height 34 --dump-svg assets/preview-review.svg
	cargo run --release -- -n 10 --board stories --mission nebula-db --seed 42 --advance-ms 4000 --width 176 --height 48 --dump-svg assets/preview-blocked.svg
	cargo run --release -- -n 10 --board issues --mission nebula-db --seed 42 --advance-ms 6500 --width 164 --height 44 --dump-svg assets/preview-retry.svg
	cargo run --release -- -n 12 --layout grid --board minimal --mission nebula-db --seed 42 --width 212 --height 84 --dump-svg assets/preview-agents.svg
	cargo run --release -- -n 10 --board stories --seed 42 --advance-ms 26000 --width 176 --height 48 --dump-svg assets/preview.svg
	cargo run --release -- -n 8 --board book --seed 42 --advance-ms 2200 --width 176 --height 48 --dump-svg assets/preview-book.svg
	cargo run --release -- -n 10 --board observatory --seed 42 --advance-ms 2500 --width 176 --height 48 --dump-svg assets/preview-observatory.svg
	cargo run --release -- -n 10 --theme light --board kanban --seed 42 --advance-ms 3600 --width 176 --height 48 --dump-svg assets/preview-kanban-light.svg
	cargo run --release -- -n 20 --board minimal --stealth --theme graphite --seed 7 --width 190 --height 52 --dump-svg assets/preview-swarm20.svg

clean:
	cargo clean
