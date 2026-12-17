// Reference architecture snippet from CutFlow Studio (crates/cutflow-core)
// Deterministic hash-keyed 720p Smart FX preview cache for smooth editing on lean hardware.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

#[derive(Hash)]
pub struct ColorGradeKey<'a> {
    pub media_fingerprint: &'a str,
    pub preset: &'a str,
    pub brightness_bp: i32,
    pub contrast_bp: i32,
    pub saturation_bp: i32,
    pub lut_path: &'a str,
}

pub fn compute_smart_fx_cache_path(cache_root: &Path, spec: &ColorGradeKey<'_>) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    spec.hash(&mut hasher);
    let key = hasher.finish();
    cache_root
        .join("smart_fx")
        .join(format!("fx_{}_{key:016x}.mp4", spec.media_fingerprint))
}

pub fn ffmpeg_ultrafast_720p_args<'a>(
    input: &'a str,
    filter_graph: &'a str,
    output_tmp: &'a str,
) -> Vec<&'a str> {
    vec![
        "-y", "-i", input,
        "-filter_complex", filter_graph,
        "-map", "[v_fx]",
        "-map", "0:a?",
        "-c:v", "libx264", "-preset", "ultrafast", "-crf", "24",
        "-c:a", "aac", "-b:a", "128k",
        "-pix_fmt", "yuv420p", "-movflags", "+faststart",
        output_tmp,
    ]
}
