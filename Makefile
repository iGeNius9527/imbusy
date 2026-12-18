.PHONY: all build release run stealth test lint fmt check bench preview preview-world preview-work clean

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

# Keep personal defaults and the current checkout out of published screenshots.
PREVIEW = cargo run --release --locked -- --config config/config.example.toml

preview-world:
	$(PREVIEW) --scene rush --mode explore --cue fork --seed 42 --advance-ms 1100 --width 154 --height 44 --dump-svg assets/preview-world.svg
	$(PREVIEW) --scene rush --mode explore --cue join --seed 42 --advance-ms 490 --width 154 --height 44 --dump-svg assets/preview-join.svg
	$(PREVIEW) --scene rush --mode explore --cue replay -n 24 --theme light --seed 42 --advance-ms 800 --width 154 --height 44 --dump-svg assets/preview-replay.svg

# Only the sample headings are needed to suggest a stock count.
preview-work:
	python3 scripts/preview_git.py $(PREVIEW)
	$(PREVIEW) --local examples/stock.csv --setup --seed 42 --width 96 --height 28 --dump-svg assets/preview-setup.svg
	$(PREVIEW) --local examples/stock.zh-CN.csv --lang zh --setup --seed 42 --width 96 --height 28 --dump-svg assets/preview-setup-zh.svg
	$(PREVIEW) --local examples/stock.csv --mode kanban --seed 42 --advance-ms 8950 --width 120 --height 34 --dump-svg assets/preview-work.svg
	$(PREVIEW) --local examples/stock.zh-CN.csv --lang zh --mode kanban --seed 42 --advance-ms 8950 --width 120 --height 34 --dump-svg assets/preview-work-zh.svg

# The paired frames use the same seed, viewport and elapsed time.
preview: preview-world preview-work
	$(PREVIEW) --scene software --mode kanban --seed 42 --advance-ms 1800 --width 144 --height 40 --dump-svg assets/preview.svg
	$(PREVIEW) --scene software --mode explore --seed 42 --advance-ms 1800 --width 144 --height 40 --dump-svg assets/preview-blocked.svg
	$(PREVIEW) --scene software --mode kanban --lang zh --seed 42 --advance-ms 1800 --width 144 --height 40 --dump-svg assets/preview-kanban-zh.svg
	$(PREVIEW) --scene software --mode explore --lang zh --seed 42 --advance-ms 1800 --width 144 --height 40 --dump-svg assets/preview-explore-zh.svg
	$(PREVIEW) --scene rush --mode explore --cue replay -n 24 --lang zh --seed 42 --advance-ms 800 --width 154 --height 44 --dump-svg assets/preview-rush-zh.svg
	$(PREVIEW) --scene software --mode kanban --seed 42 --advance-ms 4050 --width 144 --height 40 --dump-svg assets/preview-retry.svg
	$(PREVIEW) --scene software --mode kanban --cue changes --seed 42 --advance-ms 1000 --width 144 --height 40 --dump-svg assets/preview-review.svg
	$(PREVIEW) --scene rush --mode kanban --cue fork --theme light --seed 42 --advance-ms 1100 --width 154 --height 44 --dump-svg assets/preview-kanban-light.svg
	$(PREVIEW) -n 12 --layout grid --board minimal --mission order-service --seed 42 --width 212 --height 84 --dump-svg assets/preview-agents.svg
	$(PREVIEW) -n 8 --board book --mission order-service --seed 42 --advance-ms 2200 --width 176 --height 48 --dump-svg assets/preview-book.svg
	$(PREVIEW) -n 10 --board observatory --mission order-service --seed 42 --advance-ms 2500 --width 176 --height 48 --dump-svg assets/preview-observatory.svg
	$(PREVIEW) -n 20 --board minimal --mission order-service --stealth --theme graphite --seed 7 --width 190 --height 52 --dump-svg assets/preview-swarm20.svg

clean:
	cargo clean
