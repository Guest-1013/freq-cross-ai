// ── 频率偏移 ──
pub(crate) const MAIN_FREQ_MIN: f32 = -5000.0;
pub(crate) const MAIN_FREQ_MAX: f32 = 5000.0;
pub(crate) const MAIN_FREQ_DEFAULT: f32 = 0.0;
pub(crate) const OFFSET_FREQ_MIN: f32 = -1000.0;
pub(crate) const OFFSET_FREQ_MAX: f32 = 1000.0;
pub(crate) const OFFSET_FREQ_DEFAULT: f32 = 0.0;

// ── 反馈 ──
pub(crate) const FEEDBACK_MIN: f32 = 0.0;
pub(crate) const FEEDBACK_MAX: f32 = 1.0;
pub(crate) const FEEDBACK_DEFAULT: f32 = 0.0;
pub(crate) const FEEDBACK_DELAY_MIN: f32 = 0.01;
pub(crate) const FEEDBACK_DELAY_MAX: f32 = 1000.0;
pub(crate) const FEEDBACK_DELAY_DEFAULT: f32 = 10.0;
pub(crate) const CROSSOVER_MIN: f32 = 0.0;
pub(crate) const CROSSOVER_MAX: f32 = 1.0;
pub(crate) const CROSSOVER_DEFAULT: f32 = 0.5;

// ── BPF ──
pub(crate) const BPF_FREQ_MIN: f32 = 20.0;
pub(crate) const BPF_FREQ_MAX: f32 = 20000.0;
pub(crate) const BPF_FREQ_DEFAULT: f32 = 1000.0;
pub(crate) const BPF_Q_MIN: f32 = 0.1;
pub(crate) const BPF_Q_MAX: f32 = 10.0;
pub(crate) const BPF_Q_DEFAULT: f32 = 2.0;
pub(crate) const BPF_WET_MIN: f32 = 0.0;
pub(crate) const BPF_WET_MAX: f32 = 1.0;
pub(crate) const BPF_WET_DEFAULT: f32 = 0.0;

// ── 输出 ──
pub(crate) const WET_MIN: f32 = 0.0;
pub(crate) const WET_MAX: f32 = 1.0;
pub(crate) const WET_DEFAULT: f32 = 1.0;

// ── DSP ──
pub(crate) const HILBERT_TAPS: usize = 128;
pub(crate) const MAX_FEEDBACK_DELAY_MS: f32 = 1000.0;
pub(crate) const MAX_SAMPLE_RATE: f32 = 192000.0;

// ── GUI ──
pub(crate) const WINDOW_WIDTH: f32 = 700.0;
pub(crate) const WINDOW_HEIGHT: f32 = 800.0;

use nice_plug_iced::iced::Color;
pub(crate) const GUI_BG: Color = Color { r: 0.22, g: 0.22, b: 0.24, a: 1.0 };