<div align="center">

<p align="center">
  <img src="assets/hero-banner.png" alt="CutFlow Studio Obsidian Hero Banner" width="100%" />
</p>

<h1>CutFlow Studio - Non-Destructive Rust NLE &amp; Autonomous AI Content Factory</h1>

<p>
  <strong>Edit videos purely for creative enjoyment while your AI agents work 24/7 in the background: Native <code>48kHz</code> Rust Audio/Video Core, Tauri v2 Obsidian Studio, Mobile Web Remote &amp; 32-Tool <code>cutflow mcp</code> Server</strong>
</p>

<p>
  <a href="https://cut-flow-studio.netlify.app"><img src="https://img.shields.io/badge/Live_Website-cut--flow--studio.netlify.app-ec4899?style=for-the-badge&logo=netlify&logoColor=white" alt="Live Website"></a>
  <a href="#-dual-life-workflow-edit-for-fun-agents-run-the-factory"><img src="https://img.shields.io/badge/Architecture-Human_Fun_+_Agent_Factory-0f172a?style=for-the-badge" alt="Architecture"></a>
  <a href="docs/MCP_TOOLS_REFERENCE.md"><img src="https://img.shields.io/badge/MCP_Server-32_Native_Tools-06b6d4?style=for-the-badge" alt="32 MCP Tools"></a>
  <a href="docs/RUST_ARCHITECTURE.md"><img src="https://img.shields.io/badge/Core-Rust_48kHz_+_Tauri_v2-10b981?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Core"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Showcase-Docs_%26_Snippets_(MIT)-f59e0b?style=for-the-badge" alt="Showcase License"></a>
</p>

<p>
  <a href="https://t.me/dmitry_vac"><img src="https://img.shields.io/badge/Telegram-10b981?style=flat-square&logo=telegram&logoColor=white" alt="Telegram"></a>
  <img src="https://img.shields.io/badge/Local_AI-Whisper.cpp_%7C_Silero_VAD_%7C_Piper_ONNX-0284c7?style=flat-square" alt="Local AI">
  <img src="https://img.shields.io/badge/Audio_DSP--14_LUFS_%7C_Acrossfade_%7C_Sidechain-0d9488?style=flat-square" alt="Broadcast Audio">
  <img src="https://img.shields.io/badge/Hardware-AVX1_Safe_+_NVENC%2FVAAPI%2FQSV-6366f1?style=flat-square" alt="Hardware Acceleration">
</p>

<br/>

> **Repository Scope Notice:** This repository is the **public architecture showcase, documentation, Rust reference snippet collection, and MCP agent playbook** for **CutFlow Studio**. Complete commercial desktop/CLI application sources are kept private; everything here documents the live system architecture, UI/UX workflow, `.cutflow.json` non-destructive format, and production MCP agent pipelines.

</div>

---

## 🎯 Dual-Life Workflow: Edit for Fun, Let Agents Run the Content Factory

Those days of spending 6 hours scrubbing dead air, hand-typing subtitles, fixing clipped mics, and cropping 16:9 streams into vertical 9:16 Reels are over.

**CutFlow Studio splits media production into two synchronized worlds:**

1. **Your World (Creative Play &amp; Craft):** Open the dark **Obsidian Desktop Studio** whenever *you* feel like polishing a flagship story, sliding an interactive **3-Way Color Wheel**, tweaking **Hormozi kinetic titles** on track `T1`, dragging clips on a beat-snapped canvas, or stepping away to your couch to review frames from your phone via `cutflow serve`.
2. **Your Agent's World (24/7 Automated Content Factory):** Connect **Antigravity, Claude Code, Cursor, Codex CLI, or OpenCode** via `cutflow mcp` (**32 native tools**). While you enjoy your day, your AI agent ingests 3-hour podcasts, removes silences and retakes, runs Face-Track `9:16` reframing, layers B-Roll on `V2`, ducks music on `A3`, masters audio to `-14 LUFS`, audits the render from a single storyboard image, and queues ready-to-publish videos and YouTube covers.

<p align="center">
  <img src="assets/agent-factory-flow.png" alt="Dual-Life Workflow: Creator Play and 24/7 AI Agent Content Factory" width="100%" />
</p>

---

## 🖥️ Obsidian Desktop Studio Showcase

