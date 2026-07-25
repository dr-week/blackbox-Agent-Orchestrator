# ─────────────────────────────────────────────────────────────────────
#  Blackbox Agent Orchestrator — Phase 1 Makefile
#  Targets: up, down, doctor, status, check-conflicts, env
# ─────────────────────────────────────────────────────────────────────

SHELL := /bin/sh
.DEFAULT_GOAL := help

.PHONY: help up down doctor status check-conflicts env

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

# ── Docker Lifecycle ────────────────────────────────────────────────

up: ## Start all Docker services (PostgreSQL, Redis, Adminer, Nginx)
	docker compose up -d
	@echo ""
	@echo "Services started:"
	@echo "  PostgreSQL :5432"
	@echo "  Redis      :6379"
	@echo "  Adminer    :8080"
	@echo "  Nginx      :$(shell grep NGINX_PORT .env 2>/dev/null || echo 80)"

down: ## Stop all Docker services cleanly
	docker compose down
	@echo "All services stopped."

restart: down up ## Restart all services

logs: ## Show logs from all services
	docker compose logs -f

# ── Health & Diagnostics ────────────────────────────────────────────

doctor: ## Run full health diagnostics
	@echo "=== Doctor: Blackbox Agent Orchestrator ==="
	@echo ""
	@echo "1. Docker daemon……" && \
		docker info > /dev/null 2>&1 && \
		echo "   ✅ Running" || \
		(echo "   ❌ NOT running. Start Docker Desktop first."; exit 1)
	@echo ""
	@echo "2. Docker services:"
	@for svc in postgres redis adminer nginx; do \
		status=$$(docker ps --filter "name=orchestrator-$$svc" --format "{{.Status}}" 2>/dev/null); \
		if [ -n "$$status" ]; then \
			echo "   ✅ $$svc  ($$status)"; \
		else \
			echo "   ❌ $$svc  NOT running"; \
		fi; \
	done
	@echo ""
	@echo "3. Git status:" && \
		if git diff --stat --exit-code 2>/dev/null; then \
			echo "   ✅ Clean working tree"; \
		else \
			echo "   ⚠️  Uncommitted changes (see above)"; \
		fi
	@echo ""
	@echo "4. .env file:" && \
		if [ -f .env ]; then \
			echo "   ✅ Present"; \
		else \
			echo "   ⚠️  Missing — run 'make env' to create from .env.example"; \
		fi
	@echo ""
	@echo "5. Required directories:" && \
		missing=0; \
		for d in .blackbox/skills .blackbox/templates .github/workflows docs; do \
			if [ -d "$$d" ]; then \
				echo "   ✅ $$d"; \
			else \
				echo "   ❌ $$d  MISSING"; \
				missing=1; \
			fi; \
		done; \
		if [ "$$missing" -eq 0 ]; then \
			:; \
		fi
	@echo ""
	@echo "=== Doctor summary ==="
	@echo "Review any ❌ or ⚠️  above."

status: ## Show Docker + Git summary
	@echo "=== Infrastructure Status ==="
	@echo ""
	@docker compose ps 2>/dev/null || echo "Docker services not running."
	@echo ""
	@echo "=== Git Status ==="
	@git status --short 2>/dev/null || echo "Not a git repository."
	@echo ""
	@echo "=== Git Log (last 3) ==="
	@git log --oneline -3 2>/dev/null

# ── Conflict Detection ──────────────────────────────────────────────

check-conflicts: ## Scan for unresolved merge conflict markers
	@echo "Scanning for conflict markers (<<<<<<<, =======, >>>>>>>)..."
	@found=0; \
	for ext in rs ts vue md json yaml yml toml; do \
		matches=$$(grep -rn '<<<<<<< \|=======\|>>>>>>>' --include="*.$$ext" . 2>/dev/null || true); \
		if [ -n "$$matches" ]; then \
			echo "   ❌ Conflict markers found in *."$$ext" files:"; \
			echo "$$matches" | sed 's/^/     /'; \
			found=1; \
		fi; \
	done; \
	if [ "$$found" -eq 0 ]; then \
		echo "   ✅ No conflict markers found."; \
	fi

# ── Environment Setup ───────────────────────────────────────────────

env: ## Create .env from .env.example (won't overwrite existing)
	@if [ -f .env ]; then \
		echo "⚠️  .env already exists. Use 'make env-force' to overwrite."; \
	else \
		cp .env.example .env; \
		echo "✅ Created .env from .env.example"; \
	fi

env-force: ## Overwrite .env with .env.example
	cp .env.example .env
	echo "✅ .env overwritten from .env.example"

# ==========================================================
# AI SANDWICH CONFLICT WORKFLOW
# ==========================================================

DEFAULT_BRANCH ?= master

.PHONY: conflict-report conflict-validate conflict-status conflict-abort

conflict-report: ## Generate a structured conflict report for AI analysis
	powershell.exe -NoProfile -ExecutionPolicy Bypass \
		-File scripts/conflict-report.ps1 \
		-BaseBranch "$(DEFAULT_BRANCH)"

conflict-validate: ## Run deterministic validation after conflict resolution
	powershell.exe -NoProfile -ExecutionPolicy Bypass \
		-File scripts/validate-resolution.ps1

conflict-status: ## Show current Git conflict state
	git status
	git diff --name-only --diff-filter=U

conflict-abort: ## Abort any active merge, rebase, or cherry-pick
	@powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \
		"if (Test-Path '.git\rebase-merge') { git rebase --abort } \
		elseif (Test-Path '.git\rebase-apply') { git rebase --abort } \
		elseif (Test-Path '.git\MERGE_HEAD') { git merge --abort } \
		elseif (Test-Path '.git\CHERRY_PICK_HEAD') { git cherry-pick --abort } \
		else { Write-Host 'No active merge, rebase, or cherry-pick found.' }"
