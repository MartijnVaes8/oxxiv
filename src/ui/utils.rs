use iced::widget::{Text, text};
use iced::font;

pub fn bold(s: &str) -> Text<'_> {
    text(s).font(
        iced::Font {
            weight: font::Weight::Bold, 
            ..Default::default()
        })
}