<table>
  <tr>
    <td width="50%" align="center" valign="top">
      <strong>Obsidian Launchpad &amp; Recent Project Thumbnails</strong><br/><br/>
      <img src="assets/screen-welcome.png" alt="CutFlow Studio Welcome Screen" width="100%"/><br/><br/>
      <sub>Drag-and-drop entry with instant local directory memory, 1-click Quick Transcribe (<code>SRT</code>/<code>ASS</code>/<code>TXT</code>), recent project frame previews, and zero-cloud hardware readiness checks.</sub>
    </td>
    <td width="50%" align="center" valign="top">
      <strong>Transcript-Driven + 6-Track Non-Destructive Canvas</strong><br/><br/>
      <img src="assets/screen-editor.png" alt="CutFlow Studio Multitrack Editor" width="100%"/><br/><br/>
      <sub>Click words to mute/cut speech, monitor 3-level Glitch Detection highlights, and scrub independent <code>T1</code>, <code>V1</code>, <code>V2</code>, <code>A1</code>, <code>A2</code>, and <code>A3</code> tracks with magnetic Beat-Snap.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top">
      <strong>Kinetic Title Styler &amp; 9:16 Social Safe Zones</strong><br/><br/>
      <img src="assets/screen-titles.png" alt="CutFlow Studio Title Builder" width="100%"/><br/><br/>
      <sub>1-click presets (<code>Hormozi Pop</code>, <code>Shorts Card</code>, <code>YouTube Cinema</code>, <code>Neon Cyber</code>) with live draggable on-canvas positioning and automatic <code>9:16</code> UI overlay safe zones.</sub>
    </td>
    <td width="50%" align="center" valign="top">
      <strong>Multi-Engine AI Voiceover (<code>A2</code>) &amp; Music Ducking (<code>A3</code>)</strong><br/><br/>
      <img src="assets/screen-voice.png" alt="CutFlow Studio Voiceover and Audio Tracks" width="100%"/><br/><br/>
      <sub>Switch seamlessly between offline neural <code>Piper (.onnx)</code>, <code>Edge-TTS</code>, <code>OpenAI TTS</code>, <code>ElevenLabs</code>, and <code>Google AI Studio</code> with automatic Ripple Fit and sidechain ducking on <code>A3</code>.</sub>
    </td>
  </tr>
</table>

---

## ⚡ Why Rust + Non-Destructive JSON Beats Traditional Scripts

| Bottleneck in Naive Video Scripts | How CutFlow Studio Solves It |
| :--- | :--- |
| **LLM Context Explosion** | `analyze_media(compact=true)` + `query_transcript(range="0..15s")` cut token consumption by up to **~90%**, while `cutflow_inspect_storyboard` lets the agent audit the entire edit in **1 timestamped image**. |
| **Bloated FFmpeg Filter Graphs** | Instead of stacking 400 `aselect`/`acrossfade` nodes that crash on long videos, `cutflow-core` splices **48kHz `f32le` stereo PCM natively in Rust** with symmetric 20ms crossfades and J/L-cut timing. |
| **Destructive Renders &amp; Lost Work** | Every GUI click, phone edit, and MCP tool call applies atomic patches (`TrackTarget`) to `.cutflow.json` (plus crash-safe recovery autosave), never altering source footage. |
| **Weak Hardware &amp; Multi-Hour Crashes** | Built with `GGML_AVX2=OFF` so local AI runs safely on classic CPUs (`i7-2670QM`), paired with `720p ultrafast` Smart FX preview caching and checkpoint-resumable 15-min `cutflow_chunk_render` chapters (`NVENC`/`VAAPI`/`QSV`/`x264`). |

---

## 🏗️ System Architecture

```mermaid
flowchart TB
    subgraph Human["Creator Surfaces (Play & Direction)"]
        GUI["Obsidian Desktop GUI (Tauri v2 + React 18)\nLive Gizmo · T1/V1/V2/A1/A2/A3 · Auto-Save"]
        MOB["Mobile Web Studio (cutflow serve)\nLAN / VPN Cut, Trim & Live Frame Preview"]
    end

    subgraph Agents["Autonomous Agent Swarm (24/7 Content Factory)"]
        MCP["MCP Clients (Antigravity / Claude / Cursor / Codex)\ncutflow mcp (32 stdio JSON-RPC 2.0 Tools)"]
        WCH["Unattended Folder Daemon\ncutflow watch --in ./inbox --out ./ready --webhook ..."]
    end

    JSON[("Atomic .cutflow.json + Director Memory\nLive HTTP/WebSocket Bridge Sync")]

    subgraph RustCore["Rust Engine Workspace (4 Crates)"]
        CORE["cutflow-core\nSilero VAD · whisper.cpp · 48kHz DSP · Glitch Detector\nSmart Reframe · LUTs · 3-Way Wheels · Stems"]
        TTS["cutflow-tts\nPiper ONNX · Edge-TTS · OpenAI · ElevenLabs · Gemini"]
        PIPE["FFmpeg Hardware & QA Pipeline\nNVENC/VAAPI/QSV/x264 · -14 LUFS · blackdetect/freezedetect"]
    end

    GUI <-->|"Atomic Patch + WS"| JSON
    MOB <-->|"HTTP API + /api/frame"| JSON
    MCP <-->|"Token-Lean JSON + State Bridge"| JSON
    WCH -->|"Auto-Ingest"| CORE
    JSON --> CORE
    CORE --> TTS
    CORE --> PIPE
```

