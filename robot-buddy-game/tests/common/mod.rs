//! Test harness for headless story-style integration tests.
//!
//! Wraps Game with primitive frame-driving helpers (press, type_chars,
//! advance, run_until) and a few story-level helpers built on top.
//! Render is never called, so no window is needed.

#![allow(dead_code)] // helpers are added as tests need them

use robot_buddy_game::input::KeyCode;
use robot_buddy_game::game::{Game, GameEvent, GameState};
use robot_buddy_game::input::FrameInput;
use robot_buddy_game::npc::NpcKind;
use robot_buddy_game::save::InMemoryBackend;
use robot_buddy_game::ui;
use robot_buddy_game::ui::probe::UiProbe;
use robot_buddy_game::ui::rect::UiRect;
use robot_buddy_game::ui::{ArtId, UiAction};

pub const SCREEN: (f32, f32) = (960.0, 720.0);
pub const DT: f32 = 1.0 / 60.0;

/// Default frame budget for `run_until`. A real loop runs ~60 frames/second,
/// so 600 = 10 seconds of in-game time. Loud panic if a wait exceeds this —
/// usually means the predicate will never trigger.
const DEFAULT_BUDGET: usize = 600;

pub struct Harness {
    pub game: Game,
    /// Bevy's layout of the panels, built on the first tap.
    probe: Option<UiProbe>,
    /// Where the art slots a step reads were laid out (the hands-on
    /// workspace), and the challenge panel they were laid out for.
    art_cache: Option<(ui::challenge::ChallengeView, Vec<(ArtId, UiRect)>)>,
}

impl Harness {
    /// Start a fresh game seeded for determinism. Each Harness owns its own
    /// in-memory save backend, so tests don't write /tmp and parallel tests
    /// don't share storage.
    pub fn new(seed: u64) -> Self {
        Harness {
            game: Game::with_backend(seed, Box::new(InMemoryBackend::default())),
            probe: None,
            art_cache: None,
        }
    }

    /// Start on the title screen over existing storage, as if a browser
    /// already held saves. Keep a clone of `backend` to inspect what's
    /// written — clones share one store.
    pub fn with_backend(seed: u64, backend: InMemoryBackend) -> Self {
        let mut game = Game::with_backend(seed, Box::new(backend));
        game.refresh_save_slots();
        Harness { game, probe: None, art_cache: None }
    }

    // ─── Primitive frame drivers ─────────────────────────

    /// One frame with the given input. Art slots a step reads (where the
    /// hands-on workspace sits) come from Bevy's layout of the panels, as the
    /// app hands them over.
    pub fn step(&mut self, input: &FrameInput) {
        let mut input = input.clone();
        if input.art.is_empty() {
            input.art = self.art_slots();
        }
        self.game.step(&input, DT, SCREEN);
    }

    /// The art slots on screen, laid out only when the challenge panel
    /// changes (and only while there's a workspace to drag in).
    fn art_slots(&mut self) -> Vec<(ArtId, UiRect)> {
        if self.game.challenge_workspace().is_none() {
            return vec![];
        }
        let views = self.game.ui_views(SCREEN);
        let Some(view) = views.challenge.clone() else { return vec![] };
        if let Some((seen, slots)) = &self.art_cache {
            if *seen == view {
                return slots.clone();
            }
        }
        let snap = self.probe.get_or_insert_with(|| UiProbe::new(SCREEN)).show(views);
        let slots: Vec<(ArtId, UiRect)> = snap.arts.iter().map(|&(id, r)| (id, UiRect::new(r.x, r.y, r.w, r.h))).collect();
        self.art_cache = Some((view, slots.clone()));
        slots
    }

    /// One frame with no input.
    pub fn idle(&mut self) {
        self.step(&FrameInput::empty());
    }

    /// Advance N frames with no input.
    pub fn advance(&mut self, n: usize) {
        for _ in 0..n {
            self.idle();
        }
    }

    /// One frame with `key` pressed.
    pub fn press(&mut self, key: KeyCode) {
        self.step(&FrameInput::empty().with_key_pressed(key));
    }

    /// One frame with `key` held down (used for movement).
    pub fn hold(&mut self, key: KeyCode) {
        self.step(&FrameInput::empty().with_key_down(key));
    }

    /// Type a string into whatever text field is active. One frame per char so
    /// behavior matches a real keyboard (the form caps name length on each frame).
    pub fn type_chars(&mut self, s: &str) {
        for c in s.chars() {
            self.step(&FrameInput::empty().with_char(c));
        }
    }

    /// Type on a phone keyboard: the text input over the name box hands the
    /// game its whole text after each keystroke, the way the web build does.
    /// Asserts the box is on screen first: no box, no keyboard.
    pub fn type_on_phone(&mut self, s: &str) {
        let mut text = self.game.text_field(SCREEN).expect("no text box on screen to type in").value;
        for c in s.chars() {
            text.push(c);
            self.step(&FrameInput::empty().with_text_edit(&text));
        }
    }

    /// Press "Go" on the phone keyboard.
    pub fn press_go_on_phone(&mut self) {
        self.step(&FrameInput::empty().with_text_submit());
    }

    /// One frame with a left-click at (x, y).
    pub fn click(&mut self, x: f32, y: f32) {
        self.step(&FrameInput::empty().with_mouse_click(x, y));
    }

    /// Tap a panel button by name, the way a kid's finger would: Bevy lays
    /// the panels out as they stand, the button has to be there and on
    /// screen, and the screen it's on has to be sound (nothing off screen,
    /// overlapping or overflowing). Then the tap lands on its centre.
    pub fn tap(&mut self, action: UiAction) {
        let (x, y) = self.button_center(action);
        self.step(&FrameInput::empty().with_mouse_click(x, y).with_ui_press(action));
    }

    /// Tap a panel button the way the browser can deliver it: the finger
    /// lands one frame, and Bevy's press on the button arrives the next,
    /// on its own. A button has to work either way.
    pub fn tap_split(&mut self, action: UiAction) {
        let (x, y) = self.button_center(action);
        self.step(&FrameInput::empty().with_mouse_click(x, y));
        let mut press = FrameInput::empty().with_mouse_held(x, y).with_ui_press(action);
        press.mouse_clicked = false;
        self.step(&press);
    }

    /// Tap the active challenge's right answer, finger then press a frame
    /// apart (see [`Self::tap_split`]).
    pub fn tap_right_answer_split(&mut self) {
        let idx = self.game.correct_choice_index().expect("tap_right_answer_split: no active challenge");
        self.tap_split(UiAction::Challenge(ui::challenge::ChallengeId::Choice(idx)));
    }

