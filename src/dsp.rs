use std::f32::consts::PI;

use crate::consts::HILBERT_TAPS;

// ---------------------------------------------------------------------------
// Hilbert FIR filter design
// ---------------------------------------------------------------------------

/// Build a Type-IV Hilbert FIR kernel (even length, anti-symmetric) using
/// Blackman window. Returns coefficients of length `HILBERT_TAPS`.
pub(crate) fn build_hilbert_kernel() -> Vec<f32> {
    let n = HILBERT_TAPS as f32;
    let center = (n - 1.0) / 2.0;
    let mut kernel = Vec::with_capacity(HILBERT_TAPS);

    for i in 0..HILBERT_TAPS {
        let k = i as f32 - center;
        // ideal impulse response: 2/(π·k) for odd k, 0 for even k
        let ideal = if (i % 2) == (HILBERT_TAPS % 2) {
            // For Type-IV, zero-valued taps occur at even indices relative to center.
            // In practice: the non-zero taps are those where (i - center) is odd-indexed.
            // Simpler: compute 2/(π·k) for all, then zero where k is near-integer even.
            0.0
        } else {
            2.0 / (PI * k)
        };

        // Blackman window: w[i] = 0.42 - 0.5*cos(2π·i/(N-1)) + 0.08*cos(4π·i/(N-1))
        let w = 0.42 - 0.5 * (2.0 * PI * i as f32 / (n - 1.0)).cos()
            + 0.08 * (4.0 * PI * i as f32 / (n - 1.0)).cos();

        kernel.push(ideal * w);
    }

    kernel
}

// ---------------------------------------------------------------------------
// Hilbert transform tick (per-sample)
// ---------------------------------------------------------------------------

/// Push `input` into the ring buffer, return the Hilbert-transformed output
/// (the FIR convolution result at the current position).
///
/// `buf` has length `HILBERT_TAPS`, `pos` is the write position (updated in-place),
/// `kernel` is the pre-computed Hilbert kernel.
pub(crate) fn hilbert_tick(buf: &mut [f32], pos: &mut usize, input: f32, kernel: &[f32]) -> f32 {
    buf[*pos] = input;
    *pos = (*pos + 1) % HILBERT_TAPS;

    // Convolve: kernel[0] aligns with oldest sample.
    // Writing position just advanced; oldest sample is at `*pos`.
    let mut acc = 0.0;
    for i in 0..HILBERT_TAPS {
        let idx = (*pos + i) % HILBERT_TAPS;
        acc += buf[idx] * kernel[i];
    }
    acc
}

/// Return the delayed input (group-delay compensated dry signal).
/// For a Type-IV FIR of length N, group delay = N/2 - 0.5.
/// We use integer delay = N/2 samples.
pub(crate) fn hilbert_delay_tick(buf: &[f32], pos: usize) -> f32 {
    let delay = HILBERT_TAPS / 2;
    let idx = (pos + delay) % HILBERT_TAPS;
    buf[idx]
}

// ---------------------------------------------------------------------------
// Frequency shift
// ---------------------------------------------------------------------------

/// Single-sample SSB frequency shift.
/// `phase_acc`: quadrature oscillator phase (updated in-place).
/// `shift_hz`: frequency offset in Hz.
/// `sample_rate`: current sample rate.
/// `input`: dry sample.
/// `hilbert`: Hilbert-transformed sample (90° shifted).
/// Returns the frequency-shifted sample.
pub(crate) fn freq_shift_sample(
    phase_acc: &mut f32,
    shift_hz: f32,
    sample_rate: f32,
    input: f32,
    hilbert: f32,
) -> f32 {
    let delta = 2.0 * PI * shift_hz / sample_rate;
    let cos_val = phase_acc.cos();
    let sin_val = phase_acc.sin();
    *phase_acc += delta;
    if *phase_acc > 2.0 * PI {
        *phase_acc -= 2.0 * PI;
    } else if *phase_acc < -2.0 * PI {
        *phase_acc += 2.0 * PI;
    }
    // SSB upper sideband: input * cos - hilbert * sin
    input * cos_val - hilbert * sin_val
}

