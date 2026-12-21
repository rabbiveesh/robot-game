//! The wedding dance demo reel: drives the real game through Sprocket and
//! Rivet's wedding in Robot Land (a few dances at a few different bands, a
//! miss or two, the toffee showers, then a toffee for Sparky). Silent: the
//! band's music is still to come.
//!
//!   DEMO_DIR=/tmp/wedding_frames DEMO_MP4=/tmp/wedding.mp4 \
//!     cargo run --release -p robot-buddy-game --example wedding_demo --features screenshots
//!
//! Logic steps at a fixed 30 fps, so the video is the same every run. In the
//! cloud, run it under `xvfb-run -a -s "-screen 0 1920x1080x24"`.

#[path = "../tests/common/mod.rs"]
#[allow(dead_code)]
mod common;
mod reel;

use std::collections::{HashMap, VecDeque};

use common::{Harness, SCREEN};
use reel::{Frame, Output};
use robot_buddy_domain::logic::dance::DancePhase;
use robot_buddy_game::draw::{draw_rectangle, draw_text, measure_text, Color};
use robot_buddy_game::game::GameState;
use robot_buddy_game::input::{FrameInput, KeyCode};
use robot_buddy_game::npc::{self as npc_mod, NpcKind};
use robot_buddy_game::tilemap::Map;
use robot_buddy_game::ui::dance::DanceId;
use robot_buddy_game::ui::UiAction;

const FPS: f32 = 30.0;
const DT: f32 = 1.0 / FPS;

struct Reel {
    h: Harness,
    frames: Vec<Frame>,
    card: Option<(String, String, f32)>,
}

