use crate::keycode::KeyCodeDef;
use macroquad::input::KeyCode;
use serde::{Deserialize, Serialize};
use crate::track::Direction;

pub enum Screen {
    Main,
    Calibration,
    Game,
}

pub struct GameState {
    pub screen: Screen,
    pub elapsed_events_count: usize,
    pub damage_frame_counter: i32,
    pub fade_out_frame_counter: u32,
    pub player_offset_time: f32,
    pub keymap: Keymap,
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
    pub fn get_required_input(&self, direction: &Direction) -> (KeyCode, Option<KeyCode>) {
        match direction {
            Direction::Left => (self.left, None),
            Direction::Right => (self.right, None),
            Direction::Up => (self.up, None),
            Direction::Down => (self.down, None),
            Direction::NE => (self.up, Some(self.right)),
            Direction::NW => (self.up, Some(self.left)),
            Direction::SE => (self.down, Some(self.right)),
            Direction::SW => (self.down, Some(self.left)),
        }
    }
}
