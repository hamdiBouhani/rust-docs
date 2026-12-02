.PHONY: run test fmt fmt-check lint build up down logs restart

run:
	cargo run

test:
	cargo test

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

lint:
	cargo fmt --check
	cargo clippy --all-targets --all-features -- -D warnings

build:
	cargo build

up:
	docker compose up --build

down:
	docker compose down

logs:
	docker compose logs -f

restart:
	docker compose down
	docker compose up --build