impl Reel {
    fn frame(&mut self, input: &FrameInput) {
        self.h.game.step(input, DT, SCREEN);
        let time = self.frames.len() as f64 * DT as f64;
        Frame::begin(SCREEN, time);
        self.h.game.render(SCREEN, input);
        self.draw_card(SCREEN);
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

    fn hold(&mut self, key: KeyCode) {
        self.frame(&FrameInput::empty().with_key_down(key));
    }

    fn tap(&mut self, id: DanceId) {
        self.frame(&FrameInput::empty().with_ui_press(UiAction::Dance(id)));
    }

    fn draw_card(&mut self, (sw, sh): (f32, f32)) {
        let Some((title, sub, t)) = self.card.as_mut() else { return };
        *t += DT;
        let alpha = (*t / 0.4).min(1.0);
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.10, 0.04, 0.14, 0.82 * alpha));
        let bounce = ((*t * 3.0).sin() * 6.0).abs();
        let size = (sw / 11.0).min(96.0);
        let tw = measure_text(title, None, size as u16, 1.0).width;
        let ty = sh * 0.45 - bounce;
        draw_text(title, (sw - tw) / 2.0 + 4.0, ty + 4.0, size, Color::from_rgba(200, 60, 130, (255.0 * alpha) as u8));
        draw_text(title, (sw - tw) / 2.0, ty, size, Color::new(1.0, 0.84, 0.25, alpha));
        let ss = size * 0.4;
        let sw2 = measure_text(sub, None, ss as u16, 1.0).width;
        draw_text(sub, (sw - sw2) / 2.0, ty + size * 0.8, ss, Color::new(0.95, 0.92, 1.0, alpha));
    }

    fn card(&mut self, title: &str, sub: &str, seconds: f32) {
        self.card = Some((title.into(), sub.into(), 0.0));
        self.idle(seconds);
        self.card = None;
    }

    fn talk(&mut self, lines: &[(&str, &str)]) {
        self.h.game.say(lines);
        for (_, text) in lines {
            let typing = text.chars().count() as f32 * 0.03;
            let reading = 1.2 + text.chars().count() as f32 * 0.03;
            self.idle(typing + reading);
            self.press(KeyCode::Space);
        }
        while self.h.game.is_dialogue_active() {
            self.press(KeyCode::Space);
        }
        while self.h.game.state != GameState::Playing {
            self.frame(&FrameInput::empty());
        }
    }

    fn walk_to(&mut self, goal: (usize, usize)) {
        for _ in 0..400 {
            let at = (self.h.game.player.tile_x, self.h.game.player.tile_y);
            if at == goal && self.h.game.player_at_rest() { return; }
            let Some(next) = next_step(&self.h, at, goal) else {
                self.idle(0.1);
                continue;
            };
            let key = dir_key(at, next);
            for _ in 0..30 {
                if (self.h.game.player.tile_x, self.h.game.player.tile_y) == next && self.h.game.player_at_rest() { break; }
                self.hold(key);
            }
        }
    }

    fn select(&mut self, option: &str) {
        let key = self.h.game.menu_options.iter().find(|o| o.option_type == option).map(|o| o.key).expect("option on the menu");
        let key = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5][key - 1];
        self.press(key);
    }

    /// Pick `steps` a tap at a time (tens first), as a kid would, then Dance,
    /// and watch it play out.
    fn dance(&mut self, steps: u16) {
        let sizes = self.h.game.active_dance().unwrap().session.round.step_sizes().to_vec();
        loop {
            let have = self.h.game.active_dance().unwrap().session.steps;
            if have == steps { break; }
            let gap = have.abs_diff(steps);
            let n = *sizes.iter().rev().find(|&&n| n <= gap).unwrap_or(&1);
            self.tap(if have < steps { DanceId::More(n) } else { DanceId::Fewer(n) });
            self.idle(0.3);
        }
        self.idle(0.5);
        self.tap(DanceId::Go);
        for _ in 0..600 {
            let p = self.h.game.active_dance().unwrap().session.phase;
            if matches!(p, DancePhase::Choosing | DancePhase::Won) { break; }
            self.frame(&FrameInput::empty());
        }
    }

    /// The steps from where you stand to your partner.
    fn need(&self) -> u16 {
        let s = &self.h.game.active_dance().unwrap().session;
        s.round.steps_from(s.at)
    }

    /// Let the toffees fly, while the band carries on, until the next dance
    /// is called; the next one is sized to `band`.
    fn next_dance(&mut self, band: u8) {
        self.h.game.profile.math_band = band;
        for _ in 0..300 {
            if self.h.game.active_dance().unwrap().session.phase == DancePhase::Choosing { break; }
            self.frame(&FrameInput::empty());
        }
        self.idle(1.6);
    }
}

fn dir_key(from: (usize, usize), to: (usize, usize)) -> KeyCode {
    match (to.0 as i32 - from.0 as i32, to.1 as i32 - from.1 as i32) {
        (0, -1) => KeyCode::Up,
        (0, 1) => KeyCode::Down,
        (-1, 0) => KeyCode::Left,
        _ => KeyCode::Right,
    }
}

fn next_step(h: &Harness, start: (usize, usize), goal: (usize, usize)) -> Option<(usize, usize)> {
    let g = &h.game;
    let blocked = |p: (usize, usize)| g.map.is_solid(p.0, p.1) || g.npcs.iter().any(|n| (n.entity.tile_x, n.entity.tile_y) == p);
    let mut prev = HashMap::from([(start, start)]);
    let mut q = VecDeque::from([start]);
    while let Some(p) = q.pop_front() {
        if p == goal {
            let mut cur = goal;
            while prev[&cur] != start { cur = prev[&cur]; }
            return Some(cur);
        }
        for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            let (nx, ny) = (p.0 as i32 + dx, p.1 as i32 + dy);
            if nx < 0 || ny < 0 { continue; }
            let n = (nx as usize, ny as usize);
            if prev.contains_key(&n) || (blocked(n) && n != goal) { continue; }
            prev.insert(n, p);
            q.push_back(n);
        }
    }
    None
}

