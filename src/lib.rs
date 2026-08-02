mod consts;
mod dsp;
mod params;
mod messages;
mod curve;
mod sliders;
mod plugin;
mod gui;

use nice_plug::prelude::*;
use plugin::FreqCross;

// ---------------------------------------------------------------------------
// Export macros
// ---------------------------------------------------------------------------

impl ClapPlugin for FreqCross {
    const CLAP_ID: &'static str = "com.oh-my-pi.freq-cross";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Dual-stage stereo frequency shifter with crossover feedback and bandpass filter");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for FreqCross {
    const VST3_CLASS_ID: [u8; 16] = [
        0x46, 0x43, 0x52, 0x4F, 0x53, 0x53, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    ];
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Tools,
        Vst3SubCategory::Stereo,
    ];
}

nice_export_clap!(FreqCross);
nice_export_vst3!(FreqCross);
