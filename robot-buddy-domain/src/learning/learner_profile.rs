use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::types::{CraStage, Operation};
use super::operation_stats::OperationStats;
use super::rolling_window::{RollingWindow, WindowEntry};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default = "LearnerProfile::new")]
pub struct LearnerProfile {
    pub math_band: u8,
    pub streak: i32,
    pub pace: f64,
    pub scaffolding: f64,
    pub challenge_freq: f64,
    pub spread_width: f64,
    pub promote_threshold: f64,
    pub stretch_threshold: f64,
    pub wrongs_before_teach: u8,
    pub hint_visibility: f64,
    pub text_speed: f64,
    pub framing_style: f64,
    pub representation_style: f64,
    pub cra_stages: HashMap<Operation, CraStage>,
    pub intake_completed: bool,
    pub text_skip_count: u32,
    pub rolling_window: RollingWindow,
    pub operation_stats: OperationStats,
    #[serde(default = "default_kenken_level")]
    pub kenken_level: u8,
    #[serde(default = "default_pattern_level")]
    pub pattern_level: u8,
    #[serde(default = "default_logic_confidence")]
    pub logic_confidence: f64,
    /// Running confidence for pattern puzzles, kept separate from kenken's
    /// `logic_confidence` so the two difficulty axes promote independently.
    #[serde(default = "default_logic_confidence")]
    pub pattern_confidence: f64,
    #[serde(default)]
    pub kenken_intro_seen: bool,
    /// Running confidence in skip counting, from Shelly's Pearl Hop. Its own
    /// axis like the logic puzzles': a guessing toss says the kid can't skip
    /// count yet, and says nothing about their adding or their band.
    #[serde(default = "default_logic_confidence")]
    pub skip_count_confidence: f64,
    /// Running confidence in pairing (doubling, halving, odd and even), from
    /// Sockbot's Sock Shop. Its own axis, like skip counting.
    #[serde(default = "default_logic_confidence")]
    pub pairs_confidence: f64,
    /// Running confidence in distances on a number line (counting on, the
    /// gap between two numbers, how many jumps), from the wedding dance.
    /// Its own axis, like skip counting.
    #[serde(default = "default_logic_confidence")]
    pub distance_confidence: f64,
}

fn default_kenken_level() -> u8 { 2 }
fn default_pattern_level() -> u8 { 1 }
fn default_logic_confidence() -> f64 { 0.5 }

impl LearnerProfile {
    pub fn new() -> Self {
        let mut cra = HashMap::new();
        for op in [Operation::Add, Operation::Sub, Operation::Multiply, Operation::Divide, Operation::NumberBond] {
            cra.insert(op, CraStage::Concrete);
        }
        LearnerProfile {
            math_band: 1,
            streak: 0,
            pace: 0.5,
            scaffolding: 0.5,
            challenge_freq: 0.5,
            spread_width: 0.5,
            promote_threshold: 0.75,
            stretch_threshold: 0.60,
            wrongs_before_teach: 2,
            hint_visibility: 0.5,
            text_speed: 0.035,
            framing_style: 0.5,
            representation_style: 0.5,
            cra_stages: cra,
            intake_completed: false,
            text_skip_count: 0,
            rolling_window: RollingWindow::new(20),
            operation_stats: OperationStats::new(),
            kenken_level: default_kenken_level(),
            pattern_level: default_pattern_level(),
            logic_confidence: default_logic_confidence(),
            pattern_confidence: default_logic_confidence(),
            kenken_intro_seen: false,
            skip_count_confidence: default_logic_confidence(),
            pairs_confidence: default_logic_confidence(),
            distance_confidence: default_logic_confidence(),
        }
    }
}