fn main() {
    let mut h = Harness::new(7);
    h.start_dev_game();
    h.game.dum_dums = 3;
    h.game.profile.math_band = 1;
    h.game.map = Map::robot_land();
    h.game.npcs = npc_mod::npcs_for_map("robot_land");
    h.game.npcs_offstage.clear();
    h.game.companion = None;
    for n in h.game.npcs.iter_mut() { n.wanders = false; }
    h.warp_to(24, 17);
    let s = &mut h.game.sparky.entity;
    (s.tile_x, s.tile_y) = (23, 17);
    (s.x, s.y) = (23.0 * 48.0, 17.0 * 48.0);
    (s.target_x, s.target_y) = (s.x, s.y);
    let out = Output::from_env("Wedding demo", "wedding_frames", "wedding.mp4", FPS, SCREEN);
    let mut reel = Reel { h, frames: Vec::new(), card: None };

    reel.card("THE ROBOT WEDDING", "Sprocket and Rivet are getting married!", 3.0);
    reel.idle(0.6);
    reel.walk_to((29, 16));
    reel.hold(KeyCode::Up);
    reel.talk(&[
        ("Sprocket", "We're getting married! Dance with us! Everybody dance!"),
        ("Rivet", "When you dance right up to someone, everybody throws toffees!"),
        ("Sparky", "TOFFEES?! I LOVE toffees!"),
    ]);

    // Over to Boombox and ask for a dance.
    reel.walk_to((35, 17));
    reel.hold(KeyCode::Right);
    reel.idle(0.4);
    reel.press(KeyCode::Space);
    reel.idle(0.6);
    if reel.h.game.state == GameState::InteractionMenu {
        reel.select("talk");
    }
    reel.idle(2.2);

    // Band 1: count from 0. One step short, then one more.
    let need = reel.need();
    reel.dance(need - 1);
    reel.idle(0.6);
    let need = reel.need();
    reel.dance(need);
    reel.next_dance(3);

    // Band 3: the gap. Twirl right past, then dance back.
    let need = reel.need();
    reel.dance(need + 2);
    reel.idle(0.6);
    let need = reel.need();
    reel.dance(need);
    reel.next_dance(5);

    // Band 5: the big floor, tens and ones.
    let need = reel.need();
    reel.dance(need);
    reel.next_dance(7);

    // Band 7: jumps.
    let need = reel.need();
    reel.dance(need);
    reel.next_dance(1);
    reel.idle(0.5);
    reel.tap(DanceId::Leave);
    reel.idle(0.8);

    // A toffee for Sparky.
    let (px, py) = (reel.h.game.player.tile_x, reel.h.game.player.tile_y);
    let (sx, sy) = (reel.h.game.sparky.entity.tile_x, reel.h.game.sparky.entity.tile_y);
    if px.abs_diff(sx) + py.abs_diff(sy) != 1 {
        reel.walk_to((sx, sy.saturating_sub(1)));
    }
    let (px, py) = (reel.h.game.player.tile_x, reel.h.game.player.tile_y);
    let (sx, sy) = (reel.h.game.sparky.entity.tile_x, reel.h.game.sparky.entity.tile_y);
    reel.hold(dir_key((px, py), (sx, sy)));
    reel.idle(0.3);
    reel.press(KeyCode::Space);
    reel.idle(0.8);
    if reel.h.game.state == GameState::InteractionMenu {
        reel.select("toffee");
        reel.idle(3.5);
        while reel.h.game.is_dialogue_active() { reel.press(KeyCode::Space); reel.idle(0.2); }
    }
    reel.idle(1.0);
    reel.card("THE ROBOT WEDDING", "dance, catch toffees, trade them with Sparky!", 3.0);

    let secs = reel.frames.len() as f32 / FPS;
    println!("{} frames ({secs:.1}s), toffees {}", reel.frames.len(), reel.h.game.toffees);
    reel::play(reel.frames, out);
}
