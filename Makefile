SHELL := /bin/bash

ENV_FILE ?= .env
COMPOSE ?= $(shell docker compose version >/dev/null 2>&1 && echo "docker compose" || echo "docker-compose")

.PHONY: env up down logs ps build restart kernel-api-dev ui-dev

env:
	@if [ ! -f "$(ENV_FILE)" ]; then cp .env.example "$(ENV_FILE)"; fi

up: env
	$(COMPOSE) up --build -d

down: env
	$(COMPOSE) down

logs: env
	$(COMPOSE) logs -f --tail=200

ps: env
	$(COMPOSE) ps

build: env
	$(COMPOSE) build

restart: env
	$(COMPOSE) restart

kernel-api-dev: env
	set -a; source "$(ENV_FILE)"; set +a; cargo run -p kernel-api

ui-dev:
	set -a; source "$(ENV_FILE)"; set +a; cd ui && npm run dev
