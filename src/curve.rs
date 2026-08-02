// ---------------------------------------------------------------------------
// Log-scale conversion helpers
// ---------------------------------------------------------------------------

/// 将 normalized [0,1] 映射到实际频率值 (bipolar, 0.5 = 0 Hz)
pub(crate) fn norm_to_freq_bipolar(norm: f32, max_hz: f32) -> f32 {
    if norm >= 0.5 {
        let t = (norm - 0.5) * 2.0; // 0..1
        max_hz * t * t
    } else {
        let t = (0.5 - norm) * 2.0; // 1..0
        -max_hz * t * t
    }
}

pub(crate) fn freq_to_norm_bipolar(freq: f32, max_hz: f32) -> f32 {
    if freq >= 0.0 {
        0.5 + (freq / max_hz).sqrt() * 0.5
    } else {
        0.5 - ((-freq) / max_hz).sqrt() * 0.5
    }
}

/// 将 normalized [0,1] 映射到实际频率值 (unipolar 指数映射)
pub(crate) fn norm_to_freq_unipolar(norm: f32, min_hz: f32, max_hz: f32) -> f32 {
    min_hz * (max_hz / min_hz).powf(norm)
}

pub(crate) fn freq_to_norm_unipolar(freq: f32, min_hz: f32, max_hz: f32) -> f32 {
    (freq / min_hz).ln() / (max_hz / min_hz).ln()
}