    /// Where a finger would tap `action`'s button on screen right now (the
    /// middle of its visible part). Panics if the screen is broken or the
    /// button isn't there, or is too little on screen to tap.
    pub fn button_center(&mut self, action: UiAction) -> (f32, f32) {
        let views = self.game.ui_views(SCREEN);
        let snap = self.probe.get_or_insert_with(|| UiProbe::new(SCREEN)).show_for(views, action);
        let problems = snap.problems();
        assert!(problems.is_empty(), "tapping {action:?} on a broken screen:\n  {}", problems.join("\n  "));
        let b = snap.button(action).unwrap_or_else(|| {
            panic!("no {action:?} button on screen (buttons: {:?})", snap.buttons.iter().map(|b| b.action).collect::<Vec<_>>())
        });
        let seen = b.visible();
        assert!(seen.w >= 20.0 && seen.h >= 20.0, "{action:?} is too little on screen to tap ({seen:?})");
        seen.center()
    }

    /// Step (with no input) until `pred(&Game)` returns true. Panics if the
    /// predicate is still false after `max_frames`.
    pub fn run_until<F: Fn(&Game) -> bool>(&mut self, pred: F, max_frames: usize) {
        for _ in 0..max_frames {
            if pred(&self.game) { return; }
            self.idle();
        }
        panic!("run_until exceeded {} frames; current state = {:?}", max_frames, self.game.state);
    }

    pub fn wait_until<F: Fn(&Game) -> bool>(&mut self, pred: F) {
        self.run_until(pred, DEFAULT_BUDGET);
    }

    // ─── Story helpers ───────────────────────────────────

    /// From Title: press Key1 to NEW slot 0, fill the form, press Enter to start.
    /// Lands in `Intake` (because Start always routes through intake unless using
    /// the dev-zone code).
    pub fn start_new_game(&mut self, name: &str) {
        assert_eq!(self.game.state, GameState::Title, "start_new_game expects Title");
        self.press(KeyCode::Key1);
        assert_eq!(self.game.state, GameState::NewGame);
        self.type_chars(name);
        self.press(KeyCode::Enter);
        assert_eq!(self.game.state, GameState::Intake);
    }

    /// Skip through new-game form + intake by typing the dev-zone cheat code.
    /// Lands in `Playing` on the dev map with 20 dum_dums and intake marked
    /// completed. Useful for tests that just need a populated game state to
    /// exercise gameplay flows.
    pub fn start_dev_game(&mut self) {
        self.press(KeyCode::Key1);
        assert_eq!(self.game.state, GameState::NewGame);
        self.type_chars("justinbailey");
        self.press(KeyCode::Enter);
        // Dev branch fires an intro dialogue ("Walk around, talk to everyone…")
        // then sits in Dialogue. Advance through it.
        self.wait_until(|g| g.state == GameState::Dialogue);
        self.finish_dialogue();
        self.wait_until(|g| g.state == GameState::Playing);
    }

    /// Press Space until the dialogue box is no longer active. Bounded so a
    /// stuck dialogue doesn't infinite-loop the test.
    pub fn finish_dialogue(&mut self) {
        for _ in 0..200 {
            if !self.game.is_dialogue_active() { return; }
            self.press(KeyCode::Space);
        }
        panic!("dialogue never finished after 200 advances");
    }

    /// Press the number key matching the correct answer, then Space to dismiss
    /// the post-answer celebration. Assumes a challenge is on screen.
    pub fn answer_challenge_correctly(&mut self) {
        let idx = self.game.correct_choice_index()
            .expect("answer_challenge_correctly: no active challenge");
        let key = match idx {
            0 => KeyCode::Key1,
            1 => KeyCode::Key2,
            2 => KeyCode::Key3,
            n => panic!("unexpected correct choice index {}", n),
        };
        self.press(key);
        // The reducer flips phase to Complete this same frame; press Space next
        // frame to skip the 2-second auto-dismiss.
        self.press(KeyCode::Space);
    }

    /// Walk through the entire intake quiz answering every question correctly.
    /// Lands in `Playing`.
    pub fn complete_intake_correctly(&mut self) {
        assert_eq!(self.game.state, GameState::Intake);

        // Advance Sparky's intro dialogue.
        self.finish_dialogue();

        // Intake length is adaptive, so answer questions until it ends (the
        // game leaves Intake for the "all done!" dialogue) rather than a fixed
        // count. Safety-bounded so a stuck intake fails loudly.
        for _ in 0..8 {
            if self.game.state != GameState::Intake {
                break;
            }
            // Either a question is on screen, or we're between questions.
            self.run_until(
                |g| g.correct_choice_index().is_some() || g.state != GameState::Intake,
                DEFAULT_BUDGET,
            );
            if self.game.state != GameState::Intake {
                break;
            }
            self.answer_challenge_correctly();
        }

        // After the last question we land in Dialogue ("all done!"). Advance it.
        self.wait_until(|g| g.state == GameState::Dialogue);
        self.finish_dialogue();
        self.wait_until(|g| g.state == GameState::Playing);
    }

    /// Walk the player to the given tile coordinates via BFS over the map.
    /// Holds the relevant arrow key each frame until the player advances one
    /// tile, then moves to the next step. Panics if there's no path.
    pub fn walk_to(&mut self, target_x: usize, target_y: usize) {
        let start = (self.game.player.tile_x, self.game.player.tile_y);
        if start == (target_x, target_y) { return; }
        let path = bfs(start, (target_x, target_y), &self.game)
            .unwrap_or_else(|| panic!("no path from {:?} to ({},{})", start, target_x, target_y));

        for (nx, ny) in path {
            let dx = nx as i32 - self.game.player.tile_x as i32;
            let dy = ny as i32 - self.game.player.tile_y as i32;
            let key = match (dx, dy) {
                (0, -1) => KeyCode::Up,
                (0, 1)  => KeyCode::Down,
                (-1, 0) => KeyCode::Left,
                (1, 0)  => KeyCode::Right,
                _ => panic!("non-cardinal step in path: ({},{})", dx, dy),
            };
            // ~16 frames at 60fps to cross one tile (TILE_SIZE 48 / MOVE_SPEED 200).
            // Budget 30 frames to be safe; break early once we've arrived.
            let mut arrived = false;
            for _ in 0..30 {
                if self.game.player.tile_x == nx
                    && self.game.player.tile_y == ny
                    && self.game.player_at_rest()
                {
                    arrived = true;
                    break;
                }
                self.hold(key);
            }
            if !arrived {
                panic!("walk_to: failed to reach tile ({},{}) — stuck at ({},{})",
                    nx, ny, self.game.player.tile_x, self.game.player.tile_y);
            }
        }
    }

