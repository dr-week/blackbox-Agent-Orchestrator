# Blackbox AI Consistency Optimizations — Implementation Tracker

## Phase 1A: Local DB File Hashing (State Tracking) ✅
- [x] 1. Add `md-5` dependency to `Cargo.toml`
- [x] 2. Update `db.rs` with `file_snapshots` table + CRUD operations
- [x] 3. Create `file_tracker.rs` module (MD5 hash, AST summary, hash comparison)
- [x] 4. Add `check_file_hashes` and `track_file` Tauri commands in `lib.rs`
- [x] 5. Integrate pre-flight hash check into `orchestrator.rs`

## Phase 1B: Closed-Loop Build Verification ✅
- [x] 6. Create `build_verifier.rs` module (vue-tsc subprocess, error parsing, retry logic)
- [x] 7. Add `verify_build` and `fix_with_blackbox` Tauri commands in `lib.rs`
- [x] 8. Integrate build verification into `orchestrator.rs` pipeline
- [x] 9. Add `verify_build` command handler in `vscode-bridge/src/extension.ts`

## Phase 1C: Unified Diff Patching ✅
- [x] 10. Add unified diff parser + applier in `vscode-bridge/src/extension.ts`
- [x] 11. Add `apply_patch` command handler in extension.ts
- [x] 12. Update `payload.rs` with patch_format fields and UnifiedPatch structs

## Phase 1D: Multi-Agent Chairman Evaluation ✅
- [x] 13. Add multi-agent config structs in `payload.rs`
- [x] 14. Implement concurrent model dispatch + chairman scoring in `orchestrator.rs`
- [x] 15. Add `orchestrate_multi_agent` command in `lib.rs`
- [x] 16. Update Vue frontend for multi-agent mode controls

## Phase 2: Launch Setup & Final Testing ⬜
- [ ] 17. Build Rust backend: `cd orchestrator-app/src-tauri && cargo build`
- [ ] 18. Run `npm install` in orchestrator-app and vscode-bridge
- [ ] 19. Build verification: TypeScript compilation check
- [ ] 20. Run dev server and verify UI