// ─── Events ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LearnerEvent {
    #[serde(rename = "PUZZLE_ATTEMPTED")]
    PuzzleAttempted {
        correct: bool,
        operation: Operation,
        #[serde(default)]
        sub_skill: Option<crate::types::SubSkill>,
        band: u8,
        #[serde(default)]
        center_band: Option<u8>,
        #[serde(default)]
        response_time_ms: Option<f64>,
        #[serde(default)]
        hint_used: bool,
        #[serde(default)]
        told_me: bool,
        #[serde(default)]
        cra_level_shown: Option<CraStage>,
        #[serde(default)]
        timestamp: Option<f64>,
    },
    #[serde(rename = "BEHAVIOR")]
    Behavior { signal: String },
    #[serde(rename = "FRUSTRATION_DETECTED")]
    FrustrationDetected { level: String },
    #[serde(rename = "INTAKE_COMPLETED")]
    IntakeCompleted {
        math_band: u8,
        pace: f64,
        scaffolding: f64,
        promote_threshold: f64,
        stretch_threshold: f64,
        text_speed: f64,
    },
    #[serde(rename = "KENKEN_ATTEMPTED")]
    KenKenAttempted {
        correct: bool,
        grid_size: u8,
        hints_used: u8,
        constraint_violations: u8,
        #[serde(default)]
        response_time_ms: Option<f64>,
    },
    #[serde(rename = "KENKEN_INTRO_SEEN")]
    KenKenIntroSeen,
    #[serde(rename = "PATTERN_ATTEMPTED")]
    PatternAttempted {
        correct: bool,
        level: u8,
        /// Number of picks the kid made before getting it right (1 = first try).
        attempts: u8,
        #[serde(default)]
        response_time_ms: Option<f64>,
    },
    /// One toss in Pearl Hop: did Shelly land on her pearl? Every toss counts,
    /// guesses included, since guessing is what not-yet-skip-counting looks like.
    #[serde(rename = "SKIP_COUNT_ATTEMPTED")]
    SkipCountAttempted {
        correct: bool,
        #[serde(default)]
        response_time_ms: Option<f64>,
    },
    /// One order handed over at Sockbot's Sock Shop: was it the right number
    /// of pairs? Every hand-over counts, like a Pearl Hop toss.
    #[serde(rename = "PAIRS_ATTEMPTED")]
    PairsAttempted {
        correct: bool,
        #[serde(default)]
        response_time_ms: Option<f64>,
    },
    /// One dance at the wedding: did the steps picked land on the partner?
    /// Every dance counts, like a Pearl Hop toss.
    #[serde(rename = "DISTANCE_ATTEMPTED")]
    DistanceAttempted {
        correct: bool,
        #[serde(default)]
        response_time_ms: Option<f64>,
    },
}

// ─── Helpers ────────────────────────────────────────────

fn is_boredom_wrong(window: &RollingWindow, correct: bool, response_time_ms: Option<f64>) -> bool {
    if correct { return false; }
    match response_time_ms {
        Some(t) if t <= 2000.0 => {},
        _ => return false,
    }
    let entries = &window.entries;
    if entries.len() < 2 { return false; }
    let prev1 = &entries[entries.len() - 1];
    let prev2 = &entries[entries.len() - 2];
    prev1.correct && prev2.correct
}

fn should_promote(window: &RollingWindow, center_band: u8, promote_threshold: f64, stretch_threshold: f64) -> bool {
    let (at_acc, at_count) = window.accuracy_at_band(center_band);
    if at_count < 4 { return false; }
    if at_acc.unwrap_or(0.0) < promote_threshold { return false; }
    let (above_acc, above_count) = window.accuracy_above_band(center_band);
    if above_count >= 2 && above_acc.unwrap_or(0.0) < stretch_threshold { return false; }
    true
}

fn should_demote(window: &RollingWindow, center_band: u8) -> bool {
    let (at_acc, at_count) = window.accuracy_at_band(center_band);
    if at_count < 4 { return false; }
    at_acc.unwrap_or(1.0) < 0.5
}

fn count_consecutive_no_hint_correct(window: &RollingWindow, operation: Operation, cra_stage: CraStage) -> usize {
    let mut count = 0;
    for entry in window.entries.iter().rev() {
        if entry.operation != operation { continue; }
        if !entry.correct || entry.hint_used || entry.told_me { break; }
        if let Some(shown) = entry.cra_level_shown {
            if shown != cra_stage { break; }
        }
        count += 1;
    }
    count
}

fn count_recent_tell_me(window: &RollingWindow, operation: Operation) -> usize {
    window.entries.iter()
        .filter(|e| e.operation == operation && e.told_me)
        .count()
}

// ─── Reducer ────────────────────────────────────────────

