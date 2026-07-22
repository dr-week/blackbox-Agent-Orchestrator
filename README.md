# Blackbox Agent Orchestrator ("The AI Sandwich")

Welcome to the Blackbox Agent Orchestrator. Because copying and pasting from a browser window to your IDE was burning far too many calories, and we needed an excuse to write Rust. 

This is a local desktop application that orchestrates a multi-model pipeline, bullying Gemini and Blackbox AI into writing code for you via WebSockets. 

## 🏆 What We Have Achieved (It Actually Works)
*   **The Desktop Runtime:** Built a native app shell using Tauri v2 (Rust) and Vue 3. We used Rust mostly so we can casually mention it in conversations and feel superior.
*   **The 3-Phase Pipeline:** Successfully wired the orchestration loop: Google Stitch CLI (UI Generation) -> Gemini API (Architectural Planning) -> WebSocket Bridge (`ws://127.0.0.1:5813`) -> VS Code Extension.
*   **Forced AI Compliance:** Hardcoded strict YAML frontmatter skills (`vue3-liquid-glass/SKILL.md`) that ban the AI from doing partial regex replacements. The VS Code bridge now parses unified `.patch` diffs and applies them via the `WorkspaceEdit` API. No more AI hallucinations destroying the file.
*   **Database Logging:** Embedded SQLite (`orchestrator.db`) to track execution history, plans, and goals, mostly so we have an audit trail of exactly when the AI started losing its mind.
*   **Analog UI Design:** Implemented a "Liquid Glass" design system with deep translucency and intentional SVG analog noise. We made it look slightly imperfect on purpose to trick people into thinking a human designed it.

## 🔮 The Future (Impending Doom & Upgrades)
*   **Monaco Diff Viewer:** Integrate a side-by-side Monaco diff view in the Vue UI. A visual GUI so you can reject the AI's garbage code *before* it commits to your disk.
*   **Closed-Loop Build Verification:** Rust will automatically execute `npm run build` via `std::process::Command` after the Blackbox handoff. If the build fails, Rust will package the `stderr` trace and yell at the AI to fix its own mess (max 3 retries).
*   **Multi-Agent Chairman:** Dispatch tasks to multiple LLMs simultaneously, forcing them to argue in a "multi-agent" mode until a Chairman model decides which code is least likely to crash production.
*   **Auto-Git Commits:** Automated `git add .` and `git commit`, ensuring the AI takes full blame in the `git blame` history.

