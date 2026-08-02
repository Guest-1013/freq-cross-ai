use std::sync::Arc;

use nice_plug_iced::NiceGuiContext;
use nice_plug_iced::iced::{
    self,
    widget::{button, column, container, row, slider, text},
    Background, Color, Length, Task,
};

use crate::params::FreqCrossParams;
use crate::consts::{
    MAIN_FREQ_DEFAULT, MAIN_FREQ_MAX,
    OFFSET_FREQ_DEFAULT, OFFSET_FREQ_MAX,
    FEEDBACK_DEFAULT, FEEDBACK_MIN, FEEDBACK_MAX,
    FEEDBACK_DELAY_DEFAULT, FEEDBACK_DELAY_MIN, FEEDBACK_DELAY_MAX,
    CROSSOVER_DEFAULT, CROSSOVER_MIN, CROSSOVER_MAX,
    BPF_FREQ_DEFAULT, BPF_FREQ_MIN, BPF_FREQ_MAX,
    BPF_Q_DEFAULT, BPF_Q_MIN, BPF_Q_MAX,
    BPF_WET_DEFAULT, BPF_WET_MIN, BPF_WET_MAX,
    WET_DEFAULT, WET_MIN, WET_MAX,
    GUI_BG,
};

// ---------------------------------------------------------------------------
// ParamValues
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct ParamValues {
    main_freq: f32,
    offset_freq: f32,
    feedback: f32,
    feedback_delay: f32,
    wet: f32,
    crossover: f32,
    bp_freq: f32,
    bp_q: f32,
    bp_wet: f32,
}

// ---------------------------------------------------------------------------
// Message
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Poll,
    SetMainFreq(f32),
    SetOffsetFreq(f32),
    SetFeedback(f32),
    SetFeedbackDelay(f32),
    SetWet(f32),
    SetCrossover(f32),
    SetBpFreq(f32),
    SetBpQ(f32),
    SetBpWet(f32),
}

// ---------------------------------------------------------------------------
// GUI
// ---------------------------------------------------------------------------

pub(crate) struct FreqCrossGui {
    params: Arc<FreqCrossParams>,
    nice_ctx: NiceGuiContext,
    param_values: ParamValues,
    polled_once: bool,
}

impl FreqCrossGui {
    pub(crate) fn new(params: Arc<FreqCrossParams>, nice_ctx: NiceGuiContext) -> Self {
        Self {
            param_values: ParamValues {
                main_freq: 0.5,
                offset_freq: 0.5,
                feedback: 0.0,
                feedback_delay: 0.0,
                wet: 1.0,
                crossover: 0.5,
                bp_freq: 0.5,
                bp_q: 2.0,
                bp_wet: 0.0,
            },
            params,
            nice_ctx,
            polled_once: false,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Poll => {
                if !self.polled_once {
                    self.polled_once = true;
                    let p = &self.params;
                    self.param_values = ParamValues {
                        main_freq:   freq_to_norm_bipolar(p.main_freq.value(), MAIN_FREQ_MAX),
                        offset_freq: freq_to_norm_bipolar(p.offset_freq.value(), OFFSET_FREQ_MAX),
                        feedback:    p.feedback.value(),
                        feedback_delay: p.feedback_delay.value(),
                        wet:         p.wet.value(),
                        crossover:   p.crossover.value(),
                        bp_freq:     freq_to_norm_unipolar(p.bp_freq.value(), BPF_FREQ_MIN, BPF_FREQ_MAX),
                        bp_q:        p.bp_q.value(),
                        bp_wet:      p.bp_wet.value(),
                    };
                }
                Task::none()
            }
            Message::SetMainFreq(v) => {
                let norm = freq_to_norm_bipolar(v, MAIN_FREQ_MAX);
                self.param_values.main_freq = norm;
                self.set_float_param(&self.params.main_freq, norm);
                Task::none()
            }
            Message::SetOffsetFreq(v) => {
                let norm = freq_to_norm_bipolar(v, OFFSET_FREQ_MAX);
                self.param_values.offset_freq = norm;
                self.set_float_param(&self.params.offset_freq, norm);
                Task::none()
            }
            Message::SetFeedback(v) => {
                self.param_values.feedback = v;
                let norm = (v - FEEDBACK_MIN) / (FEEDBACK_MAX - FEEDBACK_MIN);
                self.set_float_param(&self.params.feedback, norm);
                Task::none()
            }
            Message::SetFeedbackDelay(v) => {
                self.param_values.feedback_delay = v;
                let norm = (v - FEEDBACK_DELAY_MIN) / (FEEDBACK_DELAY_MAX - FEEDBACK_DELAY_MIN);
                self.set_float_param(&self.params.feedback_delay, norm);
                Task::none()
            }
            Message::SetWet(v) => {
                self.param_values.wet = v;
                let norm = (v - WET_MIN) / (WET_MAX - WET_MIN);
                self.set_float_param(&self.params.wet, norm);
                Task::none()
            }
            Message::SetCrossover(v) => {
                self.param_values.crossover = v;
                let norm = (v - CROSSOVER_MIN) / (CROSSOVER_MAX - CROSSOVER_MIN);
                self.set_float_param(&self.params.crossover, norm);
                Task::none()
            }
            Message::SetBpFreq(v) => {
                let norm = freq_to_norm_unipolar(v, BPF_FREQ_MIN, BPF_FREQ_MAX);
                self.param_values.bp_freq = norm;
                self.set_float_param(&self.params.bp_freq, norm);
                Task::none()
            }
            Message::SetBpQ(v) => {
                self.param_values.bp_q = v;
                let norm = (v - BPF_Q_MIN) / (BPF_Q_MAX - BPF_Q_MIN);
                self.set_float_param(&self.params.bp_q, norm);
                Task::none()
            }
            Message::SetBpWet(v) => {
                self.param_values.bp_wet = v;
                let norm = (v - BPF_WET_MIN) / (BPF_WET_MAX - BPF_WET_MIN);
                self.set_float_param(&self.params.bp_wet, norm);
                Task::none()
            }
        }
    }

