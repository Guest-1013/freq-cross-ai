use std::sync::Arc;

use nice_plug_iced::NiceGuiContext;
use nice_plug_iced::iced::{
    self,
    widget::{column, container, text},
    Background, Length, Task,
};

use crate::messages::Message;
use crate::curve::{freq_to_norm_bipolar, freq_to_norm_unipolar};
use crate::sliders::{section_title, param_slider, freq_slider_bipolar, freq_slider_unipolar};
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
    GUI_FONT_TITLE, GUI_FONT_SUBTITLE, GUI_WARNING_FONT,
    GUI_TITLE_COLOR, GUI_SUBTITLE_COLOR, GUI_WARNING_COLOR,
    GUI_SPACING_SM, GUI_SPACING_MD, GUI_SPACING_LG, GUI_PADDING,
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
// GUI
// ---------------------------------------------------------------------------

pub(crate) struct FreqCrossGui {
    params: Arc<FreqCrossParams>,
    nice_ctx: NiceGuiContext,
    param_values: ParamValues,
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
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Poll => {
                const SYNC_EPSILON: f32 = 0.0005;
                let p = &self.params;

                let v = freq_to_norm_bipolar(p.main_freq.value(), MAIN_FREQ_MAX);
                if (v - self.param_values.main_freq).abs() > SYNC_EPSILON { self.param_values.main_freq = v; }
                let v = freq_to_norm_bipolar(p.offset_freq.value(), OFFSET_FREQ_MAX);
                if (v - self.param_values.offset_freq).abs() > SYNC_EPSILON { self.param_values.offset_freq = v; }
                let v = p.feedback.value();
                if (v - self.param_values.feedback).abs() > SYNC_EPSILON { self.param_values.feedback = v; }
                let v = p.feedback_delay.value();
                if (v - self.param_values.feedback_delay).abs() > SYNC_EPSILON { self.param_values.feedback_delay = v; }
                let v = p.wet.value();
                if (v - self.param_values.wet).abs() > SYNC_EPSILON { self.param_values.wet = v; }
                let v = p.crossover.value();
                if (v - self.param_values.crossover).abs() > SYNC_EPSILON { self.param_values.crossover = v; }
                let v = freq_to_norm_unipolar(p.bp_freq.value(), BPF_FREQ_MIN, BPF_FREQ_MAX);
                if (v - self.param_values.bp_freq).abs() > SYNC_EPSILON { self.param_values.bp_freq = v; }
                let v = p.bp_q.value();
                if (v - self.param_values.bp_q).abs() > SYNC_EPSILON { self.param_values.bp_q = v; }
                let v = p.bp_wet.value();
                if (v - self.param_values.bp_wet).abs() > SYNC_EPSILON { self.param_values.bp_wet = v; }

                Task::none()
            }
            Message::SetMainFreq(v) => {
                self.param_values.main_freq = freq_to_norm_bipolar(v, MAIN_FREQ_MAX);
                self.set_param_value(&self.params.main_freq, v);
                Task::none()
            }
            Message::SetOffsetFreq(v) => {
                self.param_values.offset_freq = freq_to_norm_bipolar(v, OFFSET_FREQ_MAX);
                self.set_param_value(&self.params.offset_freq, v);
                Task::none()
            }
            Message::SetFeedback(v) => {
                self.param_values.feedback = v;
                self.set_param_value(&self.params.feedback, v);
                Task::none()
            }
            Message::SetFeedbackDelay(v) => {
                self.param_values.feedback_delay = v;
                self.set_param_value(&self.params.feedback_delay, v);
                Task::none()
            }
            Message::SetWet(v) => {
                self.param_values.wet = v;
                self.set_param_value(&self.params.wet, v);
                Task::none()
            }
            Message::SetCrossover(v) => {
                self.param_values.crossover = v;
                self.set_param_value(&self.params.crossover, v);
                Task::none()
            }
            Message::SetBpFreq(v) => {
                self.param_values.bp_freq = freq_to_norm_unipolar(v, BPF_FREQ_MIN, BPF_FREQ_MAX);
                self.set_param_value(&self.params.bp_freq, v);
                Task::none()
            }
            Message::SetBpQ(v) => {
                self.param_values.bp_q = v;
                self.set_param_value(&self.params.bp_q, v);
                Task::none()
            }
            Message::SetBpWet(v) => {
                self.param_values.bp_wet = v;
                self.set_param_value(&self.params.bp_wet, v);
                Task::none()
            }
        }
    }

    fn set_param_value(&self, param: &nice_plug::prelude::FloatParam, value: f32) {
        let setter = self.nice_ctx.param_setter();
        setter.begin_set_parameter(param);
        setter.set_parameter(param, value);
        setter.end_set_parameter(param);
    }

    pub(crate) fn view(&self) -> iced::Element<'_, Message> {
        let pv = &self.param_values;

        let title = text("freq cross")
            .size(GUI_FONT_TITLE)
            .color(GUI_TITLE_COLOR);

        let subtitle = text("Dual frequency shifter with crossover feedback & BPF")
            .size(GUI_FONT_SUBTITLE)
            .color(GUI_SUBTITLE_COLOR);

        let header = column![title].spacing(GUI_SPACING_SM);

        // ── Group: Frequency Shift ──
        let group_freq = column![
            section_title("frequency shift"),
            freq_slider_bipolar("main freq", pv.main_freq, MAIN_FREQ_MAX, "Hz", Message::SetMainFreq, Message::SetMainFreq(MAIN_FREQ_DEFAULT)),
            freq_slider_bipolar("offset freq", pv.offset_freq, OFFSET_FREQ_MAX, "Hz", Message::SetOffsetFreq, Message::SetOffsetFreq(OFFSET_FREQ_DEFAULT)),
        ]
        .spacing(GUI_SPACING_MD);

        // ── Group: Feedback ──
        let group_fb = column![
            section_title("feedback"),
            param_slider("feedback", pv.feedback, FEEDBACK_MIN, FEEDBACK_MAX, "", Message::SetFeedback, Message::SetFeedback(FEEDBACK_DEFAULT)),
            param_slider("FB delay", pv.feedback_delay, FEEDBACK_DELAY_MIN, FEEDBACK_DELAY_MAX, "ms", Message::SetFeedbackDelay, Message::SetFeedbackDelay(FEEDBACK_DELAY_DEFAULT)),
            param_slider("crossover", pv.crossover, CROSSOVER_MIN, CROSSOVER_MAX, "", Message::SetCrossover, Message::SetCrossover(CROSSOVER_DEFAULT)),
        ]
        .spacing(GUI_SPACING_MD);

        // ── Group: BPF ──
        let group_bpf = column![
            section_title("bandpass filter"),
            freq_slider_unipolar("BPF freq", pv.bp_freq, BPF_FREQ_MIN, BPF_FREQ_MAX, "Hz", Message::SetBpFreq, Message::SetBpFreq(BPF_FREQ_DEFAULT)),
            param_slider("BPF Q", pv.bp_q, BPF_Q_MIN, BPF_Q_MAX, "", Message::SetBpQ, Message::SetBpQ(BPF_Q_DEFAULT)),
            param_slider("BPF wet", pv.bp_wet, BPF_WET_MIN, BPF_WET_MAX, "", Message::SetBpWet, Message::SetBpWet(BPF_WET_DEFAULT)),
        ]
        .spacing(GUI_SPACING_MD);

        // ── Group: Output ──
        let group_out = column![
            section_title("output"),
            param_slider("wet", pv.wet, WET_MIN, WET_MAX, "", Message::SetWet, Message::SetWet(WET_DEFAULT)),
        ]
        .spacing(GUI_SPACING_MD);

        let body = column![group_freq, group_fb, group_bpf, group_out].spacing(GUI_SPACING_LG);

        let warning = text("WARNING: ALWAYS ADD A LIMITER WHEN USING A FEEDBACK EFFECT!!!")
            .size(GUI_WARNING_FONT)
            .color(GUI_WARNING_COLOR);

        let content = column![header, body, subtitle, warning]
            .spacing(GUI_SPACING_LG)
            .width(Length::Fill);
        container(content)
            .padding(GUI_PADDING)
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
