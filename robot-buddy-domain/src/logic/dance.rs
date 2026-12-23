//! The wedding dance in Robot Land: Sprocket and Rivet are getting married,
//! Boombox's band is playing, and everybody dances. Pure logic, no
//! rendering, no sound.
//!
//! The dance floor is a row of numbered tiles. You stand on one, your next
//! dance partner waits on another, and Boombox calls "Dance to Sparky!". The
//! kid says how many steps it'll take and taps Dance, and the hero dances it
//! out one step at a time. How far apart two tiles are IS the maths:
//!
//! | stage   | the floor                                  | the maths                          |
//! |---------|--------------------------------------------|------------------------------------|
//! | `Count` | tiles 0–10, every tile numbered, start on 0 | counting to N                      |
//! | `Gap`   | tiles 0–20, every tile numbered, start anywhere | counting on and back: the gap  |
//! | `Leap`  | tiles 0–100, only the tens numbered        | the gap with tens and ones         |
//! | `Jumps` | every move is a jump of 2–9 tiles          | how many jumps: dividing           |
//!
//! Nothing here can fail. Stop short and your partner reaches out ("a little
//! further!"); twirl past and you're on the far side of them. Either way you
//! stay where you landed and dance again from there, and the gap from there
//! is a new, smaller sum. Tries are unlimited and untimed; `tries` only
//! exists so the adaptive system can read the attempt.
//!
//! Landing on your partner is the win: the guests throw toffees and the kid
//! catches one. The game owns the toffees; this module only says "landed".
//!
//! Public surface mirrors the other logic modules:
//!   - `generate_round(band, &mut impl Rng)` → a round solvable by construction
//!   - `DanceSession::new(round)` → fresh session
//!   - `dance_reducer(session, action)` → new session

use rand::Rng;
use serde::{Deserialize, Serialize};

/// Seconds for one dance step: an eighth note at 120 bpm, so a short dance
/// can step in time with the band's music.
pub const STEP_SECS: f32 = 0.25;
/// A long dance (thirty-odd steps at the Leap stage) speeds up rather than
/// dragging past this.
pub const MAX_DANCE_SECS: f32 = 6.0;
/// After landing off your partner: a reach, or a wobble. Then the kid picks
/// again, from where they landed.
pub const REACT_SECS: f32 = 1.8;
/// The win: a twirl with your partner and a shower of toffees.
pub const WIN_SECS: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DanceStage {
    /// Start on 0, partner up to 10 tiles along, every tile numbered.
    Count,
    /// Start anywhere on a 0–20 floor; partner ahead or behind.
    Gap,
    /// A 0–100 floor with only the tens numbered; steps come in ones and tens.
    Leap,
    /// Every move is a jump of the same size; how many jumps?
    Jumps,
}

impl DanceStage {
    /// Which stage a learner at `band` dances.
    pub fn for_band(band: u8) -> DanceStage {
        match band {
            0 | 1 => DanceStage::Count,
            2 | 3 => DanceStage::Gap,
            4 | 5 => DanceStage::Leap,
            _ => DanceStage::Jumps,
        }
    }
}

/// Who you dance to next. The game draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Partner {
    /// Your robot buddy.
    Sparky,
    /// The bride, in her veil.
    Sprocket,
    /// The groom, in his top hat.
    Rivet,
    /// Grandpa Gearbox, squeaking along.
    Gearbox,
}

impl Partner {
    pub const ALL: [Partner; 4] = [Partner::Sparky, Partner::Sprocket, Partner::Rivet, Partner::Gearbox];

    pub fn name(self) -> &'static str {
        match self {
            Partner::Sparky => "Sparky",
            Partner::Sprocket => "Sprocket",
            Partner::Rivet => "Rivet",
            Partner::Gearbox => "Grandpa Gearbox",
        }
    }
}

/// One dance's worth of puzzle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DanceRound {
    pub stage: DanceStage,
    pub partner: Partner,
    /// The tile the hero starts on.
    pub start: u16,
    /// The tile the partner waits on.
    pub target: u16,
    /// The last tile of the floor (the first is 0).
    pub floor: u16,
    /// Tiles per step: 1, except at the Jumps stage.
    pub jump: u16,
    /// The most steps the kid can pick. The band's, not the round's, so it
    /// never hints at the answer.
    pub max_steps: u16,
}

impl DanceRound {
    /// The steps from `at` to the partner. Exact by construction: every
    /// reachable tile is a whole number of jumps from the partner.
    pub fn steps_from(&self, at: u16) -> u16 {
        at.abs_diff(self.target) / self.jump.max(1)
    }

    /// Steps from the start: the round's answer.
    pub fn steps_needed(&self) -> u16 {
        self.steps_from(self.start)
    }

    /// Where `steps` steps from `at` lands, dancing toward the partner. The
    /// floor's ends stop you (they're multiples of the jump, so you stay on
    /// the partner's grid).
    pub fn land(&self, at: u16, steps: u16) -> u16 {
        let dist = steps as i32 * self.jump.max(1) as i32;
        let to = if self.target >= at { at as i32 + dist } else { at as i32 - dist };
        to.clamp(0, self.floor as i32) as u16
    }

    /// Is this tile's number painted on the floor? Every tile while the
    /// numbers are small; the tens on the big floor; at the Jumps stage
    /// just the start, so the kid works out the partner's jumps rather than
    /// counting painted marks.
    pub fn numbered(&self, tile: u16) -> bool {
        match self.stage {
            DanceStage::Count | DanceStage::Gap => true,
            DanceStage::Leap => tile % 10 == 0,
            DanceStage::Jumps => tile == 0,
        }
    }

    /// The step buttons: ones always, tens on the big floor.
    pub fn step_sizes(&self) -> &'static [u16] {
        if self.stage == DanceStage::Leap { &[1, 10] } else { &[1] }
    }

    /// How a dance of `steps` from `at` ends.
    pub fn landing(&self, at: u16, steps: u16) -> Landing {
        let to = self.land(at, steps);
        if to == self.target {
            return Landing::OnPartner;
        }
        // Still on your side of the partner: short. Otherwise you went past.
        let short = (at < self.target && to < self.target) || (at > self.target && to > self.target);
        if short {
            Landing::Short { steps: self.steps_from(to) }
        } else {
            Landing::Past { steps: self.steps_from(to) }
        }
    }
}

