# PF Synth Preset Editor

This repo contains a Yew-based web UI and a Rust backend for editing and rendering PF synth presets.

Quick links
- System Spec: pf_synth_preset_editor_spec.md
- Frontend Style Spec: pf_synth_preset_editor_frontend_spec.md
- User Stories & E2E: USER_STORIES.md
- Project Scope (early umbrella): PROJECT_SPEC.md

What you need to know
- Single-user, filesystem storage. Each preset = one JSON file under `data/presets/`.
- Identity = SHA-256 of canonical structural JSON (sorted keys; f32 raw bits as hex).
- API endpoints (Axum): list/load/save/delete presets; render to PNG (POST and optional GET by hash).
- Rendering: square black canvas, orange stroke; sizes: 512/1080/2160; deterministic outputs.
- Frontend: split panes (left controls, right image), activation grid (binary/counts), per-cell undo, debounce render, accessible.

Getting started
- Backend: see pf_synth_preset_editor_spec.md → API & config (DATA_DIR, INDEX_NAME, RENDER_TMP_DIR).
- Frontend: Yew + Trunk; use split layout, call POST /api/render for preview.

LLM hint
- For full context, read pf_synth_preset_editor_spec.md first, then the frontend spec, then USER_STORIES.md.
