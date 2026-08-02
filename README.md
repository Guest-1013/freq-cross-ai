# freq-cross

**Dual-stage stereo frequency shifter with crossover feedback and bandpass filter.**

CLAP · VST3  
Built with [nice-plug](https://codeberg.org/RustAudio/nice-plug) v0.2

## Signal flow

```
ADC ──┬── [Stage 1: Hilbert SSB shift by +main_freq] ────── [Stage 2: Hilbert SSB shift by -main_freq + offset_freq]
      │                                                                                │
      │                                                     [crossover mix] ──> [feedback × gain] ──> [BPF wet/dry] ──> delay line ──┐
      │                                                                                                                              │
      └──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

1. **Dual-stage single-sideband frequency shifting** via 128-tap Hilbert FIR filters — each channel passes through two independent frequency shift stages.
2. **Stereo crossover feedback** — stage-2 outputs cross-fade between left and right channels before entering the feedback path.
3. **Biquad bandpass filter** (RBJ constant skirt gain) in the feedback loop with wet/dry mix control.
4. **Delay-line feedback** — adjustable delay time, written per-sample for instant response.

## Parameters

| # | ID | Label | Range | Default | Mapping |
|---|-----|-------|-------|---------|---------|
| 1 | `main_freq` | Main Freq | −5000 … +5000 Hz | 0 Hz | bipolar squared |
| 2 | `offset_freq` | Offset Freq | −1000 … +1000 Hz | 0 Hz | bipolar squared |
| 3 | `feedback` | Feedback | 0.0 … 1.0 | 0.0 | linear |
| 4 | `feedback_delay` | FB Delay | 0.01 … 1000 ms | 10 ms | linear |
| 5 | `crossover` | Crossover | 0.0 … 1.0 | 0.5 | linear |
| 6 | `bp_freq` | BPF Freq | 20 … 20000 Hz | 1000 Hz | exponential |
| 7 | `bp_q` | BPF Q | 0.1 … 5.0 | 1.0 | linear |
| 8 | `bp_wet` | BPF Wet | 0.0 … 1.0 | 0.0 | linear |
| 9 | `wet` | Wet | 0.0 … 1.0 | 1.0 | linear |

- **Bipolar squared mapping**: knob center (50%) = 0 Hz; extremes map via $f = \mathrm{sgn}(2n-1) \cdot \mathrm{max} \cdot (2n-1)^2$.
- **Exponential mapping**: $f = f_{\min} \cdot (f_{\max}/f_{\min})^n$.
- All parameters use 2 ms linear smoothing for zipper-free modulation.

## Building

**Prerequisites:** Rust 1.80+, [cargo-nice-plug](https://github.com/nicenotin/nice-plug)

```bash
git clone <repo-url>
cd freq-cross-ai
cargo build
cargo nice-plug bundle freq-cross --release
```

Outputs:
- `target/bundled/freq-cross.clap` — CLAP bundle
- `target/bundled/freq-cross.vst3` — VST3 bundle

Copy the appropriate bundle to your system's plugin directory and rescan.

## Project structure

```
src/
├── lib.rs          Module declarations + CLAP/VST3 exports
├── plugin.rs       Plugin lifecycle, per-sample process loop
├── dsp.rs          Hilbert FIR, SSB frequency shift, biquad BPF, delay buffer
├── params.rs       FloatParam definitions
├── gui.rs          iced GUI: state, update, layout
├── sliders.rs      Widget factories: slider rows, section titles
├── curve.rs        Log-scale conversion helpers (bipolar squared, exponential)
├── messages.rs     Message enum for GUI events
└── consts.rs       DSP ranges, GUI layout constants, colors, smoothing
```

## License

- [ISC](./LICENSE) for the plugin part;
- [GPL-3.0](./plugdata/LICENSE.md) for the plugdata patch.
