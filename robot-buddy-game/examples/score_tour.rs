//! Score tour: a demo video of the music answering the game. The same tune in each place,
//! played by whoever's tagging along (Sparky as written, then each recruited buddy's own
//! groove); a challenge where misses tire the band and the kid's struggle brings out the
//! gentlest arrangement; and Pearl Hop, where each counted hop rings the next note.
//!
//!   DEMO_MP4=/tmp/score-tour.mp4 \
//!     cargo run --release -p robot-buddy-game --example score_tour --features screenshots
//!
//! In the cloud, run it under `xvfb-run -a -s "-screen 0 1920x1080x24"`.

#[path = "../tests/common/mod.rs"]
#[allow(dead_code)]
mod common;
mod band;
mod reel;

use band::Band;
use bandstand::live::feel::Feel;
use bandstand::tuning::Tuning;
use common::{Harness, SCREEN};
use reel::{Frame, Output};
use robot_buddy_game::audio::music::Cue;
use robot_buddy_game::draw::{draw_rectangle, draw_text, measure_text, Color};
use robot_buddy_game::game::GameState;
use robot_buddy_game::input::{FrameInput, KeyCode};
use robot_buddy_game::npc::{self, NpcKind};
use robot_buddy_game::tilemap::Map;

const FPS: f32 = 30.0;
const DT: f32 = 1.0 / FPS;

struct Tour {
    h: Harness,
    frames: Vec<Frame>,
    band: Band,
    place: String,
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

    fn press(&mut self, key: KeyCode) {
        self.frame(&FrameInput::empty().with_key_pressed(key));
    }

    /// What the band is doing, in words, for the caption.
    fn band_words(&self) -> String {
        let cue: Cue = self.h.game.music_cue();
        let a = cue.arrangement();
        let feel = match a.feel {
            None | Some(Feel::Swing) => "as written",
            Some(Feel::Bossa) => "bossa",
            Some(Feel::Samba) => "samba",
            Some(Feel::Rock) => "rock",
            Some(Feel::Funk) => "funk",
        };
        let tuning = match a.tuning {
            Some(Tuning::Drunk) => ", wobbly tuning",
            Some(Tuning::Just) => ", just tuning",
            Some(Tuning::Tet7) => ", 7-note tuning",
            Some(Tuning::Harmonic) => ", harmonic tuning",
            _ => "",
        };
        let mood = if cue.gentle {
            " · gentle band".to_string()
        } else if cue.tired > 0 {
            format!(" · battery -{}", cue.tired)
        } else {
            String::new()
        };
        format!("{}: {feel}{tuning}{mood}", self.h.game.current_buddy_name())
    }

    fn draw_caption(&self) {
        let tune = self.h.game.music().map(|t| t.song().title).unwrap_or_default();
        let lines = [format!("{}  ♪ {tune}", self.place), self.band_words()];
        let (_, sh) = SCREEN;
        let size = 22.0;
        let w = lines.iter().map(|l| measure_text(l, None, size as u16, 1.0).width).fold(0.0, f32::max);
        draw_rectangle(12.0, sh - 84.0, w + 24.0, 70.0, Color::new(0.05, 0.04, 0.12, 0.82));
        draw_text(&lines[0], 24.0, sh - 56.0, size, Color::new(1.0, 0.84, 0.25, 1.0));
        draw_text(&lines[1], 24.0, sh - 26.0, size, Color::new(0.75, 0.95, 1.0, 1.0));
    }

    /// Put the hero (and whoever's tagging along) at a spot on another map.
    fn warp(&mut self, map: &'static str, at: (usize, usize), place: &str) {
        self.h.game.map = Map::by_id(map);
        self.h.game.npcs = npc::npcs_for_map(map);
        self.h.game.npcs_offstage.clear();
        self.h.warp_to(at.0, at.1);
        let s = &mut self.h.game.sparky.entity;
        (s.tile_x, s.tile_y) = (at.0, at.1 + 1);
        (s.x, s.y) = (at.0 as f32 * 48.0, (at.1 + 1) as f32 * 48.0);
        (s.target_x, s.target_y) = (s.x, s.y);
        if let Some(c) = self.h.game.companion.as_mut() {
            (c.entity.tile_x, c.entity.tile_y) = (at.0, at.1 + 1);
            (c.entity.x, c.entity.y) = (at.0 as f32 * 48.0, (at.1 + 1) as f32 * 48.0);
            (c.entity.target_x, c.entity.target_y) = (c.entity.x, c.entity.y);
        }
        self.place = place.into();
    }

    /// Hand `kind` a Dum Dum the way a kid does: they join, the band changes style.
    fn recruit(&mut self, kind: NpcKind) {
        self.h.game.dum_dums = self.h.game.dum_dums.max(5);
        // Wanderers wander: walk up again until they're still there to face.
        for _ in 0..20 {
            self.h.walk_to_npc(kind);
            self.h.interact();
            if self.h.game.state == GameState::InteractionMenu {
                break;
            }
            while self.h.game.state != GameState::Playing {
                self.h.press(KeyCode::Escape);
            }
        }
        self.h.select_option("give");
        self.h.finish_dialogue();
        self.idle(0.3);
        while self.h.game.is_dialogue_active() {
            self.press(KeyCode::Space);
            self.idle(0.3);
        }
    }

