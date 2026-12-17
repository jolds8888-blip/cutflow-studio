# Autonomous Content Factory Playbook (CutFlow MCP)

> **Philosophy:** Video editing should feel like creative play when *you* open the Studio GUI. Everything repetitive — ingestion, silence pruning, vertical reframing, B-Roll matching, loudness normalization, thumbnail capture, and QA checks — runs autonomously via `cutflow mcp` while you enjoy your time.

## End-to-End 5-Call Agent Loop (< 3,000 LLM Tokens)

Instead of dumping huge transcripts or raw video bytes into your LLM context window, an AI agent (Antigravity, Claude Code, Cursor, Codex, OpenCode) drives the entire Rust pipeline with compact JSON payloads and 1-image storyboard verification:

### Step 1: Compact Probe + VAD + Whisper Index
```json
{
  "tool": "analyze_media",
  "arguments": {
    "path": "./raw/stream_3hours.mp4",
    "compact": true,
    "save_project": "./work/stream_3h.cutflow.json"
  }
}
```
*Returns a ~300-token summary: VFR status, Silero VAD speech/silence map, detected glitches/fillers, and project handle.*

### Step 2: Slice Only High-Energy Topics Into 9:16 Shorts
```json
{
  "tool": "cutflow_smart_cut_shorts",
  "arguments": {
    "project_path": "./work/stream_3h.cutflow.json",
    "out_dir": "./output/shorts",
    "max_clips": 5,
    "min_sec": 28,
    "max_sec": 56,
    "keywords": ["architecture", "automation", "rust"],
    "reframe": "smart_track",
    "add_hook_titles": true,
    "render_videos": true
  }
}
```
*Uses chapters, keyword hits, speech energy, Smart Face-Track `9:16` reframing, safe-zone `T1` hooks, and two-pass `-14 LUFS` audio mastering.*

### Step 3: Enrich a Selected Short With B-Roll, Beat-Snap & SFX
```json
{ "tool": "cutflow_detect_beats", "arguments": { "project_path": "./output/shorts/clip_01.cutflow.json" } }
```
```json
{
  "tool": "add_sfx_events",
  "arguments": {
    "project_path": "./output/shorts/clip_01.cutflow.json",
    "events": [
      { "path": "builtin://boom", "at_ms": 0, "gain_db": -5 },
      { "path": "builtin://whoosh", "at_ms": 3400, "gain_db": -4 }
    ]
  }
}
```

### Step 4: One-Image Before/After Visual Inspection
```json
{
  "tool": "cutflow_inspect_storyboard",
  "arguments": {
    "project_path": "./output/shorts/clip_01.cutflow.json",
    "rendered_video_path": "./output/shorts/clip_01.mp4",
    "samples": 5
  }
}
```
*Generates 1 lightweight contact sheet with burned-in timecodes and track status (`T1/V2/A2/Color/Aspect`) so the agent audits visual quality in a single image call.*

### Step 5: Sharp Thumbnail Cover & Broadcast QA Gate
```json
{ "tool": "grab_thumbnail_frame", "arguments": { "video_path": "./output/shorts/clip_01.mp4", "timestamp_sec": 2.4, "output_path": "./output/shorts/clip_01_cover.png" } }
```
```json
{ "tool": "qa_audit", "arguments": { "video_path": "./output/shorts/clip_01.mp4" } }
```
*Verifies zero black frames (`blackdetect`), zero frozen frames (`freezedetect`), and true-peak `-1 dBTP` / `-14 LUFS` loudness before delivering to your publish queue.*

## Unattended Server Watch Daemon

Drop raw recordings into a folder from your phone or OBS — `cutflow watch` processes them continuously:

```bash
cutflow watch \
  --in /srv/media/inbox \
  --out /srv/media/ready \
  --preset shorts \
  --webhook https://your-n8n-or-telegram-hook.example/notify
```
Completed source clips are safely moved to `/srv/media/inbox/done/`.
