//! The wedding dance in Robot Land: Sprocket and Rivet's wedding, Boombox's
//! band. The rules are the domain's `logic::dance` reducer; this file turns
//! taps and keys into its actions, gives Boombox his lines, throws the
//! toffees, and logs every dance for the adaptive system (never shown to the
//! kid). The band's music is still to come; `start_dance` (band on), Leave
//! (band off), each step in `tick_dance` and the landing are where it hooks in.
//!
//! The dancing doesn't stop: land on your partner, catch a toffee, and
//! Boombox calls the next dance straight away. "Bye!" is always one tap away.

use super::*;
use crate::ui::dance::{DanceInput, DanceView};
use robot_buddy_domain::economy::toffee::{self, TOFFEES_PER_DANCE};
use robot_buddy_domain::learning::challenge_generator::{classify_division, classify_subtraction};
use robot_buddy_domain::logic::dance::{dance_reducer, generate_round, DanceAction, DancePhase, DanceRound, DanceSession, Landing};
use robot_buddy_domain::types::SubSkill;

/// The wedding dance, while it's up. Lives only while
/// `GameState::WeddingDance` is up.
pub struct ActiveDance {
    pub session: DanceSession,
    /// Boombox's line, for a grown-up reading along. The kid hears it.
    pub caption: String,
    /// The reaction (or the cheer) has been said for the current dance.
    reacted: bool,
    /// When the kid started on this try (silent response time).
    try_started: f32,
    /// How long the dance in flight took to pick, in ms.
    try_ms: f64,
    /// Wall clock (Unix secs) from the last frame's input, for the attempt log.
    now: f64,
}

/// What Boombox says to call a dance: where you are, where your partner is,
/// and (at the first stage) the one rule.
fn call(round: &DanceRound) -> String {
    let who = round.partner.name();
    match round.stage {
        DanceStage::Count => format!("Dance to {who}! Count the steps, then tap Dance!"),
        DanceStage::Gap | DanceStage::Leap => {
            format!("You're on {}. {who} is on {}. How many steps to {who}?", round.start, round.target)
        }
        DanceStage::Jumps => format!("Jumps of {}! {who} is on {}. How many jumps?", round.jump, round.target),
    }
}

/// The caption under the floor: the question, without repeating the call.
fn caption(round: &DanceRound, at: u16) -> String {
    match round.stage {
        DanceStage::Count => "How many steps?".to_string(),
        DanceStage::Gap | DanceStage::Leap => format!("You're on {at}. How many steps to {}?", round.target),
        DanceStage::Jumps => format!("You're on {at}. How many jumps of {} to {}?", round.jump, round.target),
    }
}

/// A dance that didn't land on the partner. Never "wrong": they reach for
/// you, or you twirl right past.
fn miss_line(round: &DanceRound, landing: Landing) -> String {
    let who = round.partner.name();
    match landing {
        Landing::Short { .. } => format!("Almost! {who} reaches out... dance a little more!"),
        Landing::Past { .. } => format!("Wheee! You twirled right past {who}! Dance back!"),
        Landing::OnPartner => String::new(),
    }
}

fn win_line(round: &DanceRound) -> String {
    format!("You danced right to {}! Toffees! Catch one!", round.partner.name())
}

impl Game {
    /// Start dancing: Boombox calls the first dance.
    pub(super) fn start_dance(&mut self) {
        self.activity.dance = Some(ActiveDance {
            session: DanceSession::new(generate_round(self.profile.math_band, &mut self.rng)),
            caption: String::new(),
            reacted: false,
            try_started: self.game_time,
            try_ms: 0.0,
            now: 0.0,
        });
        self.call_dance();
        self.set_state(GameState::WeddingDance);
    }

    /// The next dance, sized to the kid's band (fresh partner, same band).
    fn next_dance(&mut self) {
        let round = generate_round(self.profile.math_band, &mut self.rng);
        if let Some(a) = self.activity.dance.as_mut() {
            a.session = DanceSession::new(round);
            a.reacted = false;
            a.try_started = self.game_time;
        }
        self.call_dance();
    }

