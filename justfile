default:
    @just --list

audit: audit-package audit-leaks audit-workflows

audit-package:
    cargo deny check

audit-leaks:
    betterleaks git . --no-banner --redact

audit-workflows:
    zizmor .

build: build-package

build-package:
    cargo build --release --workspace

check: lint audit test build

format: format-package

format-package:
    cargo clippy --fix --allow-dirty --allow-staged --workspace --all-targets
    cargo fmt --all

generate-social-preview:
    rsvg-convert -b '#1f1f1e' --page-width 1280 --page-height 640 --top 146 \
      -w 1280 -h 348 assets/preview_social_dark.svg -o assets/preview_social_dark.png

install: install-package

install-package:
    cargo fetch

lint: lint-package

lint-package:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

refresh: install update format check

run-app:
    cargo run --bin mfp

test: test-package

test-package:
    cargo test --workspace

update: update-package

update-package:
    cargo update