// ---------------------------------------------------------------------------
// Two-stage frequency shift (per-sample, per-channel)
// ---------------------------------------------------------------------------

/// Process one sample through both frequency-shift stages.
///
/// Stage 1: shift by `+main_freq`
/// Stage 2: shift by `-main_freq + offset_freq`
///
/// Returns the stage-2 output.
pub(crate) fn process_two_stage(
    state: &mut ChannelState,
    kernel: &[f32],
    input: f32,
    main_freq: f32,
    offset_freq: f32,
    sample_rate: f32,
) -> f32 {
    // Stage 1: Hilbert transform + frequency shift
    let hilb1 = hilbert_tick(&mut state.hilbert_buf1, &mut state.hilbert_pos1, input, kernel);
    let dry1 = hilbert_delay_tick(&state.hilbert_buf1, state.hilbert_pos1);
    let s1 = freq_shift_sample(&mut state.phase_stage1, main_freq, sample_rate, dry1, hilb1);

    // Stage 2: Hilbert transform of s1 + frequency shift
    let hilb2 = hilbert_tick(&mut state.hilbert_buf2, &mut state.hilbert_pos2, s1, kernel);
    let dry2 = hilbert_delay_tick(&state.hilbert_buf2, state.hilbert_pos2);
    let shift2 = -main_freq + offset_freq;
    freq_shift_sample(&mut state.phase_stage2, shift2, sample_rate, dry2, hilb2)
}

// ---------------------------------------------------------------------------
// Channel state
// ---------------------------------------------------------------------------

pub(crate) struct ChannelState {
    // Stage 1 Hilbert
    pub hilbert_buf1: Vec<f32>,
    pub hilbert_pos1: usize,
    pub phase_stage1: f32,

    // Stage 2 Hilbert
    pub hilbert_buf2: Vec<f32>,
    pub hilbert_pos2: usize,
    pub phase_stage2: f32,

    // Feedback delay line (ring buffer)
    pub feedback_delay_buf: Vec<f32>,
    pub feedback_delay_pos: usize,

    // Biquad BPF state
    pub bpf_z1: f32,
    pub bpf_z2: f32,
}

impl ChannelState {
    pub fn new(max_delay_samples: usize) -> Self {
        Self {
            hilbert_buf1: vec![0.0; HILBERT_TAPS],
            hilbert_pos1: 0,
            phase_stage1: 0.0,
            hilbert_buf2: vec![0.0; HILBERT_TAPS],
            hilbert_pos2: 0,
            phase_stage2: 0.0,
            feedback_delay_buf: vec![0.0; max_delay_samples],
            feedback_delay_pos: 0,
            bpf_z1: 0.0,
            bpf_z2: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Biquad bandpass filter (RBJ Audio EQ Cookbook, constant skirt gain)
// ---------------------------------------------------------------------------

pub(crate) struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

/// Compute constant skirt gain bandpass coefficients.
/// peak gain = Q.  References: RBJ Audio EQ Cookbook.
pub(crate) fn bpf_coeffs(freq: f32, q: f32, sample_rate: f32) -> BiquadCoeffs {
    let w0 = 2.0 * PI * freq / sample_rate;
    let sin_w0 = w0.sin();
    let cos_w0 = w0.cos();
    let alpha = sin_w0 / (2.0 * q);

    let b0 = q * alpha;           // = sin_w0 / 2
    let b1 = 0.0;
    let b2 = -q * alpha;
    let a0 = 1.0 + alpha;
    let a1 = -2.0 * cos_w0;
    let a2 = 1.0 - alpha;

    BiquadCoeffs {
        b0: b0 / a0,
        b1: b1 / a0,
        b2: b2 / a0,
        a1: a1 / a0,
        a2: a2 / a0,
    }
}

/// Per-sample biquad tick. `z1`/`z2` updated in-place.
pub(crate) fn biquad_tick(input: f32, coeffs: &BiquadCoeffs, z1: &mut f32, z2: &mut f32) -> f32 {
    let out = coeffs.b0 * input + *z1;
    *z1 = coeffs.b1 * input - coeffs.a1 * out + *z2;
    *z2 = coeffs.b2 * input - coeffs.a2 * out;
    out
}