---

## 🧬 Architecture Highlights &amp; Rust Code Previews

### 1. Token-Lean JSON-RPC 2.0 MCP Server (`32` Native Tools)
Connect any MCP-capable agent directly with [`examples/mcp_config.json`](examples/mcp_config.json). Tools cover media probing, Silero VAD + Whisper indexing, time-sliced transcript queries, multi-track `EditOp` patches, stock search, B-Roll attachment, TTS voiceover generation, beat snapping, AI stem separation, storyboard stitching, color grading, chunked multi-hour rendering, 1-image visual QA, and live two-way desktop GUI sync (`cutflow_gui_state`).

<p align="center">
  <img src="assets/code-card-mcp-router.png" alt="Rust MCP Router and Atomic Project Persistence" width="88%" />
</p>

<details>
<summary><strong>[Inspect Reference Rust Snippet &amp; MCP Config: <code>examples/rust_snippets/03_mcp_jsonrpc_server.rs</code>]</strong></summary>

- **Full MCP Tool Catalog (32 Tools):** [`docs/MCP_TOOLS_REFERENCE.md`](docs/MCP_TOOLS_REFERENCE.md)
- **Drop-In Agent Config:** [`examples/mcp_config.json`](examples/mcp_config.json)
- **Rust Reference Snippet:** [`examples/rust_snippets/03_mcp_jsonrpc_server.rs`](examples/rust_snippets/03_mcp_jsonrpc_server.rs)
- **Autonomous Factory Playbook:** [`examples/agent_content_factory.md`](examples/agent_content_factory.md)

</details>

---

### 2. Zero-Click Native 48kHz Rust Audio Splicer &amp; Mastering
Rather than generating brittle thousand-line FFmpeg filter strings on multi-hour speech cuts, `cutflow-core` processes 48kHz interleaved `f32le` stereo buffers directly in Rust with symmetric crossfades, J/L-cut anticipation/carryover, clean room-tone fill, per-track `A1`/`A3` ducking envelopes, and two-pass broadcast `-14 LUFS` / `-1 dBTP` normalization.

<p align="center">
  <img src="assets/code-card-native-dsp.png" alt="Rust 48kHz Native Stereo Audio Splicer" width="88%" />
</p>

<details>
<summary><strong>[Inspect Reference Rust Audio Snippet: <code>examples/rust_snippets/02_native_48k_splice.rs</code>]</strong></summary>

- **Native 48kHz PCM Crossfade Snippet:** [`examples/rust_snippets/02_native_48k_splice.rs`](examples/rust_snippets/02_native_48k_splice.rs)
- **Multi-Track `TrackTarget` Algebra:** [`examples/rust_snippets/01_track_patch_ops.rs`](examples/rust_snippets/01_track_patch_ops.rs)

</details>

---

### 3. Independent Multi-Track Edits &amp; Deterministic 720p Smart FX Cache
Heavy `.cube` LUTs and 3-Way Color Wheels stay buttery smooth even on thin laptops thanks to a fingerprint + grade-hash `720p ultrafast` preview cache, while edits cleanly target `T1`, `V1`, `V2`, `A1`, `A2`, `A3`, or `ALL` without shifting locked music rhythms (`V1` Freeze/Black Hold Masks).

<p align="center">
  <img src="assets/code-card-smart-cache.png" alt="Rust TrackTarget and 720p Smart FX Cache" width="88%" />
</p>

<details>
<summary><strong>[Inspect Smart FX Cache &amp; Sample Timeline Schema: <code>examples/sample_project.cutflow.json</code>]</strong></summary>

- **Deterministic Cache Snippet:** [`examples/rust_snippets/04_smart_fx_cache.rs`](examples/rust_snippets/04_smart_fx_cache.rs)
- **Non-Destructive Timeline Schema:** [`examples/sample_project.cutflow.json`](examples/sample_project.cutflow.json)
- **Deep Rust Crate Overview:** [`docs/RUST_ARCHITECTURE.md`](docs/RUST_ARCHITECTURE.md)

</details>

---