pub fn learner_reducer(state: LearnerProfile, event: LearnerEvent) -> LearnerProfile {
    match event {
        LearnerEvent::PuzzleAttempted {
            correct, operation, sub_skill, band, center_band,
            response_time_ms, hint_used, told_me, cra_level_shown, timestamp,
        } => {
            let boredom = is_boredom_wrong(&state.rolling_window, correct, response_time_ms);

            let entry = WindowEntry {
                correct,
                operation,
                sub_skill,
                band,
                center_band: center_band.unwrap_or(band),
                response_time_ms,
                hint_used,
                told_me,
                cra_level_shown,
                boredom,
                timestamp,
            };
            let new_window = state.rolling_window.push(entry);
            let new_stats = state.operation_stats.record(operation, correct, sub_skill);

            // Streak (display only)
            let mut streak = state.streak;
            if boredom {
                streak = streak.max(0);
            } else if correct {
                streak = streak.max(0) + 1;
            } else {
                streak = streak.min(0) - 1;
            }

            // Band promotion/demotion
            let mut new_band = state.math_band;
            let mut spread = state.spread_width;

            if !boredom {
                if state.math_band < 10 && should_promote(&new_window, state.math_band, state.promote_threshold, state.stretch_threshold) {
                    new_band = state.math_band + 1;
                    streak = 0;
                    spread = (state.spread_width - 0.1).max(0.2);
                } else if state.math_band > 1 && should_demote(&new_window, state.math_band) {
                    new_band = state.math_band - 1;
                    streak = 0;
                    spread = (state.spread_width - 0.15).max(0.1);
                }
            }

            // Spread widening
            let rolling_acc = if new_window.entries.len() >= 10 { Some(new_window.accuracy()) } else { None };
            if new_band == state.math_band {
                if let Some(acc) = rolling_acc {
                    if acc > 0.75 && spread < 0.8 {
                        let step = if new_band == 10 { 0.1 } else { 0.05 };
                        spread = (spread + step).min(1.0);
                    }
                }
            }

            // Scaffolding
            let mut scaffolding = state.scaffolding;
            if let Some(acc) = rolling_acc {
                if acc > 0.85 && scaffolding > 0.1 {
                    scaffolding = (scaffolding - 0.03).max(0.0);
                } else if acc < 0.5 && scaffolding < 0.9 {
                    scaffolding = (scaffolding + 0.05).min(1.0);
                }
            }

            // Pace
            let mut pace = state.pace;
            if let Some(rt) = response_time_ms {
                if correct {
                    if rt < 3000.0 && pace < 1.0 { pace = (pace + 0.02).min(1.0); }
                    else if rt > 10000.0 && pace > 0.0 { pace = (pace - 0.02).max(0.0); }
                }
            }

            // CRA progression
            let mut cra_stages = state.cra_stages.clone();
            if let Some(current_cra) = cra_stages.get(&operation).copied() {
                if correct && !hint_used && !told_me {
                    let no_hint = count_consecutive_no_hint_correct(&new_window, operation, current_cra);
                    if no_hint >= 3 && current_cra != CraStage::Abstract {
                        cra_stages.insert(operation, current_cra.next());
                    }
                }
                if hint_used && correct {
                    if let Some(shown) = cra_level_shown {
                        if shown.order() < current_cra.order() {
                            cra_stages.insert(operation, shown);
                        }
                    }
                }
                if told_me {
                    let tell_count = count_recent_tell_me(&new_window, operation);
                    if tell_count >= 2 && current_cra != CraStage::Concrete {
                        cra_stages.insert(operation, CraStage::Concrete);
                    }
                }
            }

            LearnerProfile {
                math_band: new_band,
                streak,
                pace,
                scaffolding,
                spread_width: spread,
                cra_stages,
                rolling_window: new_window,
                operation_stats: new_stats,
                ..state
            }
        }

        LearnerEvent::Behavior { signal } => {
            match signal.as_str() {
                "text_skipped" => LearnerProfile {
                    pace: (state.pace + 0.1).min(1.0),
                    text_speed: (state.text_speed - 0.005).max(0.01),
                    text_skip_count: state.text_skip_count + 1,
                    ..state
                },
                "rapid_clicking" => LearnerProfile {
                    wrongs_before_teach: state.wrongs_before_teach.max(1) - if state.wrongs_before_teach > 1 { 1 } else { 0 },
                    ..state
                },
                _ => state,
            }
        }

        LearnerEvent::FrustrationDetected { level } => {
            if level == "high" {
                LearnerProfile {
                    math_band: state.math_band.max(1) - if state.math_band > 1 { 1 } else { 0 },
                    wrongs_before_teach: 1,
                    pace: (state.pace - 0.2).max(0.0),
                    streak: 0,
                    spread_width: (state.spread_width - 0.15).max(0.1),
                    ..state
                }
            } else {
                state
            }
        }

        LearnerEvent::IntakeCompleted {
            math_band, pace, scaffolding, promote_threshold, stretch_threshold, text_speed,
        } => {
            LearnerProfile {
                math_band,
                pace,
                scaffolding,
                promote_threshold,
                stretch_threshold,
                text_speed,
                intake_completed: true,
                ..state
            }
        }

        LearnerEvent::KenKenAttempted {
            correct, grid_size, hints_used, constraint_violations, response_time_ms: _,
        } => {
            // Confidence drifts up on clean wins, down on hint-heavy or wrong attempts.
            // Bumps grid size on three consecutive clean wins at the current level —
            // the same shape as CRA progression.
            let mut conf = state.logic_confidence;
            if correct && hints_used == 0 && constraint_violations == 0 {
                conf = (conf + 0.1).min(1.0);
            } else if correct && hints_used <= 1 {
                conf = (conf + 0.03).min(1.0);
            } else if !correct {
                conf = (conf - 0.05).max(0.0);
            } else {
                conf = (conf - 0.02).max(0.0);
            }

            // Promote grid size when confidence saturates at the current level.
            let mut level = state.kenken_level;
            let at_current = grid_size == state.kenken_level;
            if at_current && correct && hints_used == 0 && conf >= 0.9 && level < 4 {
                level += 1;
                conf = 0.5; // reset on promotion to keep difficulty fair
            }

            LearnerProfile {
                kenken_level: level,
                logic_confidence: conf,
                ..state
            }
        }

        LearnerEvent::KenKenIntroSeen => LearnerProfile {
            kenken_intro_seen: true,
            ..state
        },

        LearnerEvent::PatternAttempted { correct, level, attempts, response_time_ms: _ } => {
            // Same shape as KenKen progression: confidence drifts up on clean
            // first-try wins, down on retries or misses. Promote the pattern
            // level (which unlocks new sequence kinds) when confidence saturates
            // at the kid's current level. Pattern levels run 1..=7.
            const MAX_PATTERN_LEVEL: u8 = 7;
            let mut conf = state.pattern_confidence;
            if correct && attempts <= 1 {
                conf = (conf + 0.1).min(1.0);
            } else if correct {
                conf = (conf + 0.03).min(1.0);
            } else {
                conf = (conf - 0.05).max(0.0);
            }

            let mut new_level = state.pattern_level;
            let at_current = level == state.pattern_level;
            if at_current && correct && attempts <= 1 && conf >= 0.9 && new_level < MAX_PATTERN_LEVEL {
                new_level += 1;
                conf = 0.5; // reset on promotion to keep difficulty fair
            }

            LearnerProfile {
                pattern_level: new_level,
                pattern_confidence: conf,
                ..state
            }
        }

        // Skip counting is its own skill: it never touches the math band, the
        // rolling window or the per-operation stats the band is judged by.
        LearnerEvent::SkipCountAttempted { correct, response_time_ms: _ } => {
            let step = if correct { 0.05 } else { -0.05 };
            LearnerProfile {
                skip_count_confidence: (state.skip_count_confidence + step).clamp(0.0, 1.0),
                ..state
            }
        }

        // Pairing is its own skill too: never the band, the window or the
        // per-operation stats.
        LearnerEvent::PairsAttempted { correct, response_time_ms: _ } => {
            let step = if correct { 0.05 } else { -0.05 };
            LearnerProfile {
                pairs_confidence: (state.pairs_confidence + step).clamp(0.0, 1.0),
                ..state
            }
        }

        // So is a distance on the dance floor: never the band, the window or
        // the per-operation stats.
        LearnerEvent::DistanceAttempted { correct, response_time_ms: _ } => {
            let step = if correct { 0.05 } else { -0.05 };
            LearnerProfile {
                distance_confidence: (state.distance_confidence + step).clamp(0.0, 1.0),
                ..state
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(correct: bool) -> LearnerEvent {
        LearnerEvent::PuzzleAttempted {
            correct,
            operation: Operation::Add,
            sub_skill: None,
            band: 1,
            center_band: Some(1),
            response_time_ms: Some(2000.0),
            hint_used: false,
            told_me: false,
            cra_level_shown: None,
            timestamp: None,
        }
    }

    #[test]
    fn increments_streak_on_correct() {
        let s = learner_reducer(LearnerProfile::new(), attempt(true));
        assert_eq!(s.streak, 1);
    }

    #[test]
    fn decrements_streak_on_wrong() {
        let s = learner_reducer(LearnerProfile::new(), attempt(false));
        assert_eq!(s.streak, -1);
    }

    #[test]
    fn cra_promotes_after_3_no_hint_correct() {
        let mut s = LearnerProfile::new();
        for _ in 0..3 {
            s = learner_reducer(s, attempt(true));
        }
        assert_eq!(*s.cra_stages.get(&Operation::Add).unwrap(), CraStage::Representational);
    }

    fn pattern_attempt(correct: bool, level: u8, attempts: u8) -> LearnerEvent {
        LearnerEvent::PatternAttempted {
            correct,
            level,
            attempts,
            response_time_ms: Some(2000.0),
        }
    }

    #[test]
    fn fresh_profile_starts_at_pattern_level_one() {
        assert_eq!(LearnerProfile::new().pattern_level, 1);
    }

    #[test]
    fn clean_pattern_wins_promote_the_level() {
        let mut s = LearnerProfile::new();
        assert_eq!(s.pattern_level, 1);
        // Repeated first-try wins at the current level saturate confidence and
        // bump the level exactly once per saturation.
        for _ in 0..10 {
            let lvl = s.pattern_level;
            s = learner_reducer(s, pattern_attempt(true, lvl, 1));
        }
        assert!(s.pattern_level > 1, "clean wins should promote, got {}", s.pattern_level);
    }

    #[test]
    fn pattern_level_caps_at_seven() {
        let mut s = LearnerProfile::new();
        for _ in 0..200 {
            let lvl = s.pattern_level;
            s = learner_reducer(s, pattern_attempt(true, lvl, 1));
        }
        assert_eq!(s.pattern_level, 7, "pattern level must not exceed 7");
    }

    #[test]
    fn wrong_pattern_attempts_do_not_promote() {
        let mut s = LearnerProfile::new();
        for _ in 0..10 {
            s = learner_reducer(s, pattern_attempt(false, 1, 3));
        }
        assert_eq!(s.pattern_level, 1, "misses never promote");
        assert!(s.pattern_confidence < 0.5, "confidence should fall on misses");
    }

    #[test]
    fn cra_does_not_promote_above_abstract() {
        let mut s = LearnerProfile::new();
        s.cra_stages.insert(Operation::Add, CraStage::Abstract);
        for _ in 0..5 {
            s = learner_reducer(s, attempt(true));
        }
        assert_eq!(*s.cra_stages.get(&Operation::Add).unwrap(), CraStage::Abstract);
    }

    #[test]
    fn cra_demotes_on_hint_used() {
        let mut s = LearnerProfile::new();
        s.cra_stages.insert(Operation::Add, CraStage::Abstract);
        s = learner_reducer(s, LearnerEvent::PuzzleAttempted {
            correct: true,
            operation: Operation::Add,
            sub_skill: None,
            band: 1,
            center_band: Some(1),
            response_time_ms: Some(2000.0),
            hint_used: true,
            told_me: false,
            cra_level_shown: Some(CraStage::Representational),
            timestamp: None,
        });
        assert_eq!(*s.cra_stages.get(&Operation::Add).unwrap(), CraStage::Representational);
    }

    #[test]
    fn frustration_drops_band() {
        let mut s = LearnerProfile::new();
        s.math_band = 5;
        s = learner_reducer(s, LearnerEvent::FrustrationDetected { level: "high".into() });
        assert_eq!(s.math_band, 4);
        assert_eq!(s.wrongs_before_teach, 1);
    }

    #[test]
    fn intake_sets_dials() {
        let s = learner_reducer(LearnerProfile::new(), LearnerEvent::IntakeCompleted {
            math_band: 5,
            pace: 0.7,
            scaffolding: 0.3,
            promote_threshold: 0.65,
            stretch_threshold: 0.50,
            text_speed: 0.02,
        });
        assert_eq!(s.math_band, 5);
        assert_eq!(s.pace, 0.7);
        assert!(s.intake_completed);
    }

    #[test]
    fn immutability() {
        let s1 = LearnerProfile::new();
        let s2 = learner_reducer(s1.clone(), attempt(true));
        assert_eq!(s1.streak, 0);
        assert_eq!(s2.streak, 1);
    }

    #[test]
    fn guessing_at_skip_counting_lowers_only_skip_counting() {
        let mut s = LearnerProfile::new();
        s.math_band = 3;
        let before = s.clone();
        for _ in 0..6 {
            s = learner_reducer(s, LearnerEvent::SkipCountAttempted { correct: false, response_time_ms: None });
        }
        assert!(s.skip_count_confidence < before.skip_count_confidence);
        assert_eq!(s.math_band, 3, "a run of guesses never drops the band");
        assert!(s.rolling_window.entries.is_empty(), "nor enters the window the band is judged by");
        assert_eq!(serde_json::to_value(&s.operation_stats).unwrap(), serde_json::to_value(&before.operation_stats).unwrap());
    }

    #[test]
    fn missing_sock_orders_lowers_only_pairing() {
        let mut s = LearnerProfile::new();
        s.math_band = 4;
        let before = s.clone();
        for _ in 0..6 {
            s = learner_reducer(s, LearnerEvent::PairsAttempted { correct: false, response_time_ms: None });
        }
        assert!(s.pairs_confidence < before.pairs_confidence);
        assert_eq!(s.skip_count_confidence, before.skip_count_confidence);
        assert_eq!(s.math_band, 4, "a run of misses never drops the band");
        assert!(s.rolling_window.entries.is_empty(), "nor enters the window the band is judged by");
        assert_eq!(serde_json::to_value(&s.operation_stats).unwrap(), serde_json::to_value(&before.operation_stats).unwrap());
    }

    #[test]
    fn missed_dances_lower_only_distance() {
        let mut s = LearnerProfile::new();
        s.math_band = 3;
        let before = s.clone();
        for _ in 0..6 {
            s = learner_reducer(s, LearnerEvent::DistanceAttempted { correct: false, response_time_ms: None });
        }
        assert!(s.distance_confidence < before.distance_confidence);
        assert_eq!(s.pairs_confidence, before.pairs_confidence);
        assert_eq!(s.math_band, 3, "a run of misses never drops the band");
        assert!(s.rolling_window.entries.is_empty(), "nor enters the window the band is judged by");
        assert_eq!(serde_json::to_value(&s.operation_stats).unwrap(), serde_json::to_value(&before.operation_stats).unwrap());
        let mut v = serde_json::to_value(LearnerProfile::new()).unwrap();
        v.as_object_mut().unwrap().remove("distance_confidence");
        let p: LearnerProfile = serde_json::from_value(v).unwrap();
        assert_eq!(p.distance_confidence, 0.5, "old saves load");
    }

    #[test]
    fn old_saves_without_pairing_load() {
        let mut v = serde_json::to_value(LearnerProfile::new()).unwrap();
        v.as_object_mut().unwrap().remove("pairs_confidence");
        let p: LearnerProfile = serde_json::from_value(v).unwrap();
        assert_eq!(p.pairs_confidence, 0.5);
    }

    #[test]
    fn old_saves_without_skip_counting_load() {
        let mut v = serde_json::to_value(LearnerProfile::new()).unwrap();
        v.as_object_mut().unwrap().remove("skip_count_confidence");
        let p: LearnerProfile = serde_json::from_value(v).unwrap();
        assert_eq!(p.skip_count_confidence, 0.5);
    }
}
