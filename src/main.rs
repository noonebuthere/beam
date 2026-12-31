extern crate core;

use crate::audio::AudioHandler;
use crate::calibration::process_calibration;
use crate::consts::*;
use crate::game::process_game;
use crate::game_state::{GameState, Screen, ShieldType, DEFAULT_KEYMAP};
use crate::track::{Chart, Direction, LevelData, NoteEvent, NoteMode, Track};
use macroquad::miniquad::conf::Platform;
use macroquad::prelude::*;
use std::default::Default;

mod audio;
mod calibration;
mod commonui;
mod consts;
mod game;
mod game_state;
mod keycode;
mod track;

const N: Option<String> = None;

fn window_conf() -> Conf {
    Conf {
        window_title: "Beam".to_string(),
        window_height: HEIGHT as i32,
        window_width: WIDTH as i32,
        platform: Platform {
            swap_interval: Some(VSYNC_ON),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut audio_handler = AudioHandler::new();

    // let events = vec![
    //     (1.0, NoteEvent::Up),
    //     (2.0, NoteEvent::Down),
    //     (3.0, NoteEvent::Left),
    // ];
    let mut events = Vec::with_capacity(100);
    for i in 0..100 {
        let d = match i % 8 {
            0 => Direction::Up,
            1 => Direction::NE,
            2 => Direction::Right,
            3 => Direction::SE,
            4 => Direction::Down,
            5 => Direction::SW,
            6 => Direction::Left,
            7 => Direction::NW,
            _ => unreachable!(),
        };
        events.push((
            (i + 1) as f32 / 1.5,
            NoteEvent {
                direction: d,
                mode: if i % 3 == 0 { NoteMode::Red } else { NoteMode::Normal },
            },
        ));
    }
    let chart1 = Chart::new(events);
    let level_data1 = LevelData::new(80.0, 300.0, 120.0);
    let track1 = Track::new("Intro", N, N, 0.0, 2, "intro.ogg", chart1, level_data1);

    audio_handler.play_track(&track1).unwrap();
    // audio_handler.load_song(song_path("clicktrack.ogg")).unwrap();
    audio_handler.set_volume(0.0).unwrap();
    audio_handler.set_looping(true).unwrap();

    let events = track1.get_map_events();
    let start_offset = track1.get_start_offset();
    let level_data = track1.get_level_data();

    let mut game_state = GameState {
        screen: Screen::Calibration,
        elapsed_events_count: 0,
        damage_frame_counter: 0,
        fade_out_frame_counter: 0,
        player_offset_time: 0.0,
        keymap: DEFAULT_KEYMAP,
        player_shield_counter: 0,
        player_shield_direction: Direction::Up,
        player_shield_type: ShieldType::Normal,
    };
    loop {
        clear_background(BLACK);

        let song_time = audio_handler.get_current_playback_position().unwrap_or(0.0) as f32
            - start_offset
            - game_state.player_offset_time;
        match game_state.screen {
            Screen::Game => process_game(
                &mut audio_handler,
                &level_data,
                &events,
                song_time,
                &mut game_state,
            ),
            Screen::Main => todo!(),
            Screen::Calibration => process_calibration(&mut game_state, song_time),
        }

        next_frame().await;
    }
}
