//! Background music: original chiptune themes written as bandstand `.song` files
//! (`robot-buddy-game/music/`), played by bandstand's NES-style engine, and picked by
//! place and activity.
//!
//! The game core only says which [`Track`] should be playing (`Game::music`); the Bevy
//! app hands that to [`Player`], which builds a bandstand engine for it and crossfades
//! it in through kira: WebAudio on the web, the sound card natively. With no audio
//! device (CI, the headless tests never make a Player) it plays silently.
//!
//! The band plays as written ([`config`]): no tempo drift, no swing, nobody off the
//! grid, none of bandstand's improvising. Music never speeds up, counts down or
//! signals a wrong answer: each place has one calm loop, and puzzles get the gentlest
//! one (no time pressure, ever).

use bandstand::live::feel::Feel;
use bandstand::live::{EngineConfig, Input, SongFile};
use bandstand::tuning::Tuning;

use crate::npc::NpcKind;

pub mod notes;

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

    /// The scale the tune lives in, for notes played over it ([`notes`]): its root (a MIDI
    /// note between G4 and F#5) and a five-note scale, as semitones above the root. Five
    /// notes and no half steps, so a note over any chord of the tune never clashes.
    pub fn scale(self) -> (u8, [u8; 5]) {
        const MAJOR: [u8; 5] = [0, 2, 4, 7, 9];
        const MINOR: [u8; 5] = [0, 3, 5, 7, 10];
        match self {
            Track::Title => (70, MAJOR),
            Track::Hooray => (72, MAJOR),
            Track::Overworld => (67, MAJOR),
            Track::Home | Track::Playtime => (77, MAJOR),
            Track::Thinking => (74, MAJOR),
            // Mischief's D minor and Onward's D major both: no F or F#.
            Track::RobotLand => (74, [0, 2, 5, 7, 9]),
            Track::Undersea => (69, MINOR),
            Track::Space => (76, MAJOR),
            Track::Mystery => (75, MINOR),
            Track::Wedding => (74, [0, 4, 5, 7, 10]),
        }
    }

    /// Whether bandstand can play this tune in another feel: feels need 4/4 and a chord
    /// chart (the 3/4 home waltz keeps its own).
    pub fn takes_feels(self) -> bool {
        !matches!(self, Track::Home | Track::Hooray)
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

/// How whoever's tagging along plays the tune: the buddy sits in with the band. Sparky
/// plays it as written; every other buddy brings a groove ([`Feel`]: bossa, samba, rock,
/// funk), a balance of their own (who leans in, who lays out) and, for a few, a tuning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub feel: Option<Feel>,
    pub tuning: Option<Tuning>,
    /// Pulse 1 (lead), pulse 2, triangle (bass), noise (drums): 1 as written.
    pub mix: [f32; 4],
}

impl Style {
    pub const AS_WRITTEN: Style = Style { feel: None, tuning: None, mix: [1.0; 4] };

    const fn feel(feel: Feel) -> Style {
        Style { feel: Some(feel), tuning: None, mix: [1.0; 4] }
    }
    const fn mix(self, mix: [f32; 4]) -> Style {
        Style { mix, ..self }
    }
    const fn tuned(self, tuning: Tuning) -> Style {
        Style { tuning: Some(tuning), ..self }
    }
}

/// Whoever's tagging along: Sparky, or a character the kid recruited with a Dum Dum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buddy {
    Sparky,
    Npc(NpcKind),
}

