use std::num::NonZeroU32;
use std::sync::Arc;

use nice_plug::prelude::*;
use nice_plug_iced::{create_iced_editor, application};
use nice_plug_iced::iced;

use crate::params::FreqCrossParams;
use crate::dsp::{
    build_hilbert_kernel, process_two_stage, bpf_coeffs, biquad_tick,
    ChannelState,
};
use crate::consts::{MAX_FEEDBACK_DELAY_MS, MAX_SAMPLE_RATE, HILBERT_TAPS};
use crate::gui::FreqCrossGui;

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

pub(crate) struct FreqCross {
    params: Arc<FreqCrossParams>,
    kernel: Vec<f32>,
    channel_states: Vec<ChannelState>,
    sample_rate: f32,
    max_delay_samples: usize,
    notifier: iced::PollSubNotifier,
}

impl Default for FreqCross {
    fn default() -> Self {
        let max_delay_samples =
            (MAX_FEEDBACK_DELAY_MS / 1000.0 * MAX_SAMPLE_RATE).ceil() as usize + HILBERT_TAPS;

        Self {
            params: Arc::new(FreqCrossParams::default()),
            kernel: build_hilbert_kernel(),
            channel_states: Vec::new(),
            sample_rate: 44100.0,
            max_delay_samples,
            notifier: Default::default(),
        }
    }
}

impl Plugin for FreqCross {
    const NAME: &'static str = "freq cross";
    const VENDOR: &'static str = "Guest_1013 with Oh My Pi & deepseek-v4-pro";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;
    const HARD_REALTIME_ONLY: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate;

        // Recompute max delay for actual sample rate
        let needed = (MAX_FEEDBACK_DELAY_MS / 1000.0 * self.sample_rate).ceil() as usize + HILBERT_TAPS;
        if needed > self.max_delay_samples {
            self.max_delay_samples = needed;
        }

        let num_channels = audio_io_layout
            .main_output_channels
            .map(|n| n.get() as usize)
            .unwrap_or(2);

        // Initialize per-channel states
        self.channel_states.clear();
        for _ in 0..num_channels {
            self.channel_states.push(ChannelState::new(self.max_delay_samples));
        }

