.PHONY: all build release run stealth test lint fmt check bench preview preview-world clean

all: lint test release

build:
	cargo build --locked

release:
	cargo build --release --locked

run:
	cargo run --release --locked

stealth:
	cargo run --release --locked -- --stealth --use-cwd

test:
	cargo test --locked --all-targets

lint:
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets -- -D warnings

fmt:
	cargo fmt --all

bench:
	cargo run --release --locked --example bench_resource

# Keep personal defaults (especially use_cwd) out of published screenshots.
PREVIEW = cargo run --release --locked -- --config config/config.example.toml

preview-world:
	$(PREVIEW) -n 24 --board world --scene festival --cue fork --theme ink --seed 42 --advance-ms 1100 --width 154 --height 44 --dump-svg assets/preview-world.svg
	$(PREVIEW) -n 24 --board world --scene eclipse --cue join --theme ink --seed 42 --advance-ms 490 --width 154 --height 44 --dump-svg assets/preview-join.svg
	$(PREVIEW) -n 24 --board world --scene cutover --cue rollback --theme light --seed 42 --advance-ms 2400 --width 144 --height 40 --dump-svg assets/preview-rollback.svg

preview: preview-world
	$(PREVIEW) -n 2 --layout grid --board minimal --personas patch,sidebar --mission nebula-db --seed 9 --advance-ms 19200 --width 226 --height 34 --dump-svg assets/preview-review.svg
	$(PREVIEW) -n 10 --board stories --mission nebula-db --seed 42 --advance-ms 4000 --width 176 --height 48 --dump-svg assets/preview-blocked.svg
	$(PREVIEW) -n 10 --board issues --mission nebula-db --seed 42 --advance-ms 6500 --width 164 --height 44 --dump-svg assets/preview-retry.svg
	$(PREVIEW) -n 12 --layout grid --board minimal --mission nebula-db --seed 42 --width 212 --height 84 --dump-svg assets/preview-agents.svg
	$(PREVIEW) -n 10 --board stories --seed 42 --advance-ms 26000 --width 176 --height 48 --dump-svg assets/preview.svg
	$(PREVIEW) -n 8 --board book --seed 42 --advance-ms 2200 --width 176 --height 48 --dump-svg assets/preview-book.svg
	$(PREVIEW) -n 10 --board observatory --seed 42 --advance-ms 2500 --width 176 --height 48 --dump-svg assets/preview-observatory.svg
	$(PREVIEW) -n 10 --theme light --board kanban --seed 42 --advance-ms 3600 --width 176 --height 48 --dump-svg assets/preview-kanban-light.svg
	$(PREVIEW) -n 20 --board minimal --stealth --theme graphite --seed 7 --width 190 --height 52 --dump-svg assets/preview-swarm20.svg

clean:
	cargo clean