    fn call_dance(&mut self) {
        let Some(a) = self.activity.dance.as_mut() else { return };
        let round = a.session.round.clone();
        a.caption = caption(&round, round.start);
        audio::tts::speak("Boombox", &call(&round));
        self.events.push(GameEvent::DanceStarted { stage: round.stage, steps: round.steps_needed() });
    }

    /// The wedding dance, while it's up.
    pub fn active_dance(&self) -> Option<&ActiveDance> {
        self.activity.dance.as_ref()
    }

    /// What the dance panel shows this frame.
    pub(super) fn dance_view(&self) -> Option<DanceView> {
        let a = self.activity.dance.as_ref()?;
        Some(DanceView::new(&a.session, &a.caption, self.player_gender == Gender::Girl))
    }

    /// One frame of the wedding dance.
    pub(super) fn step_dance(&mut self, input: &FrameInput, dt: f32) {
        let Some(a) = self.activity.dance.as_mut() else { return };
        a.now = input.now;
        let intent = ui::dance::handle_click(input).or_else(|| ui::dance::handle_key(input, &a.session));
        match intent {
            // Leaving is always one tap away, whatever's going on.
            Some(DanceInput::Leave) => {
                self.activity.dance = None;
                self.events.push(GameEvent::DanceLeft);
                self.set_state(GameState::Playing);
                return;
            }
            Some(DanceInput::Add(n)) => {
                let before = a.session.steps;
                a.session = dance_reducer(a.session.clone(), DanceAction::Add { n });
                if a.session.steps != before {
                    // Counting the steps out loud as they're picked.
                    audio::tts::speak("Boombox", &a.session.steps.to_string());
                    // …and each count rings the next note of the hora's scale.
                    self.score_notes.push(a.session.steps as u32);
                }
            }
            Some(DanceInput::Go) if a.session.phase == DancePhase::Choosing && a.session.steps > 0 => {
                a.try_ms = ((self.game_time - a.try_started).max(0.0) * 1000.0) as f64;
                a.session = dance_reducer(a.session.clone(), DanceAction::Dance);
                a.reacted = false;
                self.log_dance();
            }
            _ => {}
        }
        self.tick_dance(dt);
    }

    fn tick_dance(&mut self, dt: f32) {
        let now = self.game_time;
        let a = self.activity.dance.as_mut().unwrap();
        let before = a.session.phase;
        a.session = dance_reducer(a.session.clone(), DanceAction::Tick { dt });
        let after = a.session.phase;
        if before == DancePhase::Dancing && after != DancePhase::Dancing && !a.reacted {
            a.reacted = true;
            let round = a.session.round.clone();
            let line = match a.session.landing {
                Some(Landing::OnPartner) => win_line(&round),
                Some(l) => miss_line(&round, l),
                None => String::new(),
            };
            a.caption = line.clone();
            audio::tts::speak("Boombox", &line);
            if after == DancePhase::Won {
                let tries = a.session.tries;
                self.toffees = self.toffees.saturating_add(TOFFEES_PER_DANCE);
                self.toffee_hud.flash();
                self.events.push(GameEvent::DanceWon { stage: round.stage, tries, toffees: TOFFEES_PER_DANCE });
                self.play_fanfare();
                self.persist();
            }
        }
        let a = self.activity.dance.as_mut().unwrap();
        if after == DancePhase::Choosing && before != DancePhase::Choosing {
            a.try_started = now;
            a.caption = caption(&a.session.round, a.session.at);
        }
        // The dancing doesn't stop: straight on to the next dance.
        if a.session.win_done() {
            self.next_dance();
        }
    }