/// Each buddy's style. The match names every character with no catch-all, so a new
/// character doesn't compile until someone decides how they play.
pub fn buddy_style(buddy: Buddy) -> Style {
    use Buddy::{Npc, Sparky};
    use Feel::*;
    use NpcKind::*;
    const LEAD_OUT: [f32; 4] = [1.0, 0.6, 0.9, 0.7];
    const SOFT_DRUMS: [f32; 4] = [1.0, 1.0, 1.0, 0.45];
    const NO_DRUMS: [f32; 4] = [1.0, 0.9, 1.0, 0.0];
    const BIG_BOTTOM: [f32; 4] = [0.85, 0.7, 1.0, 1.0];
    match buddy {
        Sparky => Style::AS_WRITTEN,
        // Home and the meadow.
        Npc(Sage | SageLab) => Style::feel(Bossa).mix(LEAD_OUT),
        Npc(DreamSage) => Style::feel(Bossa).tuned(Tuning::Just),
        Npc(Mommy) => Style::feel(Bossa).mix(SOFT_DRUMS),
        Npc(Kid1) => Style::feel(Samba),
        Npc(Kid2) => Style::feel(Funk),
        Npc(Shopkeeper) => Style::feel(Funk).mix(BIG_BOTTOM),
        Npc(GlitchDog) => Style::feel(Funk).tuned(Tuning::Drunk),
        Npc(GroveSpirit) => Style::feel(Bossa).mix(NO_DRUMS),
        Npc(Pip) => Style::feel(Samba).mix(LEAD_OUT),
        Npc(Signpost) => Style::feel(Rock).mix(SOFT_DRUMS),
        // The reef and the trench.
        Npc(ReefShark) => Style::feel(Rock).mix(BIG_BOTTOM),
        Npc(SeaTurtle) => Style::feel(Bossa).mix(SOFT_DRUMS),
        Npc(Dolphin) => Style::feel(Samba).mix(LEAD_OUT),
        Npc(Crab) => Style::feel(Funk),
        Npc(Jelly) => Style::feel(Bossa).tuned(Tuning::Drunk),
        Npc(Octopus) => Style::feel(Funk).mix(BIG_BOTTOM),
        Npc(Clam) => Style::feel(Samba),
        Npc(Anglerfish) => Style::feel(Bossa).mix([1.0, 0.4, 0.9, 0.5]),
        Npc(Eel) => Style::feel(Funk).mix(LEAD_OUT),
        Npc(TurtleElder) => Style::feel(Bossa).mix([1.0, 0.8, 0.9, 0.3]),
        Npc(HermitCrab) => Style::feel(Bossa),
        // Space.
        Npc(MoonAlien) => Style::feel(Funk).tuned(Tuning::Tet7),
        Npc(FuelBot) => Style::feel(Rock),
        Npc(MarsGuardian) => Style::feel(Rock).mix(BIG_BOTTOM),
        Npc(StarKeeper) => Style::feel(Bossa).tuned(Tuning::Just).mix(NO_DRUMS),
        Npc(StationAlien) => Style::feel(Funk).tuned(Tuning::Harmonic),
        Npc(ArcadeAlien) => Style::feel(Samba).mix(BIG_BOTTOM),
        // Robot Land.
        Npc(Toaster) => Style::feel(Rock),
        Npc(SpringBot) => Style::feel(Samba).mix(BIG_BOTTOM),
        Npc(Roomba) => Style::feel(Funk).mix(SOFT_DRUMS),
        Npc(TinyBot) => Style::feel(Samba).mix(LEAD_OUT),
        Npc(RustyBot) => Style::feel(Rock).tuned(Tuning::Drunk),
        Npc(SockBot) => Style::feel(Funk),
        Npc(LampBot) => Style::feel(Bossa).mix(LEAD_OUT),
        Npc(HiccupBot) => Style::feel(Funk).mix([1.0, 0.5, 1.0, 1.0]),
        Npc(FridgeBot) => Style::feel(Bossa).mix(BIG_BOTTOM),
        Npc(WashBot) => Style::feel(Samba).mix(SOFT_DRUMS),
        Npc(BellBot) => Style::feel(Samba).tuned(Tuning::Just),
        Npc(MopBot) => Style::feel(Rock).mix(SOFT_DRUMS),
        // The wedding party.
        Npc(Sprocket) => Style::feel(Bossa).mix(LEAD_OUT),
        Npc(Rivet) => Style::feel(Rock).mix(BIG_BOTTOM),
        Npc(Boombox) => Style::feel(Funk).mix(BIG_BOTTOM),
        // The dev control room's switches never tag along.
        Npc(CtrlBand | CtrlKenkenLevel | CtrlCraReset | CtrlIntroReset | CtrlTriggerKenken
            | CtrlTriggerPattern | CtrlTriggerBalance | CtrlTriggerSudoku | CtrlTriggerChallenge
            | CtrlManipulatives | CtrlToggleEncounters | CtrlTriggerEncounter | CtrlToggleQuest
            | CtrlStartQuest) => Style::AS_WRITTEN,
    }
}

