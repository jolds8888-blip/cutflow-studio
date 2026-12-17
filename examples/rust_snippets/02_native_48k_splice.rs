// Reference architecture snippet from CutFlow Studio (crates/cutflow-core)
// Native 48kHz f32le stereo audio splicing in Rust with symmetric crossfades & J/L-cut timing.

use serde::{Deserialize, Serialize};

pub const NATIVE_SAMPLE_RATE: usize = 48_000;
pub const NATIVE_CHANNELS: usize = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPolishConfig {
    pub crossfade_ms: u64,
    pub j_cut_ms: u64,
    pub l_cut_ms: u64,
    pub room_tone_fill: bool,
    pub essential_sound: bool,
}

impl Default for AudioPolishConfig {
    fn default() -> Self {
        Self {
            crossfade_ms: 20,
            j_cut_ms: 0,
            l_cut_ms: 0,
            room_tone_fill: false,
            essential_sound: false,
        }
    }
}

#[inline]
pub fn ms_to_frames(ms: u64) -> usize {
    ((ms as f64 / 1000.0) * NATIVE_SAMPLE_RATE as f64).round() as usize
}

/// Apply symmetric raised-cosine / linear crossfade across seam boundaries in raw f32 PCM.
pub fn blend_seam_crossfade(prev_tail: &mut [f32], next_head: &[f32], fade_frames: usize) {
    let frames = fade_frames
        .min(prev_tail.len() / NATIVE_CHANNELS)
        .min(next_head.len() / NATIVE_CHANNELS);
    if frames == 0 {
        return;
    }
    let offset = prev_tail.len() - frames * NATIVE_CHANNELS;
    for f in 0..frames {
        let t = (f as f32 + 0.5) / frames as f32;
        let a_gain = (1.0 - t).sqrt();
        let b_gain = t.sqrt();
        for ch in 0..NATIVE_CHANNELS {
            let idx_a = offset + f * NATIVE_CHANNELS + ch;
            let idx_b = f * NATIVE_CHANNELS + ch;
            prev_tail[idx_a] = prev_tail[idx_a] * a_gain + next_head[idx_b] * b_gain;
        }
    }
}
