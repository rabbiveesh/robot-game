//! Background music: original chiptune themes written as bandstand `.song` files
//! (`robot-buddy-game/music/`), played by bandstand's NES-style engine, and picked by
//! place and activity.
//!
//! The game core only says which [`Track`] should be playing (`Game::music`); the Bevy
//! app hands that to [`Player`], which builds a bandstand engine for it and crossfades
//! it in through kira (WebAudio on the web). Native builds stay silent, like speech.
//!
//! The band plays as written ([`config`]): no tempo drift, no swing, nobody off the
//! grid, none of bandstand's improvising. Music never speeds up, counts down or
//! signals a wrong answer: each place has one calm loop, and puzzles get the gentlest
//! one (no time pressure, ever).

use bandstand::live::{EngineConfig, SongFile};

/// Every piece of music in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Track {
    /// Title screen and naming the hero.
    Title,
    /// The meadow and the grove.
    Overworld,
    /// Indoors: home, Gizmo's lab, Bolt's shop.
    Home,
    /// Robot Land and the bot houses.
    RobotLand,
    /// The reef, the trench, the cove and the dive.
    Undersea,
    /// The space hub and the planets.
    Space,
    /// The dream, the glitchy doghouse and the Dogfish House.
    Mystery,
    /// Math challenges and logic puzzles: quiet, so the kid can think.
    Thinking,
    /// Minigames: Pearl Hop, the Sock Shop, the arcade.
    Playtime,
    /// A short fanfare when a quest is done. Plays once.
    Hooray,
    /// The band at Sprocket and Rivet's wedding dance in Robot Land: a hora.
    Wedding,
}

impl Track {
    pub const ALL: [Track; 11] = [
        Track::Title, Track::Overworld, Track::Home, Track::RobotLand, Track::Undersea,
        Track::Space, Track::Mystery, Track::Thinking, Track::Playtime, Track::Hooray,
        Track::Wedding,
    ];

    /// The `.song` file's stem in `music/`.
    pub fn stem(self) -> &'static str {
        match self {
            Track::Title => "title",
            Track::Overworld => "overworld",
            Track::Home => "home",
            Track::RobotLand => "robot_land",
            Track::Undersea => "undersea",
            Track::Space => "space",
            Track::Mystery => "mystery",
            Track::Thinking => "thinking",
            Track::Playtime => "playtime",
            Track::Hooray => "hooray",
            Track::Wedding => "wedding",
        }
    }

    /// The `.song` source, compiled in.
    pub fn text(self) -> &'static str {
        match self {
            Track::Title => include_str!("../../../music/title.song"),
            Track::Overworld => include_str!("../../../music/overworld.song"),
            Track::Home => include_str!("../../../music/home.song"),
            Track::RobotLand => include_str!("../../../music/robot_land.song"),
            Track::Undersea => include_str!("../../../music/undersea.song"),
            Track::Space => include_str!("../../../music/space.song"),
            Track::Mystery => include_str!("../../../music/mystery.song"),
            Track::Thinking => include_str!("../../../music/thinking.song"),
            Track::Playtime => include_str!("../../../music/playtime.song"),
            Track::Hooray => include_str!("../../../music/hooray.song"),
            Track::Wedding => include_str!("../../../music/wedding.song"),
        }
    }

    /// The parsed song. The files are checked by a test, so this doesn't fail in play.
    pub fn song(self) -> SongFile {
        SongFile::parse(self.text()).unwrap_or_else(|e| panic!("music/{}.song: {e}", self.stem()))
    }

    /// Seconds in one pass (for a fanfare: how long it plays).
    pub fn seconds(self) -> f32 {
        let s = self.song();
        (s.beats() * 60.0 / s.bpm as f64) as f32
    }
}

/// How the band plays every track: exactly as written.
pub fn config() -> EngineConfig {
    EngineConfig { seed: 0, ..EngineConfig::on_grid() }
}

/// Which track a place plays, by map id.
pub fn track_for_map(map_id: &str) -> Track {
    match map_id {
        "overworld" | "grove" => Track::Overworld,
        "dream" | "doghouse" | "dogfish_house" => Track::Mystery,
        "reef" | "trench" | "cove_home" => Track::Undersea,
        "space_hub" | "moon" | "mars" | "asteroid_base" | "goyish_map" => Track::Space,
        id if id == "robot_land" || id.starts_with("bot_house") => Track::RobotLand,
        _ => Track::Home,
    }
}

/// Seconds the old track takes to fade out when the music changes, and a new place's
/// tune to fade in. A fanfare cuts straight in.
pub const FADE_SECS: f32 = 0.8;

/// Plays what the game asks for. On the web it owns the kira manager, made on the first
/// frame that wants music; elsewhere it only remembers what would be playing.
#[derive(Default)]
pub struct Player {
    current: Option<Track>,
    #[cfg(target_arch = "wasm32")]
    live: Option<web::Live>,
}

impl Player {
    /// Called every frame with what should be playing.
    pub fn sync(&mut self, want: Option<Track>, enabled: bool) {
        let want = if enabled { want } else { None };
        if want == self.current {
            return;
        }
        self.current = want;
        #[cfg(target_arch = "wasm32")]
        self.live.get_or_insert_with(web::Live::start).play(want);
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use bandstand::live::playback::{LiveHandle, LiveSoundData, ENGINE_RATE};
    use bandstand::live::Engine;
    use kira::{AudioManager, AudioManagerSettings, DefaultBackend};

    use super::{config, Track, FADE_SECS};

    pub struct Live {
        _manager: Option<AudioManager<DefaultBackend>>,
        handle: Option<LiveHandle>,
    }

    impl Live {
        pub fn start() -> Live {
            // The page's AudioContext starts suspended until the kid first taps or
            // presses a key (autoplay policy); web.rs resumes it then.
            crate::web::resume_audio_on_gesture();
            match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
                Ok(mut m) => {
                    let handle = m.play(LiveSoundData::new()).ok();
                    Live { _manager: Some(m), handle }
                }
                Err(e) => {
                    bevy::log::warn!("no audio output ({e:?}): playing silently");
                    Live { _manager: None, handle: None }
                }
            }
        }

        pub fn play(&mut self, track: Option<Track>) {
            let Some(h) = self.handle.as_mut() else { return };
            match track {
                Some(t) => match Engine::with_config(&t.song(), ENGINE_RATE, config()) {
                    Ok(engine) => {
                        let fade_in = if t == Track::Hooray { 0.01 } else { FADE_SECS };
                        h.play(engine, fade_in, FADE_SECS);
                    }
                    Err(e) => bevy::log::warn!("music/{}.song: {e}", t.stem()),
                },
                None => {
                    h.stop(FADE_SECS);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bandstand::live::Engine;

    #[test]
    fn every_song_parses_and_plays() {
        for t in Track::ALL {
            let mut e = Engine::with_config(&t.song(), 32_000, config()).unwrap();
            let mut out = [bandstand::Frame::ZERO; 8192];
            e.fill(&mut out);
            assert!(out.iter().any(|f| f.left.abs() > 1e-3), "{} is silent", t.stem());
        }
    }

    #[test]
    fn the_fanfare_plays_once_and_places_loop() {
        for t in Track::ALL {
            assert_eq!(t.song().looping, t != Track::Hooray, "{}", t.stem());
        }
    }
}
