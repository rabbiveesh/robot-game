//! Music tour: a demo video with the game's own soundtrack. It drives the real game
//! from the title screen through a challenge, the meadow, Gizmo's lab, Robot Land, the
//! reef, space and the dream world, and ends on the quest fanfare. Every frame it asks
//! `Game::music` what should be playing and feeds that to bandstand's live sound exactly
//! as the web build does (same engines, same crossfades), rendered without an audio
//! device into a WAV that ffmpeg lays under the video.
//!
//!   DEMO_DIR=/tmp/music_tour_frames DEMO_MP4=/tmp/music-tour.mp4 \
//!     cargo run --release -p robot-buddy-game --example music_tour --features screenshots
//!
//! The video is written silent first (`reel`), then `DEMO_MP4` is remuxed with the audio.
//! In the cloud, run it under `xvfb-run -a -s "-screen 0 1920x1080x24"`.

#[path = "../tests/common/mod.rs"]
#[allow(dead_code)]
mod common;
mod band;
mod reel;

use band::Band;
use common::{Harness, SCREEN};
use reel::{Frame, Output};
use robot_buddy_game::audio::music::Cue;
use robot_buddy_game::draw::{draw_rectangle, draw_text, measure_text, Color};
use robot_buddy_game::game::GameState;
use robot_buddy_game::input::{FrameInput, KeyCode};
use robot_buddy_game::npc;
use robot_buddy_game::tilemap::Map;

const FPS: f32 = 30.0;
const DT: f32 = 1.0 / FPS;

struct Tour {
    h: Harness,
    frames: Vec<Frame>,
    band: Band,
    /// A caption in the corner: where we are and what's playing.
    caption: Option<String>,
}

impl Tour {
    fn frame(&mut self, input: &FrameInput) {
        self.h.game.step(input, DT, SCREEN);
        let counts = self.h.game.take_score_notes();
        self.band.follow(self.h.game.music_cue(), &counts);
        self.band.render_frame(self.frames.len());
        let time = self.frames.len() as f64 * DT as f64;
        Frame::begin(SCREEN, time);
        self.h.game.render(SCREEN, input);
        self.draw_caption();
        self.frames.push(Frame::capture(&self.h.game, SCREEN, time));
    }

    fn idle(&mut self, seconds: f32) {
        for _ in 0..(seconds * FPS) as u32 {
            self.frame(&FrameInput::empty());
        }
    }

    fn hold(&mut self, key: KeyCode, seconds: f32) {
        for _ in 0..(seconds * FPS) as u32 {
            self.frame(&FrameInput::empty().with_key_down(key));
        }
    }

    fn draw_caption(&self) {
        let Some(place) = &self.caption else { return };
        let tune = self.h.game.music().map(|t| t.song().title).unwrap_or_default();
        let text = &format!("{place}  ♪ {tune}");
        // Bottom left: the settings gear lives bottom right.
        let (_, sh) = SCREEN;
        let size = 24.0;
        let w = measure_text(text, None, size as u16, 1.0).width;
        draw_rectangle(12.0, sh - 54.0, w + 24.0, 40.0, Color::new(0.05, 0.04, 0.12, 0.8));
        draw_text(text, 24.0, sh - 26.0, size, Color::new(1.0, 0.84, 0.25, 1.0));
    }

    fn caption(&mut self, place: &str) {
        self.caption = Some(place.into());
    }

    /// Put the hero (and Sparky beside them) at a spot on another map.
    fn warp(&mut self, map: &'static str, at: (usize, usize)) {
        self.h.game.map = Map::by_id(map);
        self.h.game.npcs = npc::npcs_for_map(map);
        self.h.game.npcs_offstage.clear();
        self.h.warp_to(at.0, at.1);
        let s = &mut self.h.game.sparky.entity;
        (s.tile_x, s.tile_y) = (at.0, at.1 + 1);
        (s.x, s.y) = (at.0 as f32 * 48.0, (at.1 + 1) as f32 * 48.0);
        (s.target_x, s.target_y) = (s.x, s.y);
    }
}

fn main() {
    let out = Output::from_env("Music tour", "music_tour_frames", "music-tour.mp4", FPS, SCREEN);
    let mut t = Tour { h: Harness::new(0), frames: Vec::new(), band: Band::new(FPS), caption: None };

    // The title screen.
    t.caption("Title screen");
    t.idle(6.0);

    // Into the dev room. Talking to Sparky rolls a challenge on this seed (see story.rs).
    t.h.start_dev_game();
    t.caption("Indoors");
    t.idle(4.0);
    t.h.hold(KeyCode::Right);
    t.h.interact();
    t.h.select_option("talk");
    t.h.finish_dialogue();
    t.h.wait_until(|g| g.state == GameState::Challenge);
    t.caption("A math challenge");
    t.idle(7.0);
    t.h.answer_correctly();
    t.h.wait_until(|g| g.state == GameState::Playing);

    // Out on the meadow, then up the path into Gizmo's lab.
    t.warp("overworld", (19, 9));
    t.caption("The meadow");
    t.hold(KeyCode::Right, 1.2);
    t.hold(KeyCode::Up, 0.6);
    t.hold(KeyCode::Right, 1.0);
    t.idle(1.0);
    t.hold(KeyCode::Left, 1.0);
    t.idle(1.5);
    t.warp("lab", (5, 5));
    t.caption("Gizmo's lab");
    t.idle(3.0);

    // Robot Land.
    t.warp("robot_land", (10, 8));
    t.caption("Robot Land");
    t.hold(KeyCode::Right, 1.0);
    t.idle(2.0);
    t.hold(KeyCode::Left, 1.5);
    t.idle(3.0);

    // Under the sea.
    t.warp("reef", (8, 8));
    t.caption("The reef");
    t.hold(KeyCode::Up, 0.8);
    t.idle(2.0);
    t.hold(KeyCode::Right, 1.0);
    t.idle(3.0);

    // Space.
    t.warp("space_hub", (8, 9));
    t.caption("The space hub");
    t.hold(KeyCode::Left, 0.8);
    t.idle(5.0);

    // The dream.
    t.warp("dream", (14, 12));
    t.caption("The dream");
    t.hold(KeyCode::Left, 1.0);
    t.idle(5.0);

    // A quest done: the fanfare, then the place's tune again.
    t.warp("overworld", (19, 9));
    t.caption("The meadow");
    t.idle(2.0);
    t.h.game.say(&[("Sparky", "We did it! Quest complete!")]);
    t.h.game.play_fanfare();
    t.idle(5.0);
    while t.h.game.is_dialogue_active() {
        t.frame(&FrameInput::empty().with_key_pressed(KeyCode::Space));
        t.idle(0.2);
    }
    t.idle(4.0);
    t.band.follow(Cue::SILENT, &[]);
    t.idle(1.0);

    let wav = std::env::var("DEMO_WAV").unwrap_or_else(|_| format!("{}.wav", out.mp4.trim_end_matches(".mp4")));
    t.band.write_wav(&wav);
    println!("{} frames ({:.1}s); soundtrack at {wav}", t.frames.len(), t.frames.len() as f32 / FPS);
    println!("then: ffmpeg -i {} -i {wav} -c:v copy -c:a aac -b:a 160k -shortest out.mp4", out.mp4);
    reel::play(t.frames, out);
}
