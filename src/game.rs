use crate::audio::AudioHandler;
use crate::consts::{
    GRADIENT_INNER_RADIUS, GRADIENT_OUTER_RADIUS, HEIGHT, HIT_RADIUS_TOLERANCE, NOTE_RADIUS,
    SHIELD_SURVIVAL_TIME, WIDTH,
};
use crate::game_state::{GameState, ShieldType};
use crate::track::{NoteEvent, NoteMode};
use crate::LevelData;
use macroquad::color::{GRAY, RED, WHITE};
use macroquad::prelude::{draw_circle, draw_circle_lines, MAGENTA, SKYBLUE};
use macroquad::shapes::draw_arc;
use std::f32::consts::PI;

pub fn process_game(
    audio_handler: &mut AudioHandler,
    level_data: &LevelData,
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
    } else if game_state.fade_out_frame_counter == 1 {
        // display score, etc
        todo!()
    } else if song_time >= 0.0 {
        game_state.update_inputs();
        for i in game_state.elapsed_events_count..events.len() {
            let (hit_time, event) = &events[i];
            let move_dir = event.move_direction();
            let distance = level_data.hit_radius + (hit_time - song_time) * level_data.note_speed;

            if distance <= 0.1 {
                game_state.damage_frame_counter = 6;
                game_state.elapsed_events_count += 1;
                continue;
            }

            if let Some(dir) = game_state.keymap.get_pressed_direction() {
                game_state.player_shield_direction = dir;
                game_state.player_shield_counter = SHIELD_SURVIVAL_TIME;
            }

            if distance <= level_data.hit_radius * (1.0 + HIT_RADIUS_TOLERANCE)
                && distance >= level_data.hit_radius * (1.0 - HIT_RADIUS_TOLERANCE)
            {
                if game_state.player_shield_counter > 0
                    && game_state.player_shield_direction == event.direction
                    && game_state.player_shield_type.can_destroy(&event.mode)
                {
                    game_state.elapsed_events_count += 1;
                    continue;
                }
            }

            let note_position = (
                WIDTH / 2.0 - move_dir.0 * distance,
                HEIGHT / 2.0 - move_dir.1 * distance,
            );

            if is_note_near_screen(note_position) {
                draw_note(event.mode, distance, note_position);
            }
        }
    }

    draw_player(
        &level_data,
        &mut game_state.damage_frame_counter,
        fade_out_progress,
        song_time,
    );

    if game_state.player_shield_counter > 0 {
        game_state.player_shield_counter -= 1;
        draw_player_shield(game_state, &level_data);
    }
}

fn draw_player_shield(game_state: &mut GameState, level_data: &LevelData) {
    let starting_angle = game_state.player_shield_direction.get_angle() - 22.5;
    let color = match game_state.player_shield_type {
        ShieldType::Normal => SKYBLUE,
        ShieldType::Red => MAGENTA,
    };
    draw_arc(
        WIDTH / 2.0,
        HEIGHT / 2.0,
        12,
        level_data.hit_radius,
        starting_angle,
        7.0,
        45.0,
        color,
    );
}

fn draw_player(
    level_data: &LevelData,
    damage_frame_c: &mut i32,
    fade_out_progress: f32,
    song_time: f32,
) {
    let player_radius = 13.0 + (song_time * level_data.bpm / 60.0 * PI + PI / 2.0).sin() * 1.0;
    let player_color = if *damage_frame_c > 0 {
        *damage_frame_c -= 1;
        RED
    } else {
        WHITE
    };
    draw_circle(
        WIDTH / 2.0,
        HEIGHT / 2.0,
        player_radius,
        player_color.with_alpha(linear_to_alpha(fade_out_progress, 0.0, 1.0)),
    );
    if song_time > -1.0 {
        if fade_out_progress >= 1.0 {
            draw_circle_lines(WIDTH / 2.0, HEIGHT / 2.0, level_data.hit_radius, 3.0, GRAY);
        } else {
            draw_circle_lines(
                WIDTH / 2.0,
                HEIGHT / 2.0,
                level_data.hit_radius,
                3.0,
                GRAY.with_alpha(linear_to_alpha(fade_out_progress, 0.0, 1.0)),
            );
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

// fn draw_debug_circle_lines(level_data: &LevelData) {
//     draw_circle_lines(
//         WIDTH / 2.0,
//         HEIGHT / 2.0,
//         level_data.hit_radius * (1.0 + HIT_RADIUS_TOLERANCE),
//         3.0,
//         DARKGRAY,
//     );
//     draw_circle_lines(
//         WIDTH / 2.0,
//         HEIGHT / 2.0,
//         level_data.hit_radius * (1.0 - HIT_RADIUS_TOLERANCE),
//         3.0,
//         DARKGRAY,
//     );
// }

fn draw_note(mode: NoteMode, distance: f32, note_position: (f32, f32)) {
    let alpha = linear_to_alpha(distance, GRADIENT_INNER_RADIUS, GRADIENT_OUTER_RADIUS);
    let note_color = match mode {
        NoteMode::Normal => SKYBLUE,
        NoteMode::Red => MAGENTA,
    };

    draw_circle(
        note_position.0,
        note_position.1,
        NOTE_RADIUS,
        note_color.with_alpha(alpha),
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
