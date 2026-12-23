use crate::theme::{self, fonts, type_scale};
use iced::widget::{column, container, row, space, text, text_input, Stack};
use iced::{Background, Border, Color, Element, Length};

/// Uiverse-style floating label input (`alexruix` pattern).
///
/// The label sits inside the rounded input when empty & unfocused, and smoothly
/// floats up to straddle the top border (with a notched surface background and
/// accent tint) when focused or filled.
pub struct GlassTextInput<'a, Message> {
    id: Option<iced::widget::Id>,
    label: &'a str,
    value: &'a str,
    float_progress: f32,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
}

impl<'a, Message> GlassTextInput<'a, Message>
where
    Message: Clone + 'a,
{
    pub fn new(label: &'a str, value: &'a str) -> Self {
        let initial_float = if value.is_empty() { 0.0 } else { 1.0 };
        Self {
            id: None,
            label,
            value,
            float_progress: initial_float,
            on_input: None,
        }
    }

    pub fn id(mut self, id: iced::widget::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// 0.0 = resting inside input, 1.0 = floated onto the top border.
    pub fn float_progress(mut self, progress: f32) -> Self {
        self.float_progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn on_input<F>(mut self, f: F) -> Self
    where
        F: Fn(String) -> Message + 'a,
    {
        self.on_input = Some(Box::new(f));
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let p = theme::palette();
        let has_value = !self.value.is_empty();
        let t = if has_value {
            self.float_progress.max(1.0)
        } else {
            self.float_progress
        };

        // Always show active accent border when valid (non-empty) or focused (t > 0.4)
        let active_border_color = if has_value || t > 0.4 {
            p.accent
        } else {
            p.border_strong
        };

        let mut input = text_input("", self.value)
            .padding([15, 16])
            .size(type_scale::BODY)
            .font(fonts::SANS)
            .style(move |_theme, status| {
                let pp = theme::palette();
                let border_color = match status {
                    text_input::Status::Focused { .. } => pp.accent,
                    text_input::Status::Hovered { .. } => {
                        if has_value {
                            pp.accent_bright
                        } else {
                            pp.text_secondary
                        }
                    }
                    _ => active_border_color,
                };
                text_input::Style {
                    background: Background::Color(pp.bg_surface),
                    border: Border {
                        color: border_color,
                        width: 1.5,
                        radius: 14.0.into(),
                    },
                    icon: pp.text_secondary,
                    placeholder: Color::TRANSPARENT,
                    value: pp.text_primary,
                    selection: theme::with_alpha(pp.accent, 0.28),
                }
            });

        if let Some(id) = self.id {
            input = input.id(id);
        }
        if let Some(on_input) = self.on_input {
            input = input.on_input(on_input);
        }

        // Floating label geometry smoothly interpolated between resting & floated states
        let label_top = (1.0 - t) * 23.0; // 23px inside input -> 0px straddling top border
        let label_size = (15.0 - t * 4.0).round() as u32; // 15px -> 11px
        let label_color = theme::mix(p.text_muted, p.accent_bright, t);
        let notch_alpha = ((t - 0.35) / 0.65).clamp(0.0, 1.0);

        let label_chip = container(
            text(self.label)
                .font(if t > 0.5 {
                    fonts::SANS_SEMIBOLD
                } else {
                    fonts::SANS
                })
                .size(label_size)
                .color(label_color),
        )
        .padding([0, 5])
        .style(move |_| {
            let pp = theme::palette();
            container::Style {
                background: Some(Background::Color(theme::with_alpha(
                    pp.bg_surface,
                    notch_alpha,
                ))),
                ..Default::default()
            }
        });

        let label_layer = column![
            space().height(Length::Fixed(label_top)),
            row![space().width(Length::Fixed(13.0)), label_chip],
        ];

        // Reserve 8px above the input so the floated label sits cleanly on the top border
        let input_layer = column![space().height(Length::Fixed(8.0)), input];

        Stack::new().push(input_layer).push(label_layer).into()
    }
}

impl<'a, Message: Clone + 'a> From<GlassTextInput<'a, Message>> for Element<'a, Message> {
    fn from(input: GlassTextInput<'a, Message>) -> Self {
        input.view()
    }
}
