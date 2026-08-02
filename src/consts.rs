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
pub(crate) const BPF_Q_MAX: f32 = 2.5;
pub(crate) const BPF_Q_DEFAULT: f32 = 1.0;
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
pub(crate) const WINDOW_HEIGHT: f32 = 845.0;

use nice_plug_iced::iced::Color;
pub(crate) const GUI_BG: Color = Color { r: 0.22, g: 0.22, b: 0.24, a: 1.0 };

// ── GUI text sizes ──
pub(crate) const GUI_FONT_TITLE: f32 = 36.0;
pub(crate) const GUI_FONT_SUBTITLE: f32 = 24.0;
pub(crate) const GUI_FONT_DEFAULT: f32 = 26.0;

// ── GUI layout ──
pub(crate) const GUI_LABEL_WIDTH: f32 = 180.0;
pub(crate) const GUI_DISPLAY_WIDTH: f32 = 150.0;
pub(crate) const GUI_BUTTON_WIDTH: f32 = 36.0;
pub(crate) const GUI_ROW_HEIGHT: f32 = 38.0;

// ── GUI spacing ──
pub(crate) const GUI_SPACING_TINY: f32 = 2.0;
pub(crate) const GUI_SPACING_SM: f32 = 4.0;
pub(crate) const GUI_SPACING_MD: f32 = 8.0;
pub(crate) const GUI_SPACING_LG: f32 = 16.0;
pub(crate) const GUI_PADDING: f32 = 20.0;

// ── GUI colors ──
pub(crate) const GUI_TITLE_COLOR: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
pub(crate) const GUI_SUBTITLE_COLOR: Color = Color { r: 0.6, g: 0.6, b: 0.6, a: 1.0 };
pub(crate) const GUI_SECTION_COLOR: Color = Color { r: 0.4, g: 0.7, b: 1.0, a: 1.0 };
pub(crate) const GUI_LABEL_COLOR: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
pub(crate) const GUI_DISPLAY_COLOR: Color = Color { r: 0.7, g: 0.7, b: 0.7, a: 1.0 };
pub(crate) const GUI_RESET_COLOR: Color = Color { r: 0.5, g: 0.5, b: 0.5, a: 1.0 };
pub(crate) const GUI_WARNING_COLOR: Color = Color { r: 0.88, g: 0.04, b: 0.0, a: 1.0 };
pub(crate) const GUI_WARNING_FONT: f32 = 26.0;

// ── GUI slider step ──
pub(crate) const GUI_SLIDER_STEP_LINEAR: f32 = 0.01;
pub(crate) const GUI_SLIDER_STEP_LOG: f32 = 0.001;

// ── DSP ──
pub(crate) const SMOOTHING_MS: f32 = 2.0;