/// Everything the game says about the music this frame (`Game::music_cue`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub track: Option<Track>,
    /// The buddy's style.
    pub buddy: Style,
    /// The buddy's battery, in notches run down by misses: 0 full, up to [`MAX_TIRED`].
    /// A tired band thins out (the second voice and the drums back off); a right answer
    /// or a Dum Dum for the buddy charges it again. Never a sting, never silence.
    pub tired: u8,
    /// The kid looks frustrated: the band goes to its gentlest arrangement (a quiet
    /// bossa, barely any drums) before any help shows up on screen.
    pub gentle: bool,
}

/// The most notches a battery runs down.
pub const MAX_TIRED: u8 = 2;

impl Cue {
    pub const SILENT: Cue = Cue { track: None, buddy: Style::AS_WRITTEN, tired: 0, gentle: false };

    pub fn of(track: Option<Track>) -> Cue {
        Cue { track, ..Cue::SILENT }
    }

    /// What the band is told: the feel, tuning and channel levels.
    pub fn arrangement(&self) -> Style {
        let takes_feels = self.track.map_or(false, Track::takes_feels);
        let mut s = if self.gentle {
            Style { feel: Some(Feel::Bossa), tuning: None, mix: [0.8, 0.35, 0.8, 0.2] }
        } else {
            self.buddy
        };
        if !takes_feels {
            s.feel = None;
        }
        let (second, drums) = match self.tired.min(MAX_TIRED) {
            0 => (1.0, 1.0),
            1 => (0.6, 0.6),
            _ => (0.3, 0.35),
        };
        s.mix[1] *= second;
        s.mix[3] *= drums;
        s
    }

    /// The engine inputs that set the band up for this arrangement.
    pub fn inputs(&self) -> [Input; 3] {
        let s = self.arrangement();
        // `Some(Swing)`: the tune's own feel, never a bandstand-chosen one.
        [
            Input::ForceFeel(Some(s.feel.unwrap_or(Feel::Swing))),
            Input::ForceTuning(Some(s.tuning.unwrap_or(Tuning::Equal))),
            Input::SetMix(s.mix),
        ]
    }
}

/// Seconds the old track takes to fade out when the music changes, and a new place's
/// tune to fade in. A fanfare cuts straight in.
pub const FADE_SECS: f32 = 0.8;

/// Plays what the game asks for. It owns the kira manager, made on the first frame that
/// wants music.
pub struct Player {
    current: Cue,
    live: Option<live::Live>,
    notes: notes::Notes,
}

impl Default for Player {
    fn default() -> Self {
        Player { current: Cue::SILENT, live: None, notes: notes::Notes::default() }
    }
}

impl Player {
    /// Called every frame with what should be playing, and the counting notes the game
    /// just asked for (`Game::take_score_notes`).
    pub fn sync(&mut self, want: Cue, counts: &[u32], enabled: bool) {
        let want = if enabled { want } else { Cue::SILENT };
        if want != self.current {
            let live = self.live.get_or_insert_with(live::Live::start);
            if want.track != self.current.track {
                live.play(&want);
            } else {
                live.arrange(&want);
            }
            self.current = want;
        }
        if let (Some(track), Some(live)) = (self.current.track, self.live.as_mut()) {
            for &n in counts {
                live.note(self.notes.get(track, n));
            }
        }
    }
}

mod live {
    use bandstand::live::playback::{LiveHandle, LiveSoundData, ENGINE_RATE};
    use bandstand::live::Engine;
    use kira::sound::static_sound::StaticSoundData;
    use kira::{AudioManager, AudioManagerSettings, DefaultBackend};

    use super::{config, Cue, Track, FADE_SECS};

    pub struct Live {
        _manager: Option<AudioManager<DefaultBackend>>,
        handle: Option<LiveHandle>,
    }

