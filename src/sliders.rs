use crate::consts::{
    GUI_FONT_DEFAULT, GUI_LABEL_WIDTH, GUI_DISPLAY_WIDTH, GUI_BUTTON_WIDTH,
    GUI_ROW_HEIGHT, GUI_SPACING_MD, GUI_SPACING_TINY,
    GUI_SECTION_COLOR, GUI_LABEL_COLOR, GUI_DISPLAY_COLOR, GUI_RESET_COLOR,
    GUI_SLIDER_STEP_LINEAR, GUI_SLIDER_STEP_LOG,
};
use crate::curve::{norm_to_freq_bipolar, norm_to_freq_unipolar};
use crate::messages::Message;
use nice_plug_iced::iced::{
    self,
    widget::{button, column, row, slider, text},
    Length,
};

// ---------------------------------------------------------------------------
// section_title
// ---------------------------------------------------------------------------

pub(crate) fn section_title<'a>(label: &'a str) -> iced::widget::Text<'a> {
    text(label)
        .size(GUI_FONT_DEFAULT)
        .color(GUI_SECTION_COLOR)
}

// ---------------------------------------------------------------------------
// slider_row — shared Row layout (label | slider | display | reset button)
// ---------------------------------------------------------------------------

fn slider_row<'a>(
    label: &'a str,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    step: f32,
    display_text: String,
    on_change: impl Fn(f32) -> Message + 'a,
    reset_msg: Message,
) -> iced::widget::Row<'a, Message> {
    row![
        text(label)
            .size(GUI_FONT_DEFAULT)
            .color(GUI_LABEL_COLOR)
            .width(Length::Fixed(GUI_LABEL_WIDTH)),
        slider(range, value, on_change)
            .step(step)
            .width(Length::Fill),
        text(display_text)
            .size(GUI_FONT_DEFAULT)
            .color(GUI_DISPLAY_COLOR)
            .width(Length::Fixed(GUI_DISPLAY_WIDTH)),
        button(text("↺").size(GUI_FONT_DEFAULT).color(GUI_RESET_COLOR))
            .on_press(reset_msg)
            .style(button::text)
            .width(Length::Fixed(GUI_BUTTON_WIDTH)),
    ]
    .spacing(GUI_SPACING_MD)
    .align_y(iced::Alignment::Center)
    .height(Length::Fixed(GUI_ROW_HEIGHT))
    .width(Length::Fill)
}

// ---------------------------------------------------------------------------
// param_slider — linear-range slider for non-frequency parameters
// ---------------------------------------------------------------------------

pub(crate) fn param_slider<'a>(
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
        slider_row(
            label,
            min..=max,
            value,
            GUI_SLIDER_STEP_LINEAR,
            display_text,
            on_change,
            reset_msg,
        ),
    ]
    .spacing(GUI_SPACING_TINY)
}

// ---------------------------------------------------------------------------
// freq_slider_bipolar — norm [0,1] slider, bipolar square mapping to Hz
// ---------------------------------------------------------------------------

pub(crate) fn freq_slider_bipolar<'a>(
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
        slider_row(
            label,
            0.0_f32..=1.0_f32,
            norm_value,
            GUI_SLIDER_STEP_LOG,
            display_text,
            move |norm| on_change(norm_to_freq_bipolar(norm, max_hz)),
            reset_msg,
        ),
    ]
    .spacing(GUI_SPACING_TINY)
}

// ---------------------------------------------------------------------------
// freq_slider_unipolar — norm [0,1] slider, unipolar exp mapping to Hz
// ---------------------------------------------------------------------------

pub(crate) fn freq_slider_unipolar<'a>(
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
        slider_row(
            label,
            0.0_f32..=1.0_f32,
            norm_value,
            GUI_SLIDER_STEP_LOG,
            display_text,
            move |norm| on_change(norm_to_freq_unipolar(norm, min_hz, max_hz)),
            reset_msg,
        ),
    ]
    .spacing(GUI_SPACING_TINY)
}