    /// Walk to a tile adjacent to the given NPC kind, then face them. Combine
    /// with `interact()` to start a conversation.
    pub fn walk_to_npc(&mut self, kind: NpcKind) {
        let (nx, ny) = self.game.npcs.iter()
            .find(|n| n.kind == kind)
            .map(|n| (n.entity.tile_x, n.entity.tile_y))
            .unwrap_or_else(|| panic!("no NPC with kind {:?} on current map ('{}')", kind, self.game.map.id));

        // Pick a walkable adjacent tile.
        let candidates = [
            (nx.wrapping_sub(1), ny),
            (nx + 1, ny),
            (nx, ny.wrapping_sub(1)),
            (nx, ny + 1),
        ];
        let adj = candidates.iter().copied().find(|&(cx, cy)| {
            cx < self.game.map.width
                && cy < self.game.map.height
                && !self.game.map.is_solid(cx, cy)
                && !self.game.npcs.iter().any(|n| n.entity.tile_x == cx && n.entity.tile_y == cy)
        }).unwrap_or_else(|| panic!("no walkable tile adjacent to NPC {:?}", kind));

        self.walk_to(adj.0, adj.1);

        // Face the NPC by holding the arrow key toward them for one frame.
        // The game's movement code only starts a move if the destination is
        // walkable; pressing into an NPC just sets `dir`, which is what we want.
        let dx = nx as i32 - adj.0 as i32;
        let dy = ny as i32 - adj.1 as i32;
        let face_key = match (dx, dy) {
            (0, -1) => KeyCode::Up,
            (0, 1)  => KeyCode::Down,
            (-1, 0) => KeyCode::Left,
            (1, 0)  => KeyCode::Right,
            _ => unreachable!(),
        };
        self.hold(face_key);
    }

    /// Press Space — opens the interaction menu (or the pre-challenge dialogue
    /// for chests). Caller is expected to be standing adjacent to and facing
    /// the target.
    pub fn interact(&mut self) {
        self.press(KeyCode::Space);
    }

    /// In `InteractionMenu`, press the number key matching the option whose
    /// `option_type` equals `opt_type` (typically "talk", "give", "shop").
    pub fn select_option(&mut self, opt_type: &str) {
        assert_eq!(self.game.state, GameState::InteractionMenu,
            "select_option expects InteractionMenu, got {:?}", self.game.state);
        let key_no = self.game.menu_options.iter()
            .find(|o| o.option_type == opt_type)
            .map(|o| o.key)
            .unwrap_or_else(|| panic!("no '{}' option in menu (have: {:?})",
                opt_type,
                self.game.menu_options.iter().map(|o| &o.option_type).collect::<Vec<_>>()));
        let key = match key_no {
            1 => KeyCode::Key1,
            2 => KeyCode::Key2,
            3 => KeyCode::Key3,
            4 => KeyCode::Key4,
            5 => KeyCode::Key5,
            6 => KeyCode::Key6,
            7 => KeyCode::Key7,
            8 => KeyCode::Key8,
            9 => KeyCode::Key9,
            n => panic!("unsupported option key {}", n),
        };
        self.press(key);
    }

    /// Convenience alias matching the user's example wording.
    pub fn answer_correctly(&mut self) {
        self.answer_challenge_correctly();
    }

    // ─── Concrete "Show me" workspace ────────────────────

