use iced::{
    runtime::{Appearance, DefaultStyle},
    widget, Color,
};
use material_colors::{
    color::Argb,
    theme::{Theme, ThemeBuilder},
};

pub struct MaterialTheme(pub Theme);

impl Default for MaterialTheme {
    fn default() -> Self {
        Self(ThemeBuilder::with_source(Argb::new(0x62, 0x7F, 0xB2, 255)).build())
    }
}

const fn from_argb(color: Argb) -> Color {
    Color::from_rgba(
        color.red as f32 / 255.0,
        color.green as f32 / 255.0,
        color.blue as f32 / 255.0,
        color.alpha as f32 / 255.0,
    )
}

impl DefaultStyle for MaterialTheme {
    fn default_style(&self) -> iced::runtime::Appearance {
        Appearance {
            background_color: Color::TRANSPARENT,
            text_color: from_argb(self.0.schemes.dark.on_surface),
            icon_color: from_argb(self.0.schemes.dark.on_surface),
        }
    }
}

// impl widget::button::Catalog for MaterialTheme {
//     type Class<'a> = widget::button::StyleFn<'a, Self>;
//
//     fn default<'a>() -> Self::Class<'a> {
//         Box::new(|theme, status| widget::button::Style {
//             background: Some(Background::Color(match status {
//                 widget::button::Status::Active => theme.0.schemes.dark.primary,
//                 widget::button::Status::Hovered => theme.0.palettes.dark.primary,
//                 widget::button::Status::Pressed => todo!(),
//                 widget::button::Status::Disabled => theme.0.schemes.dark.on_surface,
//             })),
//             text_color: pair.text,
//             border: border::rounded(2),
//             ..Style::default()
//         })
//     }
//
//     fn style(
//         &self,
//         class: &Self::Class<'_>,
//         status: widget::button::Status,
//     ) -> widget::button::Style {
//         todo!()
//     }
// }