/// How a dance ended, decided the moment it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Landing {
    /// Right on your partner.
    OnPartner,
    /// Stopped `steps` steps before them.
    Short { steps: u16 },
    /// Twirled `steps` steps past them.
    Past { steps: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DancePhase {
    /// Picking how many steps.
    Choosing,
    /// Dancing them out, one at a time.
    Dancing,
    /// Landed off the partner: a reach or a wobble, then back to Choosing
    /// from the new tile. Never an ending.
    Reacting,
    /// Landed on the partner. The round is over until it's reset.
    Won,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DanceSession {
    pub round: DanceRound,
    /// The tile the hero stands on (the one a dance in progress set off from).
    pub at: u16,
    /// The steps picked.
    pub steps: u16,
    pub phase: DancePhase,
    /// Dances danced this round.
    pub tries: u8,
    /// How the dance in progress (or just danced) ends.
    pub landing: Option<Landing>,
    /// Seconds into the current phase. Animation only.
    pub clock: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DanceAction {
    /// Pick more (or, negative, fewer) steps. Clamped to `max_steps`;
    /// ignored unless choosing.
    Add { n: i32 },
    /// Dance the steps picked. Ignored unless choosing, or with none picked.
    Dance,
    /// Let `dt` seconds pass.
    Tick { dt: f32 },
    /// Back to a fresh start on the same round.
    Reset,
}

impl DanceSession {
    pub fn new(round: DanceRound) -> Self {
        DanceSession { at: round.start, round, steps: 0, phase: DancePhase::Choosing, tries: 0, landing: None, clock: 0.0 }
    }

    /// Seconds each step of the dance in progress takes.
    pub fn step_secs(&self) -> f32 {
        STEP_SECS.min(MAX_DANCE_SECS / self.steps.max(1) as f32)
    }

    /// Steps taken so far of the dance in progress (all of them once it's
    /// over; none while choosing).
    pub fn steps_taken(&self) -> u16 {
        match self.phase {
            DancePhase::Choosing => 0,
            DancePhase::Dancing => ((self.clock / self.step_secs()).floor() as u16).min(self.steps),
            DancePhase::Reacting | DancePhase::Won => self.steps,
        }
    }

    /// Where the hero is right now, in tiles, with the fraction of the step
    /// in progress: smooth enough to draw from.
    pub fn position(&self) -> f32 {
        let r = &self.round;
        match self.phase {
            DancePhase::Choosing => self.at as f32,
            DancePhase::Reacting | DancePhase::Won => r.land(self.at, self.steps) as f32,
            DancePhase::Dancing => {
                let per = self.step_secs();
                let done = self.steps_taken();
                let from = r.land(self.at, done) as f32;
                if done >= self.steps {
                    return from;
                }
                let next = r.land(self.at, done + 1) as f32;
                let t = ((self.clock - done as f32 * per) / per).clamp(0.0, 1.0);
                from + (next - from) * t
            }
        }
    }

    /// The win's celebration is over: on to the next dance.
    pub fn win_done(&self) -> bool {
        self.phase == DancePhase::Won && self.clock >= WIN_SECS
    }

    /// Landed on the partner on the first dance.
    pub fn was_clean(&self) -> bool {
        self.phase == DancePhase::Won && self.tries == 1
    }
}

pub fn dance_reducer(state: DanceSession, action: DanceAction) -> DanceSession {
    let mut s = state;
    match action {
        DanceAction::Add { n } => {
            if s.phase == DancePhase::Choosing {
                s.steps = (s.steps as i32 + n).clamp(0, s.round.max_steps as i32) as u16;
            }
        }
        DanceAction::Dance => {
            if s.phase == DancePhase::Choosing && s.steps > 0 {
                s.landing = Some(s.round.landing(s.at, s.steps));
                s.tries = s.tries.saturating_add(1);
                s.phase = DancePhase::Dancing;
                s.clock = 0.0;
            }
        }
        DanceAction::Tick { dt } => {
            // A negative or NaN dt is nonsense; treat it as no time passing.
            let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
            s.clock += dt;
            match s.phase {
                DancePhase::Dancing if s.clock >= s.step_secs() * s.steps as f32 => {
                    s.phase = if s.landing == Some(Landing::OnPartner) { DancePhase::Won } else { DancePhase::Reacting };
                    s.clock = 0.0;
                }
                DancePhase::Reacting if s.clock >= REACT_SECS => {
                    // You stay where you landed; the next dance starts there.
                    s.at = s.round.land(s.at, s.steps);
                    s.steps = 0;
                    s.phase = DancePhase::Choosing;
                    s.clock = 0.0;
                }
                _ => {}
            }
        }
        DanceAction::Reset => {
            s = DanceSession::new(s.round);
        }
    }
    s
}

/// A fresh dance for a learner at `band`, partner picked at random.
pub fn generate_round(band: u8, rng: &mut impl Rng) -> DanceRound {
    let partner = Partner::ALL[rng.gen_range(0..Partner::ALL.len())];
    let stage = DanceStage::for_band(band);
    match stage {
        DanceStage::Count => {
            // From 0, a short way along: up to 5 at first, then up to 10.
            let target = if band == 0 { rng.gen_range(2..=5) } else { rng.gen_range(3..=10) };
            DanceRound { stage, partner, start: 0, target, floor: 10, jump: 1, max_steps: 10 }
        }
        DanceStage::Gap => {
            // Band 2 always dances forward; band 3 sometimes back too.
            let gap = if band == 2 { rng.gen_range(2..=8) } else { rng.gen_range(2..=12) };
            let back = band >= 3 && rng.gen_bool(0.4);
            let (start, target) = if back {
                let start = rng.gen_range(gap..=20);
                (start, start - gap)
            } else {
                let start = rng.gen_range(0..=20 - gap);
                (start, start + gap)
            };
            DanceRound { stage, partner, start, target, floor: 20, jump: 1, max_steps: 20 }
        }
        DanceStage::Leap => {
            // Band 4 starts on a ten; band 5 starts anywhere, so the dance
            // crosses tens from an odd spot.
            let gap = if band == 4 { rng.gen_range(11..=39) } else { rng.gen_range(12..=58) };
            let start = if band == 4 {
                rng.gen_range(0..=(100 - gap) / 10) * 10
            } else {
                rng.gen_range(0..=100 - gap)
            };
            let (start, target) = if rng.gen_bool(0.3) { (start + gap, start) } else { (start, start + gap) };
            DanceRound { stage, partner, start, target, floor: 100, jump: 1, max_steps: 100 }
        }
        DanceStage::Jumps => {
            // A jump of 2, 3, 5 or 10 at first; any size up to 9 later.
            let jump: u16 = if band == 6 { [2, 3, 5, 10][rng.gen_range(0..4)] } else { rng.gen_range(3..=9) };
            let jumps = if band == 6 { rng.gen_range(2..=6) } else { rng.gen_range(3..=9) };
            DanceRound { stage, partner, start: 0, target: jump * jumps, floor: jump * 12, jump, max_steps: 12 }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::SmallRng;
    use rand::SeedableRng;

    fn round(stage: DanceStage, start: u16, target: u16, jump: u16) -> DanceRound {
        let floor = match stage { DanceStage::Count => 10, DanceStage::Gap => 20, DanceStage::Leap => 100, DanceStage::Jumps => jump * 12 };
        DanceRound { stage, partner: Partner::Sparky, start, target, floor, jump, max_steps: 20 }
    }

    fn dance(s: DanceSession, steps: i32) -> DanceSession {
        let s = dance_reducer(s, DanceAction::Add { n: steps });
        dance_reducer(s, DanceAction::Dance)
    }

    /// Tick until the dance settles: back to choosing, or won.
    fn settle(mut s: DanceSession) -> DanceSession {
        for _ in 0..1000 {
            s = dance_reducer(s, DanceAction::Tick { dt: 0.05 });
            if s.phase == DancePhase::Choosing || s.phase == DancePhase::Won {
                return s;
            }
        }
        s
    }

    #[test]
    fn the_right_steps_land_on_your_partner() {
        let s = settle(dance(DanceSession::new(round(DanceStage::Count, 0, 4, 1)), 4));
        assert_eq!(s.phase, DancePhase::Won);
        assert_eq!(s.position(), 4.0);
        assert!(s.was_clean());
    }

    #[test]
    fn stopping_short_means_dancing_on_from_there() {
        let s = dance(DanceSession::new(round(DanceStage::Gap, 5, 12, 1)), 4);
        assert_eq!(s.landing, Some(Landing::Short { steps: 3 }));
        let s = settle(s);
        assert_eq!(s.phase, DancePhase::Choosing);
        assert_eq!(s.at, 9, "you stay where you landed");
        assert_eq!(s.steps, 0);
        let s = settle(dance(s, 3));
        assert_eq!(s.phase, DancePhase::Won);
        assert_eq!(s.tries, 2);
        assert!(!s.was_clean());
    }

    #[test]
    fn twirling_past_turns_you_round() {
        let s = dance(DanceSession::new(round(DanceStage::Gap, 5, 12, 1)), 10);
        assert_eq!(s.landing, Some(Landing::Past { steps: 3 }));
        let s = settle(s);
        assert_eq!(s.at, 15);
        // Now the partner is behind you: the next dance goes back.
        assert_eq!(s.round.land(15, 3), 12);
        assert_eq!(settle(dance(s, 3)).phase, DancePhase::Won);
    }

    #[test]
    fn the_floor_ends_stop_you() {
        let r = round(DanceStage::Count, 0, 3, 1);
        assert_eq!(r.land(0, 20), 10);
        assert_eq!(r.landing(0, 20), Landing::Past { steps: 7 });
        let back = round(DanceStage::Gap, 15, 4, 1);
        assert_eq!(back.land(15, 30), 0);
    }

    #[test]
    fn jumps_count_jumps_not_tiles() {
        let r = round(DanceStage::Jumps, 0, 12, 3);
        assert_eq!(r.steps_needed(), 4);
        assert_eq!(r.land(0, 4), 12);
        let s = settle(dance(DanceSession::new(r.clone()), 6));
        assert_eq!(s.at, 18);
        assert_eq!(s.round.steps_from(18), 2);
        // Past the end of the floor still lands on the jump grid.
        assert_eq!(r.land(0, 50) % 3, 0);
    }

    #[test]
    fn the_dancer_moves_smoothly_step_by_step() {
        let mut s = dance(DanceSession::new(round(DanceStage::Count, 0, 4, 1)), 4);
        let mut last = s.position();
        for _ in 0..30 {
            s = dance_reducer(s, DanceAction::Tick { dt: 0.05 });
            let p = s.position();
            assert!(p >= last - 1e-4, "never steps backwards on the way: {last} → {p}");
            assert!(p - last < 0.5, "no teleporting: {last} → {p}");
            last = p;
        }
    }

    #[test]
    fn long_dances_speed_up() {
        let mut s = dance(DanceSession::new(round(DanceStage::Leap, 0, 80, 1)), 80);
        let mut t = 0.0;
        while s.phase == DancePhase::Dancing {
            s = dance_reducer(s, DanceAction::Tick { dt: 0.1 });
            t += 0.1;
        }
        assert!(t <= MAX_DANCE_SECS + 0.2, "{t}");
    }

    #[test]
    fn nothing_happens_without_steps_or_mid_dance() {
        let s = DanceSession::new(round(DanceStage::Count, 0, 4, 1));
        assert_eq!(dance_reducer(s.clone(), DanceAction::Dance).phase, DancePhase::Choosing);
        let dancing = dance(s, 2);
        let poked = dance_reducer(dance_reducer(dancing.clone(), DanceAction::Add { n: 3 }), DanceAction::Dance);
        assert_eq!(poked.steps, 2);
        assert_eq!(poked.tries, 1);
        assert_eq!(dance_reducer(dancing, DanceAction::Tick { dt: f32::NAN }).clock, 0.0);
    }

    #[test]
    fn steps_stay_on_the_floor() {
        let s = DanceSession::new(round(DanceStage::Count, 0, 4, 1));
        assert_eq!(dance_reducer(s.clone(), DanceAction::Add { n: -3 }).steps, 0);
        assert_eq!(dance_reducer(s, DanceAction::Add { n: 99 }).steps, 20);
    }

    #[test]
    fn every_generated_round_is_danceable() {
        let mut rng = SmallRng::seed_from_u64(42);
        for band in 0..=9u8 {
            for _ in 0..300 {
                let r = generate_round(band, &mut rng);
                assert_eq!(r.stage, DanceStage::for_band(band));
                assert!(r.target <= r.floor && r.start <= r.floor, "{r:?}");
                assert_ne!(r.start, r.target, "{r:?}");
                assert_eq!(r.start.abs_diff(r.target) % r.jump, 0, "{r:?}");
                assert_eq!(r.floor % r.jump, 0, "{r:?}");
                assert!(r.steps_needed() >= 1 && r.steps_needed() <= r.max_steps, "{r:?}");
                assert_eq!(r.land(r.start, r.steps_needed()), r.target, "{r:?}");
                assert!(r.numbered(r.start) || r.stage == DanceStage::Leap, "{r:?}");
            }
        }
    }

    #[test]
    fn the_big_floor_shows_only_tens() {
        let r = round(DanceStage::Leap, 23, 61, 1);
        assert!(r.numbered(60) && !r.numbered(61));
        assert_eq!(r.step_sizes(), &[1, 10]);
        let j = round(DanceStage::Jumps, 0, 12, 3);
        assert!(j.numbered(0) && !j.numbered(12));
    }

    #[test]
    fn rounds_round_trip_through_json() {
        let s = dance(DanceSession::new(round(DanceStage::Gap, 3, 9, 1)), 2);
        let back: DanceSession = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }
}