    impl Live {
        pub fn start() -> Live {
            // The page's AudioContext starts suspended until the kid first taps or
            // presses a key (autoplay policy); web.rs resumes it then.
            #[cfg(target_arch = "wasm32")]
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

        pub fn play(&mut self, cue: &Cue) {
            let Some(h) = self.handle.as_mut() else { return };
            match cue.track {
                Some(t) => match Engine::with_config(&t.song(), ENGINE_RATE, config()) {
                    Ok(mut engine) => {
                        for i in cue.inputs() {
                            engine.post(i);
                        }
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

        /// The same tune, played another way (a new buddy, a tired or gentle band).
        pub fn arrange(&mut self, cue: &Cue) {
            let Some(h) = self.handle.as_mut() else { return };
            for i in cue.inputs() {
                h.post(i);
            }
        }

        /// One counting note, over the band.
        pub fn note(&mut self, note: &StaticSoundData) {
            if let Some(m) = self._manager.as_mut() {
                let _ = m.play(note.clone());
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
    fn every_buddy_but_sparky_changes_how_the_band_plays() {
        assert_eq!(buddy_style(Buddy::Sparky), Style::AS_WRITTEN);
        for k in [NpcKind::Sage, NpcKind::Dolphin, NpcKind::MoonAlien, NpcKind::Toaster, NpcKind::MopBot] {
            assert!(buddy_style(Buddy::Npc(k)).feel.is_some(), "{k:?}");
        }
    }

    #[test]
    fn a_gentle_band_is_quieter_than_any_buddy_and_a_tired_one_thins() {
        let cue = |buddy, tired, gentle| Cue { track: Some(Track::Overworld), buddy: buddy_style(buddy), tired, gentle };
        let loud = |c: Cue| c.arrangement().mix.iter().sum::<f32>();
        for b in [Buddy::Sparky, Buddy::Npc(NpcKind::Shopkeeper), Buddy::Npc(NpcKind::ReefShark)] {
            assert!(loud(cue(b, 0, true)) < loud(cue(b, 0, false)), "{b:?}");
            assert!(loud(cue(b, 1, false)) < loud(cue(b, 0, false)), "{b:?}");
            assert!(loud(cue(b, 2, false)) < loud(cue(b, 1, false)), "{b:?}");
            // Tired never means silent: the tune and the bass carry on as written.
            let m = cue(b, 2, false).arrangement().mix;
            assert!(m[0] > 0.5 && m[2] > 0.5, "{b:?}");
        }
        assert_eq!(cue(Buddy::Sparky, 0, true).arrangement().feel, Some(Feel::Bossa));
    }

    #[test]
    fn the_waltz_keeps_its_own_feel_whoever_comes_along() {
        let c = Cue { track: Some(Track::Home), buddy: buddy_style(Buddy::Npc(NpcKind::Toaster)), tired: 0, gentle: false };
        assert_eq!(c.arrangement().feel, None);
    }

    #[test]
    fn a_buddy_really_changes_what_the_band_plays() {
        let render = |cue: Cue| {
            let mut e = Engine::with_config(&Track::Overworld.song(), 32_000, config()).unwrap();
            for i in cue.inputs() { e.post(i); }
            let mut out = vec![bandstand::Frame::ZERO; 32_000 * 4];
            e.fill(&mut out);
            out
        };
        let sparky = render(Cue { buddy: buddy_style(Buddy::Sparky), ..Cue::of(Some(Track::Overworld)) });
        let plain = render(Cue::of(Some(Track::Overworld)));
        assert!(sparky.iter().zip(&plain).all(|(a, b)| a.left == b.left), "Sparky plays it as written");
        let toaster = render(Cue { buddy: buddy_style(Buddy::Npc(NpcKind::Toaster)), ..Cue::of(Some(Track::Overworld)) });
        assert!(toaster.iter().zip(&plain).any(|(a, b)| (a.left - b.left).abs() > 1e-3));
    }

    #[test]
    fn the_fanfare_plays_once_and_places_loop() {
        for t in Track::ALL {
            assert_eq!(t.song().looping, t != Track::Hooray, "{}", t.stem());
        }
    }
}

