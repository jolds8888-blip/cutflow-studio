# CutFlow Studio — Rust Architecture & Engineering Notes

## 1. 4-Crate Rust Workspace + Tauri v2 Frontend

CutFlow Studio is structured as a modular Rust workspace paired with a React 18 + TypeScript Obsidian desktop UI:

- **`cutflow-core`** — Pure media & timeline intelligence crate:
  - Media probing & deep VFR/CFR detection via `ffprobe`
  - Silero VAD speech/silence segmentation via `ort` (ONNX Runtime), with automatic 0-segment fallback so music/AI clips remain intact
  - Local `whisper.cpp` transcription (`whisper-rs`) + word alignment & 3-level Glitch Detector (fillers, acoustic spikes, script mismatch)
  - Native 48kHz `f32le` stereo audio splicer (`audio_splice.rs`) supporting symmetric crossfades, J/L cuts, room tone fill, essential DSP, 5-band EQ & two-pass `-14 LUFS` mastering
  - Multi-track non-destructive `.cutflow.json` patch engine (`T1`, `V1`, `V2`, `A1`, `A2`, `A3`), beat detection, stem separation, `.cube` 3D LUTs, 3-Way Color Wheels, Smart Reframe, and checkpointed chunked rendering
  - Deterministic `720p ultrafast` Smart FX preview caching (`smart_cache.rs`)
- **`cutflow-tts`** — Unified voiceover synthesis layer supporting offline `Piper` (`.onnx`), `Edge-TTS`, `OpenAI TTS`, `ElevenLabs`, and `Google AI Studio`.
- **`cutflow-cli`** — Multi-mode `cutflow` binary exposing CLI subcommands, `cutflow mcp` (stdio JSON-RPC 2.0 server with 32 tools), `cutflow batch`, `cutflow watch` (automated folder daemon), and `cutflow serve` (LAN/VPN mobile web studio with live frame preview).
- **`cutflow-studio` (`src-tauri` + `src/`)** — Native Linux desktop application featuring Obsidian & Warm Milk themes, EN/RU localization, atomic autosave recovery, close-confirmation guard, live Canvas multi-track timeline with Beat-Snap, interactive preview Transform Gizmo, and a WebSocket/HTTP bridge for simultaneous AI agent sync.

## 2. Built for Both Lean Laptops and Multi-Hour Studios

- **Sandy Bridge Safe Execution:** Compiled without AVX2/FMA requirements (`GGML_AVX2=OFF`, `GGML_FMA=OFF`) so whisper/ONNX pipelines run smoothly even on classic quad-core laptops (`Intel i7-2670QM` / 16 GB RAM) with zero `SIGILL` crashes.
- **Hardware-Adaptive Acceleration:** `cutflow_detect_hw` detects `NVENC`, `VAAPI`, `QSV`, or falls back cleanly to `libx264` when running chunked multi-hour renders (`cutflow_chunk_render`).
- **Atomic File Discipline:** Project edits and autosaves write to `.tmp` and atomically rename, ensuring zero timeline corruption even during sudden power loss or simultaneous GUI + MCP editing.
