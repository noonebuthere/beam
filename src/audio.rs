use crate::track::Track;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::PlaybackState;
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Value};
use std::path::{Path, PathBuf};

pub struct AudioHandler {
    audio_manager: AudioManager,
    handle: Option<StaticSoundHandle>,
    total_duration: Option<f32>,
}

impl AudioHandler {
    pub fn new() -> AudioHandler {
        Self {
            audio_manager: AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())
                .unwrap(),
            handle: None,
            total_duration: None,
        }
    }

    pub fn get_total_song_duration(&self) -> Option<f32> {
        self.total_duration
    }

    pub fn play_track(&mut self, track: &Track) -> Result<(), String> {
        self.load_song(song_path(track.get_audio_file()))
    }

    pub fn load_song(&mut self, path: impl AsRef<Path>) -> Result<(), String> {
        let song = StaticSoundData::from_file(path)
            .map_err(|e| return e)
            .unwrap();
        self.total_duration = Some(song.duration().as_secs_f32());
        self.handle = Some(self.audio_manager.play(song).map_err(|e| return e).unwrap());
        Ok(())
    }

    pub fn set_looping(&mut self, state: bool) -> Result<(), String> {
        match &mut self.handle {
            None => Err("not playing".to_string()),
            Some(handle) => {
                if state {
                    handle.set_loop_region(0.0..);
                } else {
                    handle.set_loop_region(None);
                }
                Ok(())
            }
        }
    }

    fn unwrap_handle(&self) -> Result<&StaticSoundHandle, String> {
        if let Some(handle) = &self.handle {
            Ok(handle)
        } else {
            Err("No song loaded".to_string())
        }
    }

    fn unwrap_handle_mut(&mut self) -> Result<&mut StaticSoundHandle, String> {
        if let Some(handle) = &mut self.handle {
            Ok(handle)
        } else {
            Err("No song loaded".to_string())
        }
    }

    pub fn get_current_playback_position(&self) -> Result<f64, String> {
        Ok(self.unwrap_handle()?.position())
    }

    pub fn pause(&mut self) -> Result<(), String> {
        self.unwrap_handle_mut()?.pause(Default::default());
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), String> {
        self.unwrap_handle_mut()?.resume(Default::default());
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        self.unwrap_handle_mut()?.stop(Default::default());
        self.handle = None;
        Ok(())
    }

    pub fn set_volume(&mut self, volume: impl Into<Value<Decibels>>) -> Result<(), String> {
        self.unwrap_handle_mut()?
            .set_volume(volume, Default::default());
        Ok(())
    }

    pub fn is_playing(&self) -> bool {
        match &self.handle {
            None => false,
            Some(h) => h.state() == PlaybackState::Playing,
        }
    }
}

pub fn song_path(file: &str) -> PathBuf {
    if cfg!(debug_assertions) {
        PathBuf::from("songs").join(file)
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("songs").join(file)))
            .unwrap_or_else(|| PathBuf::from("songs").join(file))
    }
}
