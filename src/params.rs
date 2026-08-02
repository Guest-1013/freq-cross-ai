use nice_plug::prelude::*;

use crate::consts::{
    MAIN_FREQ_MIN, MAIN_FREQ_MAX, MAIN_FREQ_DEFAULT,
    OFFSET_FREQ_MIN, OFFSET_FREQ_MAX, OFFSET_FREQ_DEFAULT,
    FEEDBACK_MIN, FEEDBACK_MAX, FEEDBACK_DEFAULT,
    FEEDBACK_DELAY_MIN, FEEDBACK_DELAY_MAX, FEEDBACK_DELAY_DEFAULT,
    CROSSOVER_MIN, CROSSOVER_MAX, CROSSOVER_DEFAULT,
    BPF_FREQ_MIN, BPF_FREQ_MAX, BPF_FREQ_DEFAULT,
    BPF_Q_MIN, BPF_Q_MAX, BPF_Q_DEFAULT,
    BPF_WET_MIN, BPF_WET_MAX, BPF_WET_DEFAULT,
    WET_MIN, WET_MAX, WET_DEFAULT,
    SMOOTHING_MS,
};

#[derive(Params)]
pub(crate) struct FreqCrossParams {
    #[id = "main_freq"]
    pub main_freq: FloatParam,

    #[id = "offset_freq"]
    pub offset_freq: FloatParam,

    #[id = "feedback"]
    pub feedback: FloatParam,

    #[id = "feedback_delay"]
    pub feedback_delay: FloatParam,

    #[id = "wet"]
    pub wet: FloatParam,

    #[id = "crossover"]
    pub crossover: FloatParam,

    #[id = "bp_freq"]
    pub bp_freq: FloatParam,

    #[id = "bp_q"]
    pub bp_q: FloatParam,

    #[id = "bp_wet"]
    pub bp_wet: FloatParam,
}

impl Default for FreqCrossParams {
    fn default() -> Self {
        Self {
            main_freq: FloatParam::new(
                "main freq",
                MAIN_FREQ_DEFAULT,
                FloatRange::Linear { min: MAIN_FREQ_MIN, max: MAIN_FREQ_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS))
            .with_unit(" Hz"),

            offset_freq: FloatParam::new(
                "offset freq",
                OFFSET_FREQ_DEFAULT,
                FloatRange::Linear { min: OFFSET_FREQ_MIN, max: OFFSET_FREQ_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS))
            .with_unit(" Hz"),

            feedback: FloatParam::new(
                "feedback",
                FEEDBACK_DEFAULT,
                FloatRange::Linear { min: FEEDBACK_MIN, max: FEEDBACK_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS)),

            feedback_delay: FloatParam::new(
                "feedback delay",
                FEEDBACK_DELAY_DEFAULT,
                FloatRange::Linear { min: FEEDBACK_DELAY_MIN, max: FEEDBACK_DELAY_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS))
            .with_unit(" ms"),

            wet: FloatParam::new(
                "wet",
                WET_DEFAULT,
                FloatRange::Linear { min: WET_MIN, max: WET_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS)),

            crossover: FloatParam::new(
                "crossover",
                CROSSOVER_DEFAULT,
                FloatRange::Linear { min: CROSSOVER_MIN, max: CROSSOVER_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS)),

            bp_freq: FloatParam::new(
                "BPF freq",
                BPF_FREQ_DEFAULT,
                FloatRange::Linear { min: BPF_FREQ_MIN, max: BPF_FREQ_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS))
            .with_unit(" Hz"),

            bp_q: FloatParam::new(
                "BPF Q",
                BPF_Q_DEFAULT,
                FloatRange::Linear { min: BPF_Q_MIN, max: BPF_Q_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS)),

            bp_wet: FloatParam::new(
                "BPF wet",
                BPF_WET_DEFAULT,
                FloatRange::Linear { min: BPF_WET_MIN, max: BPF_WET_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(SMOOTHING_MS)),
        }
    }
}