    fn set_float_param(&self, param: &nice_plug::prelude::FloatParam, norm: f32) {
        let setter = self.nice_ctx.param_setter();
        setter.begin_set_parameter(param);
        setter.set_parameter_normalized(param, norm.clamp(0.0, 1.0));
        setter.end_set_parameter(param);
    }

    pub(crate) fn view(&self) -> iced::Element<'_, Message> {
        let pv = &self.param_values;

        let title = text("freq cross")
.size(36)
            .color(Color::WHITE);

        let subtitle = text("Dual frequency shifter with crossover feedback & BPF")
.size(24)
            .color(Color::from_rgb(0.6, 0.6, 0.6));

        let header = column![title, subtitle].spacing(4);

        // ── Group: Frequency Shift ──
        let group_freq = column![
            section_title("Frequency Shift"),
            freq_slider_bipolar("Main Freq", pv.main_freq, MAIN_FREQ_MAX, "Hz", Message::SetMainFreq, Message::SetMainFreq(MAIN_FREQ_DEFAULT)),
            freq_slider_bipolar("Offset Freq", pv.offset_freq, OFFSET_FREQ_MAX, "Hz", Message::SetOffsetFreq, Message::SetOffsetFreq(OFFSET_FREQ_DEFAULT)),
        ]
        .spacing(8);

        // ── Group: Feedback ──
        let group_fb = column![
            section_title("Feedback"),
            param_slider("Feedback", pv.feedback, FEEDBACK_MIN, FEEDBACK_MAX, "", Message::SetFeedback, Message::SetFeedback(FEEDBACK_DEFAULT)),
            param_slider("FB Delay", pv.feedback_delay, FEEDBACK_DELAY_MIN, FEEDBACK_DELAY_MAX, "ms", Message::SetFeedbackDelay, Message::SetFeedbackDelay(FEEDBACK_DELAY_DEFAULT)),
            param_slider("Crossover", pv.crossover, CROSSOVER_MIN, CROSSOVER_MAX, "", Message::SetCrossover, Message::SetCrossover(CROSSOVER_DEFAULT)),
        ]
        .spacing(8);

        // ── Group: BPF ──
        let group_bpf = column![
            section_title("Bandpass Filter"),
            freq_slider_unipolar("BPF Freq", pv.bp_freq, BPF_FREQ_MIN, BPF_FREQ_MAX, "Hz", Message::SetBpFreq, Message::SetBpFreq(BPF_FREQ_DEFAULT)),
            param_slider("BPF Q", pv.bp_q, BPF_Q_MIN, BPF_Q_MAX, "", Message::SetBpQ, Message::SetBpQ(BPF_Q_DEFAULT)),
            param_slider("BPF Wet", pv.bp_wet, BPF_WET_MIN, BPF_WET_MAX, "", Message::SetBpWet, Message::SetBpWet(BPF_WET_DEFAULT)),
        ]
        .spacing(8);

        // ── Group: Output ──
        let group_out = column![
            section_title("Output"),
            param_slider("Wet", pv.wet, WET_MIN, WET_MAX, "", Message::SetWet, Message::SetWet(WET_DEFAULT)),
        ]
        .spacing(8);

        let body = column![group_freq, group_fb, group_bpf, group_out].spacing(16);

        let content = column![header, body]
            .spacing(16)
            .width(Length::Fill);

        container(content)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| {
                container::Style {
                    background: Some(Background::Color(GUI_BG)),
                    ..Default::default()
                }
            })
            .into()
    }
}

// ---------------------------------------------------------------------------
// Log-scale conversion helpers
// ---------------------------------------------------------------------------

