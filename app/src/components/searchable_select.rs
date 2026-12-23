use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{DropdownField, Message};
use iced::widget::{button, column, container, row, scrollable, space, text, text_input, Stack};
use iced::{Alignment, Background, Border, Element, Length};

/// Non-typable searchable dropdown picker styled to match the Uiverse floating-label inputs.
pub struct SearchableSelect<'a> {
    pub field: DropdownField,
    pub label: &'a str,
    pub selected: &'a str,
    pub options: &'a [String],
    pub is_open: bool,
    pub search_query: &'a str,
}

impl<'a> SearchableSelect<'a> {
    pub fn view(self) -> Element<'a, Message> {
        let p = theme::palette();
        let has_value = !self.selected.is_empty();
        let floated = has_value || self.is_open;
        let t = if floated { 1.0f32 } else { 0.0f32 };

        let border_color = if self.is_open || has_value {
            p.accent
        } else {
            p.border_strong
        };

        let field = self.field;
        let display_value = if has_value { self.selected } else { "" };

        let trigger = button(
            row![
                text(display_value)
                    .font(fonts::SANS_MEDIUM)
                    .size(type_scale::BODY)
                    .color(p.text_primary)
                    .width(Length::Fill),
                text(if self.is_open { "▲" } else { "▼" })
                    .font(fonts::MONO_BOLD)
                    .size(11)
                    .color(if self.is_open {
                        p.accent
                    } else {
                        p.text_muted
                    }),
            ]
            .align_y(Alignment::Center)
            .padding([15, 16]),
        )
        .width(Length::Fill)
        .padding(0)
        .on_press(Message::DropdownToggled(field))
        .style(move |_theme, status| {
            let pp = theme::palette();
            let bc = match status {
                button::Status::Hovered => pp.accent_bright,
                _ => border_color,
            };
            button::Style {
                snap: true,
                background: Some(Background::Color(pp.bg_surface)),
                border: Border {
                    color: bc,
                    width: 1.5,
                    radius: 14.0.into(),
                },
                text_color: pp.text_primary,
                ..Default::default()
            }
        });

        let label_top = (1.0 - t) * 23.0;
        let label_size = if floated { 11 } else { 15 };
        let label_color = if floated { p.accent_bright } else { p.text_muted };

        let label_chip = container(
            text(self.label)
                .font(if floated {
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
                background: Some(Background::Color(if floated {
                    pp.bg_surface
                } else {
                    iced::Color::TRANSPARENT
                })),
                ..Default::default()
            }
        });

        let stack = Stack::new()
            .push(column![space().height(Length::Fixed(8.0)), trigger])
            .push(column![
                space().height(Length::Fixed(label_top)),
                row![space().width(Length::Fixed(13.0)), label_chip],
            ]);

        if !self.is_open {
            return container(stack).width(Length::Fill).into();
        }

        let query = self.search_query.trim().to_lowercase();
        let filtered: Vec<&String> = self
            .options
            .iter()
            .filter(|opt| query.is_empty() || opt.to_lowercase().contains(&query))
            .collect();

        let search_input = text_input("Search...", self.search_query)
            .on_input(move |q| Message::DropdownSearchChanged(field, q))
            .padding([8, 12])
            .size(type_scale::CALLOUT)
            .font(fonts::SANS)
            .style(theme::input_style);

        let mut list = column![].spacing(3);
        if filtered.is_empty() {
            list = list.push(
                container(
                    text("No matches found")
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(p.text_muted),
                )
                .padding([6, 8]),
            );
        } else {
            for option in filtered {
                let opt_val = option.clone();
                let is_selected = opt_val == self.selected;
                let item = button(
                    row![
                        text(opt_val.clone())
                            .font(if is_selected {
                                fonts::SANS_BOLD
                            } else {
                                fonts::SANS
                            })
                            .size(type_scale::CALLOUT)
                            .color(if is_selected {
                                p.accent_bright
                            } else {
                                p.text_primary
                            })
                            .width(Length::Fill),
                        if is_selected {
                            text("✓")
                                .font(fonts::MONO_BOLD)
                                .size(11)
                                .color(p.accent)
                        } else {
                            text("").size(11)
                        },
                    ]
                    .align_y(Alignment::Center)
                    .padding([7, 10]),
                )
                .width(Length::Fill)
                .padding(0)
                .on_press(Message::DropdownSelected(field, opt_val))
                .style(move |_theme, status| {
                    let pp = theme::palette();
                    let bg = match status {
                        button::Status::Hovered => pp.bg_hover,
                        button::Status::Pressed => pp.bg_elevated,
                        _ if is_selected => theme::with_alpha(pp.accent, 0.14),
                        _ => pp.bg_surface,
                    };
                    button::Style {
                        snap: true,
                        background: Some(Background::Color(bg)),
                        border: Border {
                            color: if is_selected {
                                pp.accent
                            } else {
                                pp.border_subtle
                            },
                            width: 1.0,
                            radius: radius::SM.into(),
                        },
                        text_color: pp.text_primary,
                        ..Default::default()
                    }
                });
                list = list.push(item);
            }
        }

        let dropdown_panel = container(
            column![
                search_input,
                scrollable(list).height(Length::Fixed(160.0)),
            ]
            .spacing(spacing::SM)
            .padding(spacing::SM),
        )
        .width(Length::Fill)
        .style(|_| {
            let pp = theme::palette();
            container::Style {
                background: Some(Background::Color(pp.bg_elevated)),
                border: Border {
                    color: pp.accent,
                    width: 1.5,
                    radius: 12.0.into(),
                },
                ..Default::default()
            }
        });

        column![stack, dropdown_panel]
            .spacing(4)
            .width(Length::Fill)
            .into()
    }
}
