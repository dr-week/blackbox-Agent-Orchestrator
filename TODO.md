# Implementation Plan — GitHub Hygiene, Onboarding Modal, Stitch Skills & AppShell Refactor

## ✅ Step 1: Update `.gitignore` — Git Hygiene
- [x] Add `# Environment & Local Secrets` section
- [x] Add `# Local Storage` section with `*.db`, `*.sqlite`

## ✅ Step 2: Create `src/components/ApiKeyModal.vue` — Onboarding Modal
- [x] Full-screen overlay with dark backdrop blur (now replaced by inline AppShell approach)

## ✅ Step 3: Update `src/App.vue` — Integrate ApiKeyModal
- [x] Replaced entirely with `AppShell.vue` as root layout

## ✅ Step 4: Update `src/components/ChatInterface.vue` — Remove inline API key bar
- [x] Remove the `.api-key-bar` div and related CSS

## ✅ Step 5: Create `.stitch/DESIGN.md` — Design System Context File
- [x] Visual direction (Liquid Glass, gradients, tactile elements)
- [x] Code standards (Vue 3, Tailwind, Lucide, patch diffs)

## ✅ Step 6: Update `src-tauri/src/db.rs` — Add API key persistence
- [x] Add `api_keys` table to `init_db()`
- [x] Add `save_api_key()`, `get_api_key()`, `delete_api_key()`, `has_any_api_key()` functions

## ✅ Step 7: Create `src-tauri/src/stitch_mcp.rs` — Stitch MCP Endpoint
- [x] HTTP client for `https://stitch.googleapis.com/mcp`
- [x] JSON-RPC 2.0 payload with `generate_screen_from_text`
- [x] Include `DESIGN.md` via `include_str!`

## ✅ Step 8: Update `src-tauri/src/lib.rs` — Register MCP module & persistence commands
- [x] Add `mod stitch_mcp;`
- [x] Register `stitch_mcp::generate_ui_via_mcp` command
- [x] Load persisted key on startup into StitchState from SQLite

## ✅ Step 9: Update `src-tauri/src/stitch.rs` — Persist key to SQLite on set
- [x] Accept `db_state` parameter in `set_stitch_key`
- [x] Call `db::save_api_key()` when key is set

## ✅ Step 10: Register Pinia in `src/main.ts`
- [x] Add `createPinia()` and `app.use()`

## ✅ Step 11: Create `AppShell.vue` — 3-Pane App Shell Layout
- [x] Global sidebar (left, 64rem) with branding, nav/status, bridge status, API key status, autopilot toggle
- [x] Context header (top) with breadcrumb navigation, API key status indicator
- [x] Execution canvas (center) with API key onboarding card, chat view, DAG view, logs view
- [x] Install `@lucide/vue` icons
- [x] Wire up pinia store for API key save, WebSocket bridge connection status

## ✅ Step 12: Refactor `App.vue` — Clean root shell
- [x] Background noise overlay + paper grain SVG
- [x] Mount `AppShell` as the single child component