    /// Sparky swaps a toffee for a Dum Dum.
    pub(super) fn give_sparky_toffee(&mut self) {
        let Some((toffees, dum_dums)) = toffee::give_toffee(self.toffees, self.dum_dums) else {
            self.set_state(GameState::Playing);
            return;
        };
        let gained = dum_dums - self.dum_dums;
        self.toffees = toffees;
        self.toffee_hud.flash();
        self.award_dum_dums(gained);
        self.events.push(GameEvent::ToffeeGiven { toffees_left: toffees, dum_dums: gained });
        self.persist();
        self.start_dialogue(vec![DialogueLine {
            speaker: "Sparky".into(),
            text: "TOFFEE! Chewy chewy chewy... mmm! Thank you! Here, a Dum Dum for you!".into(),
        }]);
        self.set_state(GameState::Dialogue);
    }

    /// Stealth assessment: every dance is a data point on distances, for the
    /// profile and the parent log. The kid never sees it.
    ///
    /// The record names the arithmetic the stage leans on, for the parent
    /// log's detail: counting from 0 (Add), the gap between two tiles
    /// (Sub: far − near), how many jumps (Divide). The report files them all
    /// under distances.
    fn log_dance(&mut self) {
        let Some(a) = self.activity.dance.as_ref() else { return };
        let s = &a.session;
        let round = &s.round;
        let correct = s.landing == Some(Landing::OnPartner);
        let band = self.profile.math_band;
        let (hi, lo) = (s.at.max(round.target) as i32, s.at.min(round.target) as i32);
        let needed = round.steps_from(s.at);
        let (stage_name, operation, sub_skill, cra, a_, b_) = match round.stage {
            DanceStage::Count => ("count", Operation::Add, SubSkill::AddSingle, CraStage::Concrete, 0, needed as i32),
            DanceStage::Gap => ("gap", Operation::Sub, classify_subtraction(hi, lo), CraStage::Representational, hi, lo),
            DanceStage::Leap => ("leap", Operation::Sub, classify_subtraction(hi, lo), CraStage::Representational, hi, lo),
            DanceStage::Jumps => ("jumps", Operation::Divide, classify_division(hi - lo, round.jump as i32), CraStage::Abstract, hi - lo, round.jump as i32),
        };
        // Every dance, misses included, is distance evidence, and only that:
        // it never moves the math band or another operation's stats.
        self.profile = learner_reducer(self.profile.clone(), LearnerEvent::DistanceAttempted {
            correct,
            response_time_ms: Some(a.try_ms),
        });
        let record = AttemptRecord {
            at: a.now,
            play_secs: self.play_time,
            source: "wedding_dance".to_string(),
            operation,
            sub_skill: Some(sub_skill),
            a: a_,
            b: b_,
            format: format!("dance_{stage_name}"),
            band,
            center_band: band,
            cra_stage: cra,
            correct_answer: needed as i32,
            answers: vec![AnswerAt { value: s.steps as i32, ms: a.try_ms.min(u32::MAX as f64) as u32 }],
            correct,
            help: Help::None,
            help_ms: None,
            told_me: false,
            workspace: None,
        };
        self.events.push(GameEvent::DanceDanced { stage: round.stage, steps: s.steps, needed, landed: correct });
        self.session_log.record_challenge(record.clone());
        self.attempt_log = std::mem::take(&mut self.attempt_log).record(record);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use robot_buddy_domain::logic::dance::Partner;

    fn round(stage: DanceStage) -> DanceRound {
        DanceRound { stage, partner: Partner::Rivet, start: 3, target: 9, floor: 20, jump: if stage == DanceStage::Jumps { 3 } else { 1 }, max_steps: 20 }
    }

    #[test]
    fn boombox_never_says_wrong() {
        for l in [Landing::Short { steps: 2 }, Landing::Past { steps: 1 }] {
            let line = miss_line(&round(DanceStage::Gap), l).to_lowercase();
            assert!(!line.contains("wrong") && !line.contains("no!"), "{line}");
            assert!(line.contains("rivet"));
        }
    }

    #[test]
    fn every_call_names_the_partner() {
        for stage in [DanceStage::Count, DanceStage::Gap, DanceStage::Leap, DanceStage::Jumps] {
            assert!(call(&round(stage)).contains("Rivet"), "{stage:?}");
        }
        assert!(call(&round(DanceStage::Gap)).contains("You're on 3"));
    }
}