    /// Sparky back as buddy (the tour skips the walk to wherever he parked).
    fn sparky_again(&mut self) {
        self.h.game.companion = None;
        self.h.game.sparky_parked = false;
    }

    /// Toss Shelly to `aim` with a drag, every frame on camera, and watch her land.
    fn toss(&mut self, aim: u16) {
        let l = self.h.game.pearl_hop_layout(SCREEN).expect("Pearl Hop is open");
        let (hx, hy) = l.scene.home();
        let (tx, ty) = l.scene.drag_point_for(aim);
        self.frame(&FrameInput::empty().with_mouse_click(hx, hy));
        for i in 1..=20 {
            let u = i as f32 / 20.0;
            self.frame(&FrameInput::empty().with_mouse_held(hx + (tx - hx) * u, hy + (ty - hy) * u));
        }
        self.frame(&FrameInput::empty().with_mouse_release(tx, ty));
        self.idle(5.0);
    }
}

fn main() {
    let out = Output::from_env("Score tour", "score_tour_frames", "score-tour.mp4", FPS, SCREEN);
    let mut t = Tour { h: Harness::new(0), frames: Vec::new(), band: Band::new(FPS), place: String::new() };
    t.h.start_dev_game();
    let dev_spot = (t.h.game.player.tile_x, t.h.game.player.tile_y);

    // Robot Land: Sparky plays it as written, then Toasty and Rusty sit in.
    t.warp("robot_land", (12, 8), "Robot Land");
    t.idle(6.0);
    t.recruit(NpcKind::Toaster);
    t.idle(7.0);
    t.recruit(NpcKind::RustyBot);
    t.idle(7.0);

    // The reef: Echo's samba, Shelldon's soft bossa.
    t.sparky_again();
    t.warp("reef", (8, 10), "The reef");
    t.idle(5.0);
    t.recruit(NpcKind::Dolphin);
    t.idle(7.0);
    t.recruit(NpcKind::SeaTurtle);
    t.idle(6.0);

    // Out in space: Bleep, then Zorp on the moon.
    t.warp("asteroid_base", (7, 6), "Asteroid base");
    t.recruit(NpcKind::StationAlien);
    t.idle(6.0);
    t.warp("moon", (5, 6), "The moon");
    t.recruit(NpcKind::MoonAlien);
    t.idle(6.0);

    // A challenge with Sparky: two misses tire the band, then the kid's struggle
    // brings the gentlest band; a right answer perks it back up.
    t.sparky_again();
    t.warp("dev", dev_spot, "Indoors");
    t.place = "A math challenge".into();
    let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
    let talk = |t: &mut Tour| {
        // Sparky stands just below: face him.
        t.h.hold(KeyCode::Down);
        for _ in 0..20 {
            t.h.interact();
            t.h.select_option("talk");
            t.h.finish_dialogue();
            t.h.run_until(|g| g.state != GameState::Dialogue, 300);
            if t.h.game.state == GameState::Challenge { break; }
        }
        let right = t.h.game.correct_choice_index().unwrap();
        (right, (0..3).filter(|&i| i != right).map(|i| keys[i]).collect::<Vec<_>>())
    };
    let (_, wrong) = talk(&mut t);
    t.idle(5.0);
    t.press(wrong[0]);
    t.idle(6.0);
    t.press(wrong[1]);
    t.idle(4.0);
    while t.h.game.state != GameState::Playing {
        t.press(KeyCode::Space);
        t.idle(0.3);
    }
    let (right, _) = talk(&mut t);
    t.idle(7.0);
    t.press(keys[right]);
    t.idle(4.0);

    // Pearl Hop: every stone Shelly counts rings the next note up.
    t.h.game.profile.math_band = 1;
    t.warp("reef", (5, 13), "Pearl Hop");
    t.h.open_pearl_hop();
    t.h.skip_shelly_demo();
    t.idle(1.5);
    let aim = t.h.winning_aim();
    t.toss(aim);
    t.idle(1.0);

    t.band.follow(Cue::SILENT, &[]);
    t.idle(1.0);

    let wav = std::env::var("DEMO_WAV").unwrap_or_else(|_| format!("{}.wav", out.mp4.trim_end_matches(".mp4")));
    t.band.write_wav(&wav);
    println!("{} frames ({:.1}s); soundtrack at {wav}", t.frames.len(), t.frames.len() as f32 / FPS);
    println!("then: ffmpeg -i {} -i {wav} -c:v copy -c:a aac -b:a 160k -shortest out.mp4", out.mp4);
    reel::play(t.frames, out);
}
