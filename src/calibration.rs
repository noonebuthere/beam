use crate::commonui::draw_text_centered;
use crate::consts::{ACTION_0_KEYBIND, HEIGHT, WIDTH};
use crate::game_state::{GameState, Screen};
use macroquad::color::{GRAY, WHITE};
use macroquad::input::{is_key_pressed, KeyCode};
use macroquad::prelude::{draw_circle, draw_rectangle_lines};
use std::f32::consts::PI;

pub fn process_calibration(game_state: &mut GameState, song_time: f32) {
    let h = draw_text_centered(
        "Please tap <SPACE> on the beat.",
        WIDTH / 2.0,
        140.0,
        36.0,
        WHITE,
    ).height;
    draw_text_centered(
        "The moving dot will align itself to the beat.",
        WIDTH / 2.0,
        140.0 + h + 10.0,
        36.0,
        WHITE,
    );
    draw_rectangle_lines(
        WIDTH / 2.0 - 25.0,
        HEIGHT / 2.0 - 25.0,
        50.0,
        50.0,
        5.0,
        GRAY,
    );
    let sin = (song_time * PI).sin();
    let x = sin.signum() * sin.abs().powf(1.15);

    if is_key_pressed(KeyCode::Escape) {
        game_state.screen = Screen::Game;
    }

    if is_key_pressed(ACTION_0_KEYBIND) {
        game_state.player_offset_time += song_time - song_time.round();
        println!("{:.3}", game_state.player_offset_time);
    }

    draw_circle(WIDTH / 2.0 + x * 175.0, HEIGHT / 2.0, 15.0, WHITE);
}
