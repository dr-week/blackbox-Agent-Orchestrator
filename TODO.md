# Implementation Plan — Stitch API Key Bridge & Retro-Futuristic Design

## Step 1: Rewrite `src-tauri/src/stitch.rs` — API Key Bridge Pattern ✅
- [x] Replace CLI subprocess with stateful `AppState` containing `stitch_api_key: Arc<Mutex<Option<String>>>`
- [x] Add `set_stitch_key` command
- [x] Add `dispatch_plan_to_blackbox` command (Gemini API → format → WebSocket dispatch)

## Step 2: Update `src-tauri/src/lib.rs` — Register New State & Commands ✅
- [x] Merge `stitch_api_key` field into existing `AppState`
- [x] Initialize `stitch_api_key` in `run()`
- [x] Register `set_stitch_key` and `dispatch_plan_to_blackbox` handlers

## Step 3: Create `src/stores/orchestrator.ts` — Pinia Store ✅
- [x] Add `initStitchKey(key)` → `invoke('set_stitch_key', { key })`
- [x] Add `runPipeline(userPrompt)` → `invoke('dispatch_plan_to_blackbox', { prompt })`

## Step 4: Update `orchestrator-app/package.json` — Add Dependencies ✅
- [x] Add `pinia` to dependencies
- [x] Add `tailwindcss`, `postcss`, `autoprefixer` to devDependencies

## Step 5: Create `tailwind.config.js` — Synthwave Design Tokens ✅
- [x] Define `synth` colors (dark, card, cyan, neonBlue, violet, magenta)
- [x] Define `boxShadow` utilities (deep-cyan, deep-violet, neon-pill)

## Step 6: Create `postcss.config.js` — PostCSS Setup ✅
- [x] Enable `tailwindcss` and `autoprefixer` plugins

## Step 7: Update `src/styles.css` — Add Tailwind Directives ✅
- [x] Add `@tailwind base; @tailwind components; @tailwind utilities;`
- [x] Add CSS custom properties for synthwave tokens as fallback

## Step 8: Create `src/components/RetroOverlayWindow.vue` ✅
- [x] Volumetric glow background (radial blobs with blur)
- [x] SVG paper grain texture overlay (feTurbulence)
- [x] Neon bar accent (gradient)
- [x] Slot content container
- [x] Action pill button with deep glow

## Step 9: Install Dependencies & Verify Build ✅
- [x] Run `npm install` in orchestrator-app — 80 packages added
- [x] Verify Vite build — 22 modules transformed, built in 2.20s

