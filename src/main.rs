use crate::audio::AudioHandler;
use crate::game_state::{GameState, Screen, DEFAULT_KEYMAP};
use crate::track::{Chart, Direction, NoteEvent, NoteMode, Track};
use macroquad::miniquad::conf::Platform;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::default::Default;
use std::f32::consts::PI;

mod audio;
mod game_state;
mod keycode;
mod track;

const N: Option<String> = None;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 800.0;
const NOTE_RADIUS: f32 = 5.0;
const HIT_RADIUS_TOLERANCE: f32 = 0.5;
const VSYNC_ON: i32 = 1;
const ACTION_0_KEYBIND: KeyCode = KeyCode::Space;
const GRADIENT_INNER_RADIUS: f32 = 300.0;
const GRADIENT_OUTER_RADIUS: f32 = 360.0;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct LevelData {
    hit_radius: f32,
    note_speed: f32,
}

impl LevelData {
    fn new(hit_radius: f32, note_speed: f32) -> Self {
        Self {
            hit_radius,
            note_speed,
        }
    }
}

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
            (i + 1) as f32 / 2.0,
            NoteEvent {
                direction: d,
                mode: NoteMode::Regular,
            },
        ));
    }
    let chart1 = Chart::new(events);
    let level_data1 = LevelData::new(80.0, 300.0);
    let track1 = Track::new(
        "Intro",
        N,
        N,
        120.0,
        5.0,
        2,
        "intro.ogg",
        chart1,
        level_data1,
    );

    audio_handler.play_track(&track1).unwrap();
    audio_handler.set_volume(0.0).unwrap();
    let bpm = track1.get_bpm();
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
                bpm,
                &events,
                song_time,
                &mut game_state,
            ),
            Screen::Main => todo!(),
            Screen::Calibration => {
                process_calibration(&mut game_state, song_time)
            }
        }

        next_frame().await;
    }
}

fn process_calibration(
    game_state: &mut GameState,
    song_time: f32,
) {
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

fn process_game(
    audio_handler: &mut AudioHandler,
    level_data: &LevelData,
    bpm: f32,
    events: &Vec<(f32, NoteEvent)>,
    song_time: f32,
    game_state: &mut GameState,
) {
    if !audio_handler.is_playing() && game_state.fade_out_frame_counter == 0 {
        game_state.fade_out_frame_counter = 250;
    }
    
    let mut fade_out_progress = 0.0;
    if game_state.fade_out_frame_counter > 1 {
        game_state.fade_out_frame_counter -= 1;
        fade_out_progress = 1.0 - game_state.fade_out_frame_counter as f32 / 250.0;
    }
    else if game_state.fade_out_frame_counter == 1 {
        // display score, etc
        todo!()
    }
    else if song_time >= 0.0 {
        for i in game_state.elapsed_events_count..events.len() {
            let (hit_time, event) = &events[i];
            let move_dir = event.move_direction();
            let distance = level_data.hit_radius + (hit_time - song_time) * level_data.note_speed;

            if distance <= 0.1 {
                game_state.damage_frame_counter = 6;
                game_state.elapsed_events_count += 1;
                continue;
            }

            if distance <= level_data.hit_radius * (1.0 + HIT_RADIUS_TOLERANCE)
                && distance >= level_data.hit_radius * (1.0 - HIT_RADIUS_TOLERANCE)
            {
                if match game_state.keymap.get_required_input(&event.direction) {
                    (a, None) => is_key_pressed(a) && get_keys_pressed().len() == 1,
                    (a, Some(b)) => is_key_pressed(a) && is_key_pressed(b) && get_keys_pressed().len() == 2,
                } {
                    game_state.elapsed_events_count += 1;
                    continue;
                }
            }

            let note_position = (
                WIDTH / 2.0 - move_dir.0 * distance,
                HEIGHT / 2.0 - move_dir.1 * distance,
            );

            if is_note_near_screen(note_position) {
                draw_note(distance, note_position);
            }
        }
    }

    draw_player(
        &level_data,
        bpm,
        &mut game_state.damage_frame_counter,
        fade_out_progress,
        song_time,
    );
}

fn draw_player(level_data: &LevelData, bpm: f32, damage_frame_c: &mut i32, fade_out_progress: f32, song_time: f32) {
    let player_radius = 13.0 + (song_time * bpm / 60.0 * PI + PI / 2.0).sin() * 1.0;
    let player_color = if *damage_frame_c > 0 {
        *damage_frame_c -= 1;
        RED
    } else {
        WHITE
    };
    draw_circle(WIDTH / 2.0, HEIGHT / 2.0, player_radius, player_color.with_alpha(linear_to_alpha(fade_out_progress, 0.0, 1.0)));
    if song_time > -1.0 {
        if fade_out_progress >= 1.0 {
            draw_circle_lines(WIDTH / 2.0, HEIGHT / 2.0, level_data.hit_radius, 3.0, GRAY);
        } else {
            draw_circle_lines(WIDTH / 2.0, HEIGHT / 2.0, level_data.hit_radius, 3.0, GRAY.with_alpha(linear_to_alpha(fade_out_progress, 0.0, 1.0)));
        }
        // draw_debug_circle_lines(level_data);
    } else if song_time > -3.0 {
        draw_circle_lines(
            WIDTH / 2.0,
            HEIGHT / 2.0,
            level_data.hit_radius,
            3.0,
            GRAY.with_alpha(linear_to_alpha(-song_time, 1.0, 3.0)),
        );
        // draw_debug_circle_lines(level_data);
    }
}

fn draw_debug_circle_lines(level_data: &LevelData) {
    draw_circle_lines(
        WIDTH / 2.0,
        HEIGHT / 2.0,
        level_data.hit_radius * (1.0 + HIT_RADIUS_TOLERANCE),
        3.0,
        DARKGRAY,
    );
    draw_circle_lines(
        WIDTH / 2.0,
        HEIGHT / 2.0,
        level_data.hit_radius * (1.0 - HIT_RADIUS_TOLERANCE),
        3.0,
        DARKGRAY,
    );
}

fn draw_note(distance: f32, note_position: (f32, f32)) {
    let alpha = linear_to_alpha(distance, GRADIENT_INNER_RADIUS, GRADIENT_OUTER_RADIUS);
    draw_circle(
        note_position.0,
        note_position.1,
        NOTE_RADIUS,
        WHITE.with_alpha(alpha),
    );
}

fn linear_to_alpha(distance: f32, lower_bound: f32, upper_bound: f32) -> f32 {
    if distance <= lower_bound {
        1.0
    } else if distance >= upper_bound {
        0.0
    } else {
        let t = 1.0 - (distance - lower_bound) / (upper_bound - lower_bound);
        let luminance = if t <= 0.08 {
            t / 9.033
        } else {
            ((t + 0.16) / 1.16).powi(3)
        };
        if luminance <= 0.0031308 {
            12.92 * luminance
        } else {
            1.055 * luminance.powf(1.0 / 2.4) - 0.055
        }
    }
}

fn is_note_near_screen(note_position: (f32, f32)) -> bool {
    note_position.0 >= -NOTE_RADIUS
        && note_position.0 <= WIDTH + NOTE_RADIUS
        && note_position.1 >= -NOTE_RADIUS
        && note_position.1 <= HEIGHT + NOTE_RADIUS
}