/// 将 normalized [0,1] 映射到实际频率值 (bipolar, 0.5 = 0 Hz)
fn norm_to_freq_bipolar(norm: f32, max_hz: f32) -> f32 {
    if norm >= 0.5 {
        let t = (norm - 0.5) * 2.0; // 0..1
        max_hz * t * t
    } else {
        let t = (0.5 - norm) * 2.0; // 1..0
        -max_hz * t * t
    }
}

fn freq_to_norm_bipolar(freq: f32, max_hz: f32) -> f32 {
    if freq >= 0.0 {
        0.5 + (freq / max_hz).sqrt() * 0.5
    } else {
        0.5 - ((-freq) / max_hz).sqrt() * 0.5
    }
}

/// 将 normalized [0,1] 映射到实际频率值 (unipolar 指数映射)
fn norm_to_freq_unipolar(norm: f32, min_hz: f32, max_hz: f32) -> f32 {
    min_hz * (max_hz / min_hz).powf(norm)
}

fn freq_to_norm_unipolar(freq: f32, min_hz: f32, max_hz: f32) -> f32 {
    (freq / min_hz).ln() / (max_hz / min_hz).ln()
}

// ---------------------------------------------------------------------------
// Helper functions
// ---------------------------------------------------------------------------

fn section_title<'a>(label: &'a str) -> iced::widget::Text<'a> {
    text(label)
        .size(26)
        .color(Color::from_rgb(0.4, 0.7, 1.0))
}

fn param_slider<'a>(
    label: &'a str,
    value: f32,
    min: f32,
    max: f32,
    unit: &'a str,
    on_change: fn(f32) -> Message,
    reset_msg: Message,
) -> iced::widget::Column<'a, Message> {
    let display_text = if unit.is_empty() {
        format!("{:.2}", value)
    } else {
        format!("{:.2} {}", value, unit)
    };

    column![
        row![
            text(label)
                .size(26)
                .color(Color::WHITE)
                .width(Length::Fixed(180.0)),
            slider(min..=max, value, on_change)
                .step(0.01_f32)
                .width(Length::Fill),
            text(display_text)
                .size(26)
                .color(Color::from_rgb(0.7, 0.7, 0.7))
                .width(Length::Fixed(150.0)),
            button(text("↺").size(26).color(Color::from_rgb(0.5, 0.5, 0.5)))
                .on_press(reset_msg)
                .style(button::text)
                .width(Length::Fixed(36.0)),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .height(Length::Fixed(38.0))
        .width(Length::Fill),
    ]
    .spacing(2)
}

fn freq_slider_bipolar<'a>(
    label: &'a str,
    norm_value: f32,
    max_hz: f32,
    unit: &'a str,
    on_change: fn(f32) -> Message,
    reset_msg: Message,
) -> iced::widget::Column<'a, Message> {
    let actual = norm_to_freq_bipolar(norm_value, max_hz);
    let display_text = format!("{:.2} {}", actual, unit);

    column![
        row![
            text(label)
                .size(26)
                .color(Color::WHITE)
                .width(Length::Fixed(180.0)),
            slider(0.0_f32..=1.0_f32, norm_value, move |norm| {
                on_change(norm_to_freq_bipolar(norm, max_hz))
            })
            .step(0.001_f32)
            .width(Length::Fill),
            text(display_text)
                .size(26)
                .color(Color::from_rgb(0.7, 0.7, 0.7))
                .width(Length::Fixed(150.0)),
            button(text("↺").size(26).color(Color::from_rgb(0.5, 0.5, 0.5)))
                .on_press(reset_msg)
                .style(button::text)
                .width(Length::Fixed(36.0)),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .height(Length::Fixed(38.0))
        .width(Length::Fill),
    ]
    .spacing(2)
}

fn freq_slider_unipolar<'a>(
    label: &'a str,
    norm_value: f32,
    min_hz: f32,
    max_hz: f32,
    unit: &'a str,
    on_change: fn(f32) -> Message,
    reset_msg: Message,
) -> iced::widget::Column<'a, Message> {
    let actual = norm_to_freq_unipolar(norm_value, min_hz, max_hz);
    let display_text = format!("{:.2} {}", actual, unit);

    column![
        row![
            text(label)
                .size(26)
                .color(Color::WHITE)
                .width(Length::Fixed(180.0)),
            slider(0.0_f32..=1.0_f32, norm_value, move |norm| {
                on_change(norm_to_freq_unipolar(norm, min_hz, max_hz))
            })
            .step(0.001_f32)
            .width(Length::Fill),
            text(display_text)
                .size(26)
                .color(Color::from_rgb(0.7, 0.7, 0.7))
                .width(Length::Fixed(150.0)),
            button(text("↺").size(26).color(Color::from_rgb(0.5, 0.5, 0.5)))
                .on_press(reset_msg)
                .style(button::text)
                .width(Length::Fixed(36.0)),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .height(Length::Fixed(38.0))
        .width(Length::Fill),
    ]
    .spacing(2)
}
