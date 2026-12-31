use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, SQRT_2};
use std::path::Path;

#[derive(Serialize, Deserialize, Debug)]
pub struct Track {
    name: String,
    author: Option<String>,
    mapper: Option<String>,
    start_offset: f32,
    version: usize,
    audio_file: String,
    chart: Chart,
    level_data: LevelData
}

impl Track {
    pub fn new(
        name: impl Into<String>,
        author: Option<impl Into<String>>,
        mapper: Option<impl Into<String>>,
        visual_offset: f32,
        version: usize,
        audio_file: impl Into<String>,
        chart: Chart,
        level_data: LevelData
    ) -> Track {
        Self {
            name: name.into(),
            author: author.map(Into::into),
            mapper: mapper.map(Into::into),
            start_offset: visual_offset,
            version,
            audio_file: audio_file.into(),
            chart,
            level_data,
        }
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Track, String> {
        let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str::<Track>(&data).map_err(|e| e.to_string())
    }

    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let data = serde_json::to_string(self).map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())
    }

    pub fn get_audio_file(&self) -> &str {
        &self.audio_file
    }

    pub fn get_start_offset(&self) -> f32 {
        self.start_offset
    }

    pub fn get_map_events(&self) -> &Vec<(f32, NoteEvent)> {
        &self.chart.events
    }
    
    pub fn get_level_data(&self) -> LevelData {
        self.level_data.clone()
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Chart {
    pub events: Vec<(f32, NoteEvent)>,
}

impl Chart {
    pub fn new(mut events: Vec<(f32, NoteEvent)>) -> Chart {
        events.sort_by(|e, o| e.0.total_cmp(&o.0));
        Self { events }
    }
}

#[derive(Serialize, Deserialize, Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    NE,
    SE,
    NW,
    SW,
}

impl Direction {
    pub fn get_angle(&self) -> f32 {
        match self {
            Direction::Right => 0.0,
            Direction::SE => 45.0,
            Direction::Down => 90.0,
            Direction::SW => 135.0,
            Direction::Left => 180.0,
            Direction::NW => -135.0,
            Direction::Up => -90.0,
            Direction::NE => -45.0,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Copy, Clone, Eq, PartialEq)]
pub enum NoteMode {
    Normal,
    Red
}

#[derive(Serialize, Deserialize, Debug, Copy, Clone)]
pub struct NoteEvent {
    pub direction: Direction,
    pub mode: NoteMode,
}

impl NoteEvent {
    pub fn move_direction(&self) -> (f32, f32) {
        match self.direction {
            Direction::Up => (0.0, 1.0),
            Direction::Down => (0.0, -1.0),
            Direction::Left => (1.0, 0.0),
            Direction::Right => (-1.0, 0.0),
            Direction::NE => (-1.0 / SQRT_2, 1.0 / SQRT_2),
            Direction::SE => (-1.0 / SQRT_2, -1.0 / SQRT_2),
            Direction::NW => (1.0 / SQRT_2, 1.0 / SQRT_2),
            Direction::SW => (1.0 / SQRT_2, -1.0 / SQRT_2),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LevelData {
    pub hit_radius: f32,
    pub note_speed: f32,
    pub bpm: f32,
}

impl LevelData {
    pub fn new(hit_radius: f32, note_speed: f32, bpm: f32) -> Self {
        Self {
            hit_radius,
            note_speed,
            bpm
        }
    }
}
