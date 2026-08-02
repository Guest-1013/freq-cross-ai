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
    GUI_FONT_TITLE, GUI_FONT_SUBTITLE,
    GUI_TITLE_COLOR, GUI_SUBTITLE_COLOR,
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

        let content = column![header, body, subtitle]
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
