# CutFlow MCP Tools Reference (32 Native Tools)

CutFlow Studio exposes all 32 video, audio, visual inspection, and GUI orchestration tools through a single zero-bloat stdio binary:

```bash
cutflow mcp
```

## 1. Ingestion, Token-Lean Querying & Multi-Track Editing
| Tool | Purpose | Token-Saving Design |
| :--- | :--- | :--- |
| `cutflow_probe` | Media metadata, resolution, FPS & VFR/CFR check | Compact single JSON object |
| `analyze_media` | VFR + Silero VAD + `whisper.cpp` + 3-level Glitch Detector | `compact=true` returns ~300 tokens + `.cutflow.json` handle |
| `query_transcript` | Slice transcript by time (`0..15s`) or filter (`glitches`/`pauses`/`words`) | Reads only requested slice instead of huge transcripts |
| `apply_edits` | Non-destructive `EditOp` patches across `ALL/T1/V1/V2/A1/A2/A3` | Incremental JSON patches + atomic file sync |
| `cutflow_apply_v1_hold` | Place Freeze-Frame or Black Hold masks on `V1` | Preserves `A1`/`A3` music rhythm without ripple shifts |
| `export_timeline` | Export timeline to DaVinci Resolve / Premiere `FCPXML` or `CMX 3600 EDL` | Portable NLE interchange |

## 2. Autonomous Content Factory & Storyboard Assembly
| Tool | Purpose | Automation Highlight |
| :--- | :--- | :--- |
| `cutflow_auto_montage` | One-call pipeline: analyze -> prune silences -> Smart Zoom -> Color/Audio -> `-14 LUFS` -> QA | Turn raw footage into finished Shorts in 1 call |
| `cutflow_smart_cut_shorts` | Slice multi-hour podcast/stream into `N` vertical `9:16` Shorts | Ranks by chapters, keywords & speech energy + adds safe-zone `T1` hooks |
| `assemble_storyboard` | Stitch multi-clip arrays + Ken Burns images + `xfade` + VO + music + SFX | Turns AI-generated video/image assets into a finished film |
| `batch_process` | Process entire folders with presets (`youtube`, `shorts`, `square`, `hook`, `clean`, `draft`) | Outputs compact `batch_summary.json` |

## 3. Audio DSP, Voiceover, Stems & Beat-Sync
| Tool | Purpose | Engine Details |
| :--- | :--- | :--- |
| `cutflow_generate_tts` | Synthesize voiceover on `A2` (`edge_tts`, `piper`, `openai`, `elevenlabs`, `google_ai_studio`) | Auto Ripple Fit & `A1` ducking |
| `cutflow_separate_stems` | 2-stem (`vocals`/`instrumental`) or 4-stem (`vocals`/`drums`/`bass`/`other`) split | Enables clean lyrics transcription & karaoke remixes |
| `cutflow_detect_beats` | Spectral onset flux beat detection | Stores `beat_markers_ms` for Beat-Snap cuts & B-Roll |
| `add_sfx_events` | Overlay timestamped SFX (`builtin://whoosh`, `pop`, `boom`, `riser`, `click`, local WAV/MP3) | Procedural 48kHz PCM + native Rust mix |

## 4. Visual Polish, B-Roll, Color Grading & Reframing
| Tool | Purpose | Engine Details |
| :--- | :--- | :--- |
| `cutflow_search_stock` | Search local folders, Wikimedia Commons (zero-key), Pexels, Pixabay, Unsplash, Freesound | Multi-provider stock ingestion |
| `cutflow_add_broll` | Attach local or remote B-Roll onto `V2` with PiP, transition & Chroma Key | Auto-syncs open Tauri GUI |
| `apply_color_grade` | Brightness, contrast, saturation, temperature, auto-contrast & `.cube` 3D LUTs | Matches GUI preview via Smart FX Cache |
| `cutflow_color_wheels` | 3-Way Color Wheels (`shadows`/`midtones`/`highlights` RGB), tonal S-curve & skin protection | DaVinci-style grading via MCP |
| `cutflow_auto_reframe` | `16:9 -> 9:16` Smart Subject Tracking (`smart_track`, `blur_canvas`, `crop_fill`) + Privacy Blur boxes | Keyframed speaker tracking |
| `cutflow_ai_bg_mask` | CPU background separation (`portrait_blur`, `replace_color`, `remove_bg_alpha`) | Local `rembg` / OpenCV or Colab GPU |

## 5. Multi-Hour Cinema Scale & Director Memory
| Tool | Purpose | Scale Benefit |
| :--- | :--- | :--- |
| `cutflow_detect_hw` | Probe available hardware encoders (`NVENC`, `VAAPI`, `QSV`, `x264`) | Adaptive workstation & laptop acceleration |
| `cutflow_chunk_render` | Checkpoint-resumable 15-30 min chapter rendering + lossless `-c copy` stitch | Handles 5-10+ hour footage on 16 GB RAM laptops |
| `cutflow_build_proxy_index` | Segmented `540p` fast proxy index with crash-safe progress | Zero UI lag on massive timelines |
| `cutflow_detect_takes` / `cutflow_select_take` | Cluster repeated takes by fuzzy transcript similarity and keep the cleanest delivery | Cuts retakes automatically |
| `cutflow_director_memory` | Persistent creative brief, chapters, director notes & camera-bin audio sync offsets | Keeps multi-day agent edits coherent |

## 6. Visual QA, Covers & Live Two-Way GUI Bridge
| Tool | Purpose | Output |
| :--- | :--- | :--- |
| `cutflow_inspect_storyboard` | Generate a single BEFORE/AFTER contact sheet with burned-in timecodes & track status | Full visual verification in **1 image** |
| `extract_keyframes` | Scene change detection (`FFmpeg scdet`) + timestamped contact sheet | Works on silent/music/AI B-Roll videos |
| `extract_frames` | Extract lightweight JPEGs at arbitrary timestamps | Spot frame inspection |
| `grab_thumbnail_frame` | Pick sharpest de-blurred frame within +-1s (`thumbnail` filter) | Ready-to-use YouTube/Shorts cover PNG |
| `qa_audit` | Single-pass `blackdetect`, `freezedetect`, `-14 LUFS` loudness check + 4x3 grid | Automated broadcast QA gate |
| `cutflow_gui_state` | Read active GUI `playhead_ms`/`in_ms`/`out_ms`/`selected_clip_id` or push `seek`, `select_range`, `toast_progress` | Real-time Human <-> Agent co-editing |