## 🤖 The Autonomous Content Factory in Action (5 MCP Calls)

Give your agent a 3-hour recording and step away. With [`examples/agent_content_factory.md`](examples/agent_content_factory.md), your agent executes:

1. **`analyze_media(path, compact=true)`** - Probes VFR/CFR, segments speech with Silero VAD (automatically preserving the full clip if zero speech is found in music/AI footage), transcribes via `whisper.cpp`, and returns a compact ~300-token project summary.
2. **`cutflow_smart_cut_shorts(max_clips=5, reframe="smart_track")`** - Mines chapters, keywords, and peak vocal energy to produce 5 standalone `9:16` Shorts projects with speaker tracking and safe-zone `T1` hooks.
3. **`cutflow_detect_beats` + `add_sfx_events`** - Aligns B-Roll (`V2`) and built-in punchy `boom`/`whoosh`/`riser` SFX to musical beats.
4. **`cutflow_inspect_storyboard(samples=5)`** - Audits the before/after visual state, `T1/V2/A2/Color` overlays, and pacing in **one** ultra-compact contact sheet image.
5. **`grab_thumbnail_frame` + `qa_audit`** - Extracts the sharpest motion-deblurred PNG cover and confirms zero black/frozen frames at `-14 LUFS` before final delivery.

---

## 📁 Repository Map

```text
cutflow-studio/
├── README.md                                  # Showcase architecture & Dual-Life Content Factory overview
├── assets/                                    # Obsidian hero banner, UI screens & syntax-highlighted Rust cards
├── docs/
│   ├── MCP_TOOLS_REFERENCE.md                 # Complete reference for all 32 native MCP tools
│   └── RUST_ARCHITECTURE.md                   # 4-crate Rust workspace, hardware acceleration & audio DSP notes
└── examples/
    ├── mcp_config.json                        # Drop-in Antigravity / Claude Code / Cursor MCP config
    ├── agent_content_factory.md               # End-to-end 5-call agent automation playbook + watch daemon
    ├── sample_project.cutflow.json            # Annotated non-destructive multi-track timeline schema
    └── rust_snippets/
        ├── 01_track_patch_ops.rs              # Multi-track TrackTarget & lossless segment algebra
        ├── 02_native_48k_splice.rs            # Native 48kHz f32le stereo splicing & seam crossfades
        ├── 03_mcp_jsonrpc_server.rs           # Stdio JSON-RPC 2.0 MCP router & atomic project persistence
        └── 04_smart_fx_cache.rs               # Hash-keyed 720p ultrafast FX preview cache builder
```

---

## 🔗 Ecosystem Suite

Explore other production AI automation, MCP, and systems repositories by [`@jolds8888-blip`](https://github.com/jolds8888-blip):

- [**`agy-mission-control-v2`**](https://github.com/jolds8888-blip/agy-mission-control-v2) - Full-scale Telegram Director for Antigravity 2.0 with Voice STT, Walk-Away hook approvals &amp; parallel worker pools
- [**`n8n-ai-cost-guard`**](https://github.com/jolds8888-blip/n8n-ai-cost-guard) - Zero-dependency Go LLM firewall, daily USD budget caps &amp; prompt loop circuit breaker
- [**`ast-context-slicer`**](https://github.com/jolds8888-blip/ast-context-slicer) - Zero-dependency Python AST MCP server cutting LLM token usage by 89.3%
- [**`quant-crypto-bot-architecture`**](https://github.com/jolds8888-blip/quant-crypto-bot-architecture) - Polyglot Rust L2 orderbook + Go execution gateway + Python/PyTorch quant architecture
- [**`hybrid-vfx-skills-v2`**](https://github.com/jolds8888-blip/hybrid-vfx-skills-v2) - Git Release Reel generator, Canvas ARAP Pin Picker &amp; beat-synced CPU VFX

---

## 🤝 Custom AI Media Pipelines &amp; Bespoke Systems

> Interested in **CutFlow Studio**, custom **Rust + FFmpeg content factories**, **MCP agent orchestration**, or private automation builds?
>
> <a href="https://cut-flow-studio.netlify.app"><img src="https://img.shields.io/badge/Visit-Official_Website-ec4899?style=for-the-badge&logo=netlify&logoColor=white" alt="Official Website"></a>
> <a href="https://t.me/dmitry_vac"><img src="https://img.shields.io/badge/Message_on-Telegram-10b981?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram"></a>

<div align="center">
  <br/>
  Built with Rust, Tauri &amp; FFmpeg by <strong>Dmitry</strong> (<a href="https://github.com/jolds8888-blip"><code>@jolds8888-blip</code></a>)
</div>