        true
    }

    fn reset(&mut self) {
        for state in &mut self.channel_states {
            for v in &mut state.hilbert_buf1 { *v = 0.0; }
            for v in &mut state.hilbert_buf2 { *v = 0.0; }
            for v in &mut state.feedback_delay_buf { *v = 0.0; }
            state.hilbert_pos1 = 0;
            state.hilbert_pos2 = 0;
            state.feedback_delay_pos = 0;
            state.phase_stage1 = 0.0;
            state.phase_stage2 = 0.0;
            state.bpf_z1 = 0.0;
            state.bpf_z2 = 0.0;
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let num_channels = buffer.channels();
        if num_channels == 0 || self.channel_states.is_empty() {
            return ProcessStatus::Normal;
        }

        // Ensure channel states match (resilient to runtime changes)
        while self.channel_states.len() < num_channels {
            self.channel_states.push(ChannelState::new(self.max_delay_samples));
        }


        let kernel = &self.kernel;
        let sr = self.sample_rate;

        // Mono fallback: duplicate left to right
        let is_mono = num_channels == 1;

        let slices = buffer.as_slice();
        let ch0_ptr = slices[0].as_mut_ptr();
        let ch1_ptr = if !is_mono {
            slices[1].as_mut_ptr()
        } else {
            ch0_ptr
        };

        for sample_idx in 0..buffer.samples() {

            // Read smoothed parameters (per-sample for instant response)
            let main_freq = self.params.main_freq.smoothed.next();
            let offset_freq = self.params.offset_freq.smoothed.next();
            let feedback = self.params.feedback.smoothed.next();
            let feedback_delay = self.params.feedback_delay.smoothed.next();
            let wet = self.params.wet.smoothed.next();
            let crossover = self.params.crossover.smoothed.next();
            let bp_freq = self.params.bp_freq.smoothed.next();
            let bp_q = self.params.bp_q.smoothed.next();
            let bp_wet = self.params.bp_wet.smoothed.next();
            let delay_samples = (feedback_delay * self.sample_rate / 1000.0).round() as usize;
            let delay_samples = delay_samples.min(self.max_delay_samples.saturating_sub(1));
            let bpf_coeffs = bpf_coeffs(bp_freq, bp_q, self.sample_rate);
            // --- Gather state upfront ---
            let delay_len = self.max_delay_samples;
            let state0_delay_pos = self.channel_states[0].feedback_delay_pos;
            let state1_delay_pos = if !is_mono {
                self.channel_states[1].feedback_delay_pos
            } else {
                state0_delay_pos
            };
            let delay_buf0 = self.channel_states[0].feedback_delay_buf.as_mut_ptr();
            let delay_buf1 = if !is_mono {
                self.channel_states[1].feedback_delay_buf.as_mut_ptr()
            } else {
                delay_buf0
            };
            // Raw pointers to biquad states (avoid field-level borrow conflicts)
            let bpf_z1_ptr0: *mut f32 = &mut self.channel_states[0].bpf_z1;
            let bpf_z2_ptr0: *mut f32 = &mut self.channel_states[0].bpf_z2;
            let (bpf_z1_ptr1, bpf_z2_ptr1) = if !is_mono {
                (
                    &mut self.channel_states[1].bpf_z1 as *mut f32,
                    &mut self.channel_states[1].bpf_z2 as *mut f32,
                )
            } else {
                (bpf_z1_ptr0, bpf_z2_ptr0)
            };

            // Read ADC
            let adc_l = unsafe { *ch0_ptr.add(sample_idx) };
            let adc_r = if is_mono { adc_l } else { unsafe { *ch1_ptr.add(sample_idx) } };

            // Read feedback from delay line
            let fb_l = unsafe {
                *delay_buf0.add((state0_delay_pos + delay_len - delay_samples) % delay_len)
            };
            let fb_r = unsafe {
                *delay_buf1.add((state1_delay_pos + delay_len - delay_samples) % delay_len)
            };

            // Mix ADC + feedback
            let input_l = adc_l + fb_l;
            let input_r = adc_r + fb_r;

            // Two-stage frequency shift (per channel)
            let s2_l = process_two_stage(&mut self.channel_states[0], kernel, input_l, main_freq, offset_freq, sr);
            let s2_r = if is_mono {
                s2_l
            } else {
                process_two_stage(&mut self.channel_states[1], kernel, input_r, main_freq, offset_freq, sr)
            };

            // Crossover mix
            let fb_src_l = s2_l * (1.0 - crossover) + s2_r * crossover;
            let fb_src_r = s2_r * (1.0 - crossover) + s2_l * crossover;

            // Feedback multiply + BPF (with wet/dry mix)
            let fb_l_raw = fb_src_l * feedback;
            let fb_r_raw = fb_src_r * feedback;

            let fb_l_filt = unsafe {
                biquad_tick(fb_l_raw, &bpf_coeffs, &mut *bpf_z1_ptr0, &mut *bpf_z2_ptr0)
            };
            let fb_l_final = fb_l_raw * (1.0 - bp_wet) + fb_l_filt * bp_wet;

            let fb_r_final = if is_mono {
                fb_l_final
            } else {
                let fb_r_filt = unsafe {
                    biquad_tick(fb_r_raw, &bpf_coeffs, &mut *bpf_z1_ptr1, &mut *bpf_z2_ptr1)
                };
                fb_r_raw * (1.0 - bp_wet) + fb_r_filt * bp_wet
            };

            // Write to feedback delay line
            let next_delay_pos0 = (state0_delay_pos + 1) % delay_len;
            unsafe { *delay_buf0.add(state0_delay_pos) = fb_l_final; }
            self.channel_states[0].feedback_delay_pos = next_delay_pos0;

            if !is_mono {
                let next_delay_pos1 = (state1_delay_pos + 1) % delay_len;
                unsafe { *delay_buf1.add(state1_delay_pos) = fb_r_final; }
                self.channel_states[1].feedback_delay_pos = next_delay_pos1;
            }

            // Wet/dry mix
            let out_l = adc_l * (1.0 - wet) + s2_l * wet;
            let out_r = adc_r * (1.0 - wet) + s2_r * wet;

            unsafe { *ch0_ptr.add(sample_idx) = out_l; }
            if !is_mono {
                unsafe { *ch1_ptr.add(sample_idx) = out_r; }
            }
        }

        self.notifier.notify();

        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let notifier = self.notifier.clone();

        struct GuiSharedState;

        let editor_state = GuiSharedState;
        let editor = create_iced_editor(
            nice_plug_iced::WindowState::from_size(
                nice_plug::editor::dpi::LogicalSize::new(
                    crate::consts::WINDOW_WIDTH,
                    crate::consts::WINDOW_HEIGHT,
                ),
            ),
            editor_state,
            notifier,
            nice_plug_iced::EditorSettings::default(),
            move |_editor_state, nice_ctx| {
                let params = params.clone();
                application(
                    _editor_state,
                    nice_ctx,
                    move |_es, nice_ctx| FreqCrossGui::new(params.clone(), nice_ctx),
                    FreqCrossGui::update,
                    FreqCrossGui::view,
                )
                .title("freq cross")
                .subscription(|_state| {
                    iced::poll_events().map(|_| crate::messages::Message::Poll)
                })
                .run()
            },
        );

        if let Some(editor) = &editor {
            editor.set_scale_factor(1.0);
        }

        editor
    }
}