    /// Press down at `from`, carry to `to`, let go — three frames, like a finger.
    pub fn drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.step(&FrameInput::empty().with_mouse_click(from.0, from.1));
        self.step(&FrameInput::empty().with_mouse_held(to.0, to.1));
        self.step(&FrameInput::empty().with_mouse_release(to.0, to.1));
    }

    /// Tap the active challenge's "Show me" button.
    pub fn press_show_me(&mut self) {
        self.tap(UiAction::Challenge(ui::challenge::ChallengeId::ShowMe));
    }

    /// Where Bevy put the workspace (the challenge panel as it stands).
    pub fn workspace_area(&mut self) -> UiRect {
        self.art_slots().into_iter().find(|(id, _)| *id == ArtId::Workspace)
            .map(|(_, r)| r).expect("the workspace should be laid out")
    }

    fn workspace_layout(&mut self) -> ui::concrete::Layout {
        let area = self.workspace_area();
        let ws = self.game.challenge_workspace().expect("no hands-on workspace open");
        ui::concrete::layout(ws, area)
    }

    /// Where a counter the kid could pick up right now sits.
    pub fn a_grabbable_counter(&mut self) -> (f32, f32) {
        self.workspace_layout().grabbable.first().expect("nothing left to pick up").center
    }

    /// The middle of where counters have to land (frames or basket).
    pub fn drop_target(&mut self) -> (f32, f32) {
        self.workspace_layout().drop_zone.center()
    }

    /// Drag counters to their target, one at a time, until the model is built.
    pub fn build_the_model(&mut self) {
        for _ in 0..40 {
            if self.game.challenge_workspace().map_or(true, |ws| ws.is_built()) {
                return;
            }
            let (from, to) = (self.a_grabbable_counter(), self.drop_target());
            self.drag(from, to);
        }
        panic!("build_the_model: still not built after 40 drags");
    }

    /// From the dev map, go to the control room and use the manipulatives
    /// bench. Lands in a challenge with the workspace open.
    pub fn open_manipulatives_bench(&mut self) {
        if self.game.map.id != "control" {
            self.walk_to(2, 9);
            self.step_through_portal(KeyCode::Left, "control");
        }
        self.walk_to_npc(NpcKind::CtrlManipulatives);
        self.interact();
        self.wait_until(|g| g.state == GameState::Challenge);
    }

    /// Hold a direction key until the player's current map id changes to
    /// `dest_map`. Use when stepping onto a portal tile — `walk_to` panics
    /// in that case because the player lands on the destination map (so the
    /// arrival check against the source coords never fires).
    pub fn step_through_portal(&mut self, dir: KeyCode, dest_map: &str) {
        for _ in 0..60 {
            if self.game.map.id == dest_map {
                return;
            }
            self.hold(dir);
        }
        panic!("never transitioned to map '{}' (still on '{}')", dest_map, self.game.map.id);
    }

    // ─── KenKen helpers ──────────────────────────────────

    /// Place `value` at (row, col) in the active KenKen by clicking the cell
    /// then clicking the matching number picker. Mirrors how a real player
    /// would interact: cell select → value pick. Auto-skips intro if showing.
    pub fn place_kenken_cell(&mut self, row: u8, col: u8, value: u8) {
        self.skip_kenken_intro();
        let (cell_x, cell_y, picker_x, picker_y) = {
            let ak = self.game.active_kenken().expect("place_kenken_cell: no active KenKen");
            let layout = ui::kenken::layout(&ak.session, SCREEN);
            let cell = layout.cells[row as usize][col as usize];
            let picker = &layout.pickers[(value - 1) as usize].rect;
            (
                cell.x + cell.w / 2.0,
                cell.y + cell.h / 2.0,
                picker.x + picker.w / 2.0,
                picker.y + picker.h / 2.0,
            )
        };
        self.click(cell_x, cell_y);
        self.click(picker_x, picker_y);
    }

    /// Click the Hint button on the active KenKen. Auto-skips intro if showing.
    pub fn request_kenken_hint(&mut self) {
        self.skip_kenken_intro();
        let (x, y) = {
            let ak = self.game.active_kenken().expect("request_kenken_hint: no active KenKen");
            let layout = ui::kenken::layout(&ak.session, SCREEN);
            (layout.hint_btn.x + layout.hint_btn.w / 2.0,
             layout.hint_btn.y + layout.hint_btn.h / 2.0)
        };
        self.click(x, y);
    }

    /// If the first-time intro overlay is showing, tap Space until it
    /// finishes. No-op once `kenken_intro_seen` is set on the profile.
    pub fn skip_kenken_intro(&mut self) {
        // Bound the loop — INTRO_STEPS plus slack — so a stuck intro can't
        // hang the test forever.
        for _ in 0..(ui::kenken::INTRO_STEPS as usize + 4) {
            let still_in_intro = self
                .game
                .active_kenken()
                .map(|ak| ak.intro_step.is_some())
                .unwrap_or(false);
            if !still_in_intro {
                return;
            }
            self.press(robot_buddy_game::input::KeyCode::Space);
        }
        panic!("kenken intro never finished after enough advances");
    }

    /// Fill in every empty cell with the puzzle's known solution. After the
    /// final cell, presses Space to dismiss the celebration screen and lands
    /// back in `Playing`. Auto-skips the first-time intro overlay if showing.
    pub fn solve_kenken_correctly(&mut self) {
        self.skip_kenken_intro();

        let fills = {
            let ak = self.game.active_kenken().expect("solve_kenken_correctly: no active KenKen");
            let n = ak.session.puzzle.grid_size as usize;
            let mut fills: Vec<(u8, u8, u8)> = Vec::new();
            for r in 0..n {
                for c in 0..n {
                    if ak.session.grid[r][c].is_none() {
                        fills.push((r as u8, c as u8, ak.session.puzzle.solution[r][c]));
                    }
                }
            }
            fills
        };
        for (r, c, v) in fills {
            self.place_kenken_cell(r, c, v);
        }
        // Dismiss completion screen.
        self.press(KeyCode::Space);
        self.wait_until(|g| g.state == GameState::Playing);
    }

    // ─── Pattern helpers ─────────────────────────────────

    /// Click the choice at `index` in the active pattern puzzle.
    pub fn select_pattern_choice(&mut self, index: usize) {
        let (x, y) = {
            let ap = self.game.active_pattern().expect("select_pattern_choice: no active pattern");
            let layout = ui::patterns::layout(&ap.session, SCREEN);
            let rect = layout.choices.iter().find(|c| c.index == index)
                .expect("select_pattern_choice: choice index out of range").rect;
            (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
        };
        self.click(x, y);
    }

    /// Pick a deliberately wrong choice (no-op if the puzzle has only the
    /// answer, which never happens). Lets tests exercise the bounce-back path.
    pub fn select_wrong_pattern_choice(&mut self) {
        let wrong = {
            let ap = self.game.active_pattern().expect("select_wrong_pattern_choice: no active pattern");
            let correct = ap.session.puzzle.correct_choice();
            (0..ap.session.puzzle.choices.len()).find(|&i| i != correct)
                .expect("pattern must have at least one wrong choice")
        };
        self.select_pattern_choice(wrong);
    }

    /// Solve the active pattern by clicking the correct choice, then dismiss the
    /// celebration and land back in Playing.
    pub fn solve_pattern_correctly(&mut self) {
        let correct = {
            let ap = self.game.active_pattern().expect("solve_pattern_correctly: no active pattern");
            ap.session.puzzle.correct_choice()
        };
        self.select_pattern_choice(correct);
        self.press(KeyCode::Space);
        self.wait_until(|g| g.state == GameState::Playing);
    }

    // ─── Balance helpers ─────────────────────────────────

    /// Click the choice whose value equals `value` in the active balance puzzle.
    pub fn select_balance_value(&mut self, value: i32) {
        let (x, y) = {
            let ab = self.game.active_balance().expect("select_balance_value: no active balance");
            let layout = ui::balance::layout(&ab.session, SCREEN);
            let rect = layout.choices.iter().find(|c| c.value == value)
                .unwrap_or_else(|| panic!("select_balance_value: no choice {value}")).rect;
            (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
        };
        self.click(x, y);
    }

    /// Pick a deliberately wrong value to exercise the tip-and-retry path.
    pub fn select_wrong_balance_value(&mut self) {
        let wrong = {
            let ab = self.game.active_balance().expect("select_wrong_balance_value: no active balance");
            let answer = ab.session.puzzle.correct_answer;
            ab.session.puzzle.choices.iter().copied().find(|&v| v != answer)
                .expect("balance must have a wrong choice")
        };
        self.select_balance_value(wrong);
    }

    /// Solve the active balance by guessing the correct answer, then dismiss the
    /// celebration and land back in Playing.
    pub fn solve_balance_correctly(&mut self) {
        let answer = {
            let ab = self.game.active_balance().expect("solve_balance_correctly: no active balance");
            ab.session.puzzle.correct_answer
        };
        self.select_balance_value(answer);
        self.press(KeyCode::Space);
        self.wait_until(|g| g.state == GameState::Playing);
    }

    // ─── Sudoku helpers ──────────────────────────────────

    /// Place `value` at (row, col) in the active Sudoku by clicking the cell
    /// then the matching picker — same cell-select → value-pick flow as KenKen.
    pub fn place_sudoku_cell(&mut self, row: u8, col: u8, value: u8) {
        let (cell_x, cell_y, picker_x, picker_y) = {
            let asd = self.game.active_sudoku().expect("place_sudoku_cell: no active Sudoku");
            let layout = ui::sudoku::layout(&asd.session, SCREEN);
            let cell = layout.cells[row as usize][col as usize];
            let picker = &layout.pickers[(value - 1) as usize].rect;
            (cell.x + cell.w / 2.0, cell.y + cell.h / 2.0,
             picker.x + picker.w / 2.0, picker.y + picker.h / 2.0)
        };
        self.click(cell_x, cell_y);
        self.click(picker_x, picker_y);
    }

    /// Fill every blank cell with the known solution, then dismiss the
    /// celebration and land back in Playing.
    pub fn solve_sudoku_correctly(&mut self) {
        let fills = {
            let asd = self.game.active_sudoku().expect("solve_sudoku_correctly: no active Sudoku");
            let n = asd.session.puzzle.grid_size as usize;
            let mut fills: Vec<(u8, u8, u8)> = Vec::new();
            for r in 0..n {
                for c in 0..n {
                    if asd.session.grid[r][c].is_none() {
                        fills.push((r as u8, c as u8, asd.session.puzzle.solution[r][c]));
                    }
                }
            }
            fills
        };
        for (r, c, v) in fills {
            self.place_sudoku_cell(r, c, v);
        }
        self.press(KeyCode::Space);
        self.wait_until(|g| g.state == GameState::Playing);
    }

    // ─── Shop helpers ────────────────────────────────────

    /// Tap the catalog row for the item with `item_id` in the open shop.
    pub fn select_shop_item(&mut self, item_id: &str) {
        let idx = {
            let ash = self.game.active_shop().expect("select_shop_item: shop not open");
            ash.catalog.iter().position(|i| i.id == item_id)
                .unwrap_or_else(|| panic!("no shop item {item_id}"))
        };
        self.tap(UiAction::Shop(ui::shop::ShopId::Item(idx)));
    }

    /// Tap the answer tile with value `value` during a purchase subtraction.
    pub fn answer_shop_math(&mut self, value: u32) {
        let i = {
            let model = self.game.shop_model().expect("answer_shop_math: shop not open");
            let choices = model.view.choices();
            assert!(!choices.is_empty(), "answer_shop_math: no sum on the counter");
            choices.iter().position(|&c| c == value).unwrap_or_else(|| panic!("no answer tile {value}"))
        };
        self.tap(UiAction::Shop(ui::shop::ShopId::Answer(i)));
    }

    /// Buy `item_id` end-to-end: select it, then tap the correct remainder.
    pub fn buy_shop_item(&mut self, item_id: &str) {
        self.select_shop_item(item_id);
        let answer = {
            let ash = self.game.active_shop().expect("buy_shop_item: shop not open");
            ash.answer
        };
        self.answer_shop_math(answer);
    }

    /// Tap the shop's "Done" button (twice if the colour picker is up —
    /// the first Done backs out of the swatches) and return to Playing.
    pub fn close_shop(&mut self) {
        for _ in 0..2 {
            if self.game.active_shop().is_none() { break }
            self.tap(UiAction::Shop(ui::shop::ShopId::Done));
        }
        self.wait_until(|g| g.state == GameState::Playing);
    }

    /// Tap the swatch for outfit colour `color` in the shop's colour picker.
    pub fn pick_shop_color(&mut self, color: &str) {
        assert!(self.game.active_shop().is_some(), "pick_shop_color: shop not open");
        self.tap(UiAction::Shop(ui::shop::ShopId::Swatch(outfit_color_index(color))));
    }

    // ─── Shelly's Pearl Hop helpers ──────────────────────

    /// Walk up to Shelly on this map and talk to her. Pearl Hop opens (her
    /// first-time show-off may be playing — see `skip_shelly_demo`).
    // ─── Sockbot's Sock Shop ───────────────────────────

    /// Walk up to Sockbot and talk: that opens the Sock Shop.
    pub fn open_sock_shop(&mut self) {
        self.walk_to_npc(NpcKind::SockBot);
        self.interact();
        if self.game.state == GameState::InteractionMenu {
            self.select_option("talk");
        }
        assert_eq!(self.game.state, GameState::SockShop, "talking to Sockbot should open the Sock Shop");
    }

    pub fn sock_order(&self) -> robot_buddy_domain::logic::socks::SockRound {
        self.game.active_socks().expect("the Sock Shop is open").session.round.clone()
    }

    /// Tap the drawer's buttons, as a kid would, until `pairs` are out (the
    /// biggest step first), then hand the order over and let it play out.
    pub fn give_pairs(&mut self, pairs: u16) {
        use robot_buddy_game::ui::socks::SockId;
        use robot_buddy_game::ui::UiAction;
        let steps = self.sock_order().steps().to_vec();
        loop {
            let have = self.game.active_socks().unwrap().session.pairs;
            if have == pairs { break; }
            let gap = have.abs_diff(pairs);
            let n = *steps.iter().rev().find(|&&n| n <= gap).unwrap_or(&1);
            self.tap(UiAction::Socks(if have < pairs { SockId::More(n) } else { SockId::Fewer(n) }));
        }
        self.tap(UiAction::Socks(SockId::Send));
        self.wait_for_sockbot();
    }

    /// Hand over exactly what the order needs.
    pub fn give_the_right_pairs(&mut self) {
        let need = self.sock_order().pairs_needed();
        self.give_pairs(need);
    }

    /// Let the socks fly and the reaction play, until the kid can choose
    /// again or the dance is done.
    pub fn wait_for_sockbot(&mut self) {
        use robot_buddy_domain::logic::socks::SockPhase;
        self.run_until(
            |g| g.active_socks().is_some_and(|a| a.session.phase == SockPhase::Choosing || a.session.win_done()),
            900,
        );
    }

    // ─── The wedding dance ─────────────────────────────

    /// Walk up to someone at the wedding and talk: that starts the dance.
    pub fn open_wedding_dance(&mut self, who: NpcKind) {
        self.walk_to_npc(who);
        self.interact();
        if self.game.state == GameState::InteractionMenu {
            self.select_option("talk");
        }
        assert_eq!(self.game.state, GameState::WeddingDance, "talking to {who:?} should start the dance");
    }

    pub fn dance_round(&self) -> robot_buddy_domain::logic::dance::DanceRound {
        self.game.active_dance().expect("the dance is on").session.round.clone()
    }

    /// Tap the step buttons, as a kid would, until `steps` are picked (the
    /// biggest button first), then tap Dance and let it play out.
    pub fn dance_steps(&mut self, steps: u16) {
        use robot_buddy_game::ui::dance::DanceId;
        use robot_buddy_game::ui::UiAction;
        let sizes = self.dance_round().step_sizes().to_vec();
        loop {
            let have = self.game.active_dance().unwrap().session.steps;
            if have == steps { break; }
            let gap = have.abs_diff(steps);
            let n = *sizes.iter().rev().find(|&&n| n <= gap).unwrap_or(&1);
            self.tap(UiAction::Dance(if have < steps { DanceId::More(n) } else { DanceId::Fewer(n) }));
        }
        self.tap(UiAction::Dance(DanceId::Go));
        self.wait_for_dance();
    }

    /// Dance exactly the steps to your partner from where you stand.
    pub fn dance_to_partner(&mut self) {
        let s = &self.game.active_dance().unwrap().session;
        let need = s.round.steps_from(s.at);
        self.dance_steps(need);
    }

    /// Let the dance play out, until the kid can pick again or has landed.
    pub fn wait_for_dance(&mut self) {
        use robot_buddy_domain::logic::dance::DancePhase;
        self.run_until(
            |g| g.active_dance().is_some_and(|a| matches!(a.session.phase, DancePhase::Choosing | DancePhase::Won)),
            900,
        );
    }

    /// Let the toffees fly until Boombox calls the next dance.
    pub fn wait_for_next_dance(&mut self) {
        use robot_buddy_domain::logic::dance::DancePhase;
        self.run_until(|g| g.active_dance().is_some_and(|a| a.session.phase == DancePhase::Choosing), 900);
    }

    pub fn open_pearl_hop(&mut self) {
        self.walk_to_npc(NpcKind::Clam);
        self.interact();
        if self.game.state == GameState::InteractionMenu {
            self.select_option("talk");
        }
        assert_eq!(self.game.state, GameState::PearlHop, "talking to Shelly should open Pearl Hop");
    }

    /// Tap through Shelly's first-time show-off, if it's playing.
    pub fn skip_shelly_demo(&mut self) {
        if self.game.active_pearl_hop().is_some_and(|a| a.demo.is_some()) {
            let (x, y) = self.game.pearl_hop_layout(SCREEN).unwrap().scene.home();
            self.click(x, y);
        }
        assert!(self.game.active_pearl_hop().is_some_and(|a| a.demo.is_none()), "the demo should be over");
    }

    /// The round on the rock right now.
    pub fn pearl_hop_round(&self) -> robot_buddy_domain::logic::pearl_hop::HopRound {
        self.game.active_pearl_hop().expect("Pearl Hop isn't open").session.round.clone()
    }

    /// A pull that lands Shelly on the pearl.
    pub fn winning_aim(&self) -> u16 {
        self.pearl_hop_round().winning_aims()[0]
    }

    /// A pull that misses: sails past the pearl if `past`, else comes up short.
    pub fn missing_aim(&self, past: bool) -> u16 {
        use robot_buddy_domain::logic::pearl_hop::Landing;
        let r = self.pearl_hop_round();
        let want = if past { Landing::Past } else { Landing::Short };
        (r.min_aim..=r.max_aim)
            .find(|&a| r.resolve(a).landing == want)
            .unwrap_or_else(|| panic!("no {want:?} aim in {r:?}"))
    }

    /// Toss Shelly the way a kid does: press on her, drag back to the pull
    /// for `aim`, let go. Then watch the toss play out — she's on the pearl,
    /// or back on her rock after a miss.
    pub fn toss_shelly(&mut self, aim: u16) {
        let l = self.game.pearl_hop_layout(SCREEN).expect("toss_shelly: Pearl Hop isn't open");
        let (hx, hy) = l.scene.home();
        let (tx, ty) = l.scene.drag_point_for(aim);
        self.step(&FrameInput::empty().with_mouse_click(hx, hy));
        for i in 1..=6 {
            let u = i as f32 / 6.0;
            self.step(&FrameInput::empty().with_mouse_held(hx + (tx - hx) * u, hy + (ty - hy) * u));
        }
        self.step(&FrameInput::empty().with_mouse_release(tx, ty));
        self.wait_for_shelly();
    }

    /// Toss Shelly from the keyboard: arrows to the aim, Space to let go.
    pub fn toss_shelly_with_keys(&mut self, aim: u16) {
        for _ in 0..400 {
            let now = self.game.active_pearl_hop().expect("Pearl Hop isn't open").session.aim;
            match now.cmp(&aim) {
                std::cmp::Ordering::Less => self.press(KeyCode::Right),
                std::cmp::Ordering::Greater => self.press(KeyCode::Left),
                std::cmp::Ordering::Equal => break,
            }
        }
        self.press(KeyCode::Space);
        self.wait_for_shelly();
    }

    /// Let the toss play out: the win's celebration is over (Again! is up),
    /// or after a miss she's back on her rock ready to go again.
    pub fn wait_for_shelly(&mut self) {
        use robot_buddy_domain::logic::pearl_hop::HopPhase;
        self.run_until(
            |g| g.active_pearl_hop().is_none_or(|a| a.session.phase == HopPhase::Aiming || a.session.win_done()),
            1500,
        );
    }

    /// Toss Shelly the way a native Linux touchscreen can: it reports a
    /// press, then no motion and no release while the finger is down. Press
    /// Shelly to pick her up, then tap the stone she should land on.
    pub fn toss_shelly_by_taps(&mut self, aim: u16) {
        let l = self.game.pearl_hop_layout(SCREEN).expect("toss_shelly_by_taps: Pearl Hop isn't open");
        let (hx, hy) = l.scene.home();
        let target = l.scene.tap_point_for(aim);
        self.step(&FrameInput::empty().with_mouse_click(hx, hy));
        for _ in 0..5 {
            // Held, no motion, no release: still at the press point.
            self.step(&FrameInput::empty().with_mouse_held(hx, hy));
        }
        self.step(&FrameInput::empty().with_mouse_click(target.0, target.1));
        for _ in 0..3 {
            self.step(&FrameInput::empty().with_mouse_held(target.0, target.1));
        }
        self.wait_for_shelly();
    }

    /// Tap Pearl Hop's Leave button.
    pub fn leave_pearl_hop_by_tap(&mut self) {
        assert!(self.game.active_pearl_hop().is_some(), "Pearl Hop isn't open");
        self.tap(UiAction::PearlHop(ui::pearl_hop::HopId::Leave));
    }

    /// Tap "Again!" after a win.
    pub fn pearl_hop_again(&mut self) {
        assert!(self.game.active_pearl_hop().is_some(), "Pearl Hop isn't open");
        self.tap(UiAction::PearlHop(ui::pearl_hop::HopId::Again));
    }

    /// Stand the player on a tile outright (for setting up on a far-off map).
    pub fn warp_to(&mut self, col: usize, row: usize) {
        self.game.player.tile_x = col;
        self.game.player.tile_y = row;
        self.game.player.x = col as f32 * 48.0;
        self.game.player.y = row as f32 * 48.0;
        self.game.player.target_x = self.game.player.x;
        self.game.player.target_y = self.game.player.y;
        self.game.player.moving = false;
        self.idle();
    }

    // ─── Descent helpers ─────────────────────────────────

    /// Tap one kick button in the open descent. `down` sinks, else rises.
    pub fn kick(&mut self, n: u8, down: bool) {
        assert!(self.game.active_descent().is_some(), "kick: not diving");
        use ui::descent::DescentId;
        self.tap(UiAction::Descent(if down { DescentId::Sink(n) } else { DescentId::Rise(n) }));
    }

    /// Play the shaft's shortest route by tapping the real kick buttons, then
    /// dismiss the landing beat. Leaves the game wherever the door led.
    pub fn dive_to_the_door(&mut self) {
        use robot_buddy_domain::logic::descent::DiveAction;
        let route = {
            let ad = self.game.active_descent().expect("dive_to_the_door: not diving");
            ad.session.puzzle.best_route().expect("the shaft should be divable")
        };
        for action in route {
            match action {
                DiveAction::Sink { n } => self.kick(n, true),
                DiveAction::Rise { n } => self.kick(n, false),
            }
        }
        // Landing holds a short beat; a tap skips it.
        for _ in 0..30 {
            if self.game.active_descent().is_none() { return; }
            self.press(KeyCode::Space);
        }
        panic!("the descent never resolved after landing on the door");
    }

    // ─── Buddy helpers ───────────────────────────────────

    /// Make `kind` (from `home_map`'s roster) the buddy following the player,
    /// standing on an open tile beside them. Sparky waits at home, as he does
    /// whenever someone else is tagging along.
    pub fn bring_buddy(&mut self, kind: NpcKind, home_map: &'static str) {
        let mut buddy = robot_buddy_game::npc::npcs_for_map(home_map).into_iter()
            .find(|n| n.kind == kind)
            .unwrap_or_else(|| panic!("no {kind:?} in the {home_map} roster"));
        let (px, py) = (self.game.player.tile_x, self.game.player.tile_y);
        let (bx, by) = [(px + 1, py), (px.wrapping_sub(1), py), (px, py + 1), (px, py.wrapping_sub(1))]
            .into_iter()
            .find(|&(x, y)| !self.game.map.is_solid(x, y)
                && !self.game.npcs.iter().any(|n| (n.entity.tile_x, n.entity.tile_y) == (x, y)))
            .expect("no open tile beside the player for the buddy");
        buddy.entity.tile_x = bx;
        buddy.entity.tile_y = by;
        buddy.entity.x = bx as f32 * 48.0;
        buddy.entity.y = by as f32 * 48.0;
        buddy.entity.target_x = buddy.entity.x;
        buddy.entity.target_y = buddy.entity.y;
        buddy.start_following();
        self.game.companion = Some(buddy);
        self.game.sparky_parked = true;
    }

    /// Turn to the buddy following us and talk to them. They're always right
    /// beside the player after a warp, so no walking is needed.
    pub fn talk_to_buddy(&mut self) {
        let (bx, by) = {
            let c = self.game.companion.as_ref().expect("talk_to_buddy: nobody's following");
            (c.entity.tile_x, c.entity.tile_y)
        };
        let dx = bx as i32 - self.game.player.tile_x as i32;
        let dy = by as i32 - self.game.player.tile_y as i32;
        let key = match (dx, dy) {
            (0, -1) => KeyCode::Up,
            (0, 1)  => KeyCode::Down,
            (-1, 0) => KeyCode::Left,
            (1, 0)  => KeyCode::Right,
            _ => panic!("the buddy isn't beside the player (offset {dx},{dy})"),
        };
        self.hold(key);
        self.interact();
    }

    /// Ask the buddy for a dive and play it cleanly to the bottom.
    pub fn dive_with_buddy(&mut self) {
        self.talk_to_buddy();
        self.select_option("dive");
        assert_eq!(self.game.state, GameState::Descent, "asking the buddy for a dive opens the descent");
        self.dive_to_the_door();
    }

    /// Walk onto the map's rising bubble column and ride it up to `dest_map`.
    pub fn rise_to(&mut self, dest_map: &str) {
        use robot_buddy_game::tilemap::Tile;
        let map = &self.game.map;
        let (rx, ry) = (0..map.height)
            .flat_map(|y| (0..map.width).map(move |x| (x, y)))
            .find(|&(x, y)| map.tiles[y][x] == Tile::RiseSpot)
            .unwrap_or_else(|| panic!("no bubble column on '{}'", map.id));
        // Walk to the tile above the column, then step down into it.
        self.walk_to(rx, ry - 1);
        self.step_through_portal(KeyCode::Down, dest_map);
    }

    // ─── Give-Swag helpers ───────────────────────────────

    /// Tap the row for `item_id` in the open "Give Swag" picker, handing it
    /// to whoever the kid is talking to.
    pub fn give_swag(&mut self, item_id: &str) {
        let idx = {
            let asw = self.game.active_swag().expect("give_swag: picker not open");
            asw.items.iter().position(|i| i.id == item_id)
                .unwrap_or_else(|| panic!("the kid isn't wearing {item_id} (has: {:?})",
                    asw.items.iter().map(|i| &i.id).collect::<Vec<_>>()))
        };
        self.tap(UiAction::Swag(ui::swag::SwagId::Item(idx)));
    }

    /// Tap the swag picker's "Done" button (twice if a buddy's colour
    /// swatches are up) and return to Playing.
    pub fn close_swag(&mut self) {
        for _ in 0..2 {
            if self.game.active_swag().is_none() { break }
            self.tap(UiAction::Swag(ui::swag::SwagId::Done));
        }
        self.wait_until(|g| g.state == GameState::Playing);
    }

    /// Tap the swatch for outfit colour `color` in the swag panel's colour
    /// picker (up after handing over Color Change, or from "New color?").
    pub fn pick_swag_color(&mut self, color: &str) {
        assert!(self.game.active_swag().is_some(), "pick_swag_color: panel not open");
        self.tap(UiAction::Swag(ui::swag::SwagId::Swatch(outfit_color_index(color))));
    }

    /// Put the kid on another map outright, with its roster, standing on
    /// (`col`, `row`) — for stories that move between far-apart places.
    pub fn visit_map(&mut self, map_id: &'static str, col: usize, row: usize) {
        self.game.map = robot_buddy_game::tilemap::Map::by_id(map_id);
        self.game.npcs = robot_buddy_game::npc::npcs_for_map(map_id);
        self.game.npcs_offstage.clear();
        self.warp_to(col, row);
    }

    // ─── Settings / parent overlay helpers ──────────────

    /// Open the settings overlay (the in-game gear; T key).
    pub fn open_settings(&mut self) {
        self.press(KeyCode::T);
    }

    /// Click the center of map tile `(col, row)` — inverts the camera transform
    /// (`screen = world - camera`) so it lands on that tile for click-to-walk.
    pub fn click_tile(&mut self, col: usize, row: usize) {
        const TILE: f32 = 48.0;
        let sx = (col as f32 + 0.5) * TILE - self.game.camera.x;
        let sy = (row as f32 + 0.5) * TILE - self.game.camera.y;
        self.click(sx, sy);
    }

    /// Tap the "Parent options" reveal row in the open settings overlay.
    pub fn click_parent_options(&mut self) {
        self.tap(UiAction::Settings(ui::settings_overlay::SettingsId::Parent));
    }

    /// Open the parent overlay (P, works mid-minigame) and tap "Back to
    /// title screen".
    pub fn parent_back_to_title(&mut self) {
        self.press(KeyCode::P);
        self.tap(UiAction::Settings(ui::settings_overlay::SettingsId::BackToTitle));
        assert_eq!(self.game.state, GameState::Title);
    }

    /// Tap a feature toggle in the (revealed) parent section.
    pub fn toggle_feature_in_settings(&mut self, feature: ui::settings_overlay::Feature) {
        self.tap(UiAction::Settings(ui::settings_overlay::SettingsId::Feature(feature)));
    }

    /// Tap an arcade-pace button in the open parent panel.
    pub fn set_arcade_pace(&mut self, pace: robot_buddy_domain::types::GamePace) {
        self.tap(UiAction::Settings(ui::settings_overlay::SettingsId::Pace(pace)));
    }

    // ─── Quest helpers ───────────────────────────────────

    /// Play the active quest to completion: tap Continue through narrative /
    /// travel / reward beats, and answer each embedded MathPuzzle correctly
    /// (picking the answer's tile by number key). Lands back in Playing.
    pub fn play_quest(&mut self) {
        use robot_buddy_domain::quest::QuestStep;
        for _ in 0..80 {
            // Number-key index to press: the answer tile for a MathPuzzle, or
            // the first option for a Choice. `None` = a Continue beat (Space).
            let key_idx = {
                let Some(aq) = self.game.active_quest() else { break };
                match aq.session.current_step() {
                    Some(QuestStep::MathPuzzle { .. }) => {
                        let p = aq.puzzle.as_ref().expect("puzzle step must have generated choices");
                        Some(p.choices.iter().position(|&c| c == p.answer)
                            .expect("answer must be among the choices"))
                    }
                    Some(QuestStep::Choice { .. }) => Some(0), // pick the first option
                    Some(_) => None,                            // narrative / travel / reward
                    None => break,
                }
            };
            match key_idx {
                Some(0) => self.press(KeyCode::Key1),
                Some(1) => self.press(KeyCode::Key2),
                Some(2) => self.press(KeyCode::Key3),
                Some(3) => self.press(KeyCode::Key4),
                Some(_) => panic!("unexpected tile index"),
                None => self.press(KeyCode::Space),
            }
        }
        self.wait_until(|g| g.state == GameState::Playing);
    }

    // ─── Event-log access ────────────────────────────────

    /// Snapshot the event log length. Capture before an action, then read
    /// the events that action produced via `events_since(mark)`.
    pub fn mark(&self) -> usize {
        self.game.event_mark()
    }

    /// Events emitted since the given mark.
    pub fn events_since(&self, mark: usize) -> &[GameEvent] {
        self.game.events_since(mark)
    }
}

// ─── BFS pathfinding over the map grid ──────────────────

fn bfs(
    start: (usize, usize),
    goal: (usize, usize),
    game: &Game,
) -> Option<Vec<(usize, usize)>> {
    use std::collections::{HashMap, VecDeque};

    let mut q: VecDeque<(usize, usize)> = VecDeque::new();
    let mut prev: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    q.push_back(start);
    prev.insert(start, start);

    while let Some(p) = q.pop_front() {
        if p == goal {
            let mut path = Vec::new();
            let mut cur = goal;
            while cur != start {
                path.push(cur);
                cur = prev[&cur];
            }
            path.reverse();
            return Some(path);
        }
        let (px, py) = p;
        let cands = [
            (px as i32, py as i32 - 1),
            (px as i32, py as i32 + 1),
            (px as i32 - 1, py as i32),
            (px as i32 + 1, py as i32),
        ];
        for (nx, ny) in cands {
            if nx < 0 || ny < 0 { continue; }
            let np = (nx as usize, ny as usize);
            if np.0 >= game.map.width || np.1 >= game.map.height { continue; }
            if prev.contains_key(&np) { continue; }
            // Block solid tiles and NPCs. Sparky is mobile and can be pushed past;
            // we don't model him here.
            if game.map.is_solid(np.0, np.1) { continue; }
            if game.npcs.iter().any(|n| n.entity.tile_x == np.0 && n.entity.tile_y == np.1) { continue; }
            prev.insert(np, p);
            q.push_back(np);
        }
    }
    None
}

/// Index of outfit colour `color` in the palette (panics on an unknown id).
pub fn outfit_color_index(color: &str) -> usize {
    robot_buddy_game::sprites::player::OUTFIT_COLORS.iter().position(|(id, _)| *id == color)
        .unwrap_or_else(|| panic!("no outfit colour {color}"))
}
