default:
    @just --list

audit: audit-package audit-leaks audit-workflows

check: lint audit test

format: format-package

install: install-package

lint: lint-package

refresh: install update format check

test: test-package

update: update-package

audit-package:
    cargo deny check

audit-leaks:
    betterleaks git . --no-banner --redact

audit-workflows:
    zizmor .

format-package:
    cargo clippy --fix --allow-dirty --allow-staged --workspace --all-targets
    cargo fmt --all

install-package:
    cargo fetch --locked

lint-package:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

test-package:
    cargo test --workspace

update-package:
    cargo update
