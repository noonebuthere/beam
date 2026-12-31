use crate::consts::ACTION_0_KEYBIND;
use crate::keycode::KeyCodeDef;
use crate::track::{Direction, NoteMode};
use macroquad::input::{is_key_down, KeyCode};
use serde::{Deserialize, Serialize};

pub enum Screen {
    Main,
    Calibration,
    Game,
}

pub enum ShieldType {
    Normal,
    Red,
}

impl ShieldType {
    pub fn can_destroy(&self, mode: &NoteMode) -> bool {
        match self {
            ShieldType::Normal => vec![NoteMode::Normal],
            ShieldType::Red => vec![NoteMode::Red],
        }
        .contains(mode)
    }
}

pub struct GameState {
    pub screen: Screen,
    pub elapsed_events_count: usize,
    pub damage_frame_counter: i32,
    pub fade_out_frame_counter: u32,
    pub player_offset_time: f32,
    pub player_shield_direction: Direction,
    pub player_shield_counter: u32,
    pub player_shield_type: ShieldType,
    pub keymap: Keymap,
}

impl GameState {
    pub fn update_inputs(&mut self) {
        self.player_shield_type = if self.keymap.is_modulation_key_active() {
            ShieldType::Red
        } else {
            ShieldType::Normal
        }
    }
}

pub const DEFAULT_KEYMAP: Keymap = Keymap {
    up: KeyCode::Up,
    down: KeyCode::Down,
    left: KeyCode::Left,
    right: KeyCode::Right,
};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Keymap {
    #[serde(with = "KeyCodeDef")]
    pub up: KeyCode,
    #[serde(with = "KeyCodeDef")]
    pub down: KeyCode,
    #[serde(with = "KeyCodeDef")]
    pub left: KeyCode,
    #[serde(with = "KeyCodeDef")]
    pub right: KeyCode,
}

impl Keymap {
    fn is_modulation_key_active(&self) -> bool {
        is_key_down(ACTION_0_KEYBIND)
    }

    pub fn get_pressed_direction(&self) -> Option<Direction> {
        let up = is_key_down(self.up);
        let right = is_key_down(self.right);
        let down = is_key_down(self.down);
        let left = is_key_down(self.left);

        match (up, right, down, left) {
            (true, true, false, false) => Some(Direction::NE),
            (true, false, false, true) => Some(Direction::NW),
            (false, true, true, false) => Some(Direction::SE),
            (false, false, true, true) => Some(Direction::SW),
            (true, false, false, false) => Some(Direction::Up),
            (false, true, false, false) => Some(Direction::Right),
            (false, false, true, false) => Some(Direction::Down),
            (false, false, false, true) => Some(Direction::Left),
            _ => None,
        }
    }
}
