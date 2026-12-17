// Reference architecture snippet from CutFlow Studio (crates/cutflow-core)
// Independent multi-track target routing and lossless segment algebra.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechSegment {
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackTarget {
    All,
    T1, // Animated Titles & Stickers
    V1, // Primary Video
    V2, // B-Roll & Picture-in-Picture
    A1, // Original Speech
    A2, // AI / Microphone Voiceover
    A3, // Background Music & Auto-Ducking
}

impl TrackTarget {
    pub fn includes_v1(self) -> bool {
        matches!(self, Self::All | Self::V1)
    }

    pub fn includes_v2(self) -> bool {
        matches!(self, Self::All | Self::V2)
    }

    pub fn includes_a2(self) -> bool {
        matches!(self, Self::All | Self::A2)
    }
}

/// Subtract an edited [cut_start, cut_end] range without modifying source media on disk.
pub fn subtract_speech_range(segments: &mut Vec<SpeechSegment>, cut_start: u64, cut_end: u64) {
    if cut_end <= cut_start {
        return;
    }
    let mut next = Vec::with_capacity(segments.len() + 1);
    for seg in segments.iter() {
        if cut_end <= seg.start_ms || cut_start >= seg.end_ms {
            next.push(*seg);
        } else {
            if cut_start > seg.start_ms {
                next.push(SpeechSegment { start_ms: seg.start_ms, end_ms: cut_start });
            }
            if cut_end < seg.end_ms {
                next.push(SpeechSegment { start_ms: cut_end, end_ms: seg.end_ms });
            }
        }
    }
    *segments = next;
}
