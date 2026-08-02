// ---------------------------------------------------------------------------
// Message — GUI events sent to the update loop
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
