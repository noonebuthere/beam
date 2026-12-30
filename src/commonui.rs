use macroquad::color::Color;
use macroquad::prelude::TextDimensions;
use macroquad::text::{draw_text, get_text_center};

pub fn draw_text_centered(text: impl AsRef<str>, x: f32, y: f32, font_size: f32, color: Color) -> TextDimensions {
    let v = get_text_center(&text, None, font_size as u16, 1.0, 0.0);
    draw_text(text, x - v.x, y - v.y, font_size, color)
}
