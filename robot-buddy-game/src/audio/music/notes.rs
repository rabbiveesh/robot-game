//! Counting notes: when the kid counts (Shelly's hops, one, two, three…), each count rings
//! the next note of the tune's own scale, climbing as the numbers climb. The math plays the
//! melody, over whatever the band is playing.
//!
//! Each note is a tiny bandstand song (one bell-like pulse note) rendered once and kept.

use std::collections::HashMap;
use std::sync::Arc;

use bandstand::live::SongFile;
use bandstand::synth::{render_with, Rendered};
use bandstand::Filters;
use kira::sound::static_sound::StaticSoundData;

use super::{config, Track};

/// Counts climb this many scale steps (two octaves) and then start low again.
pub const RANGE: u32 = 10;

/// The MIDI note for count `n` (1 is the root) over `track`.
pub fn pitch(track: Track, n: u32) -> u8 {
    let (root, scale) = track.scale();
    let step = n.max(1).wrapping_sub(1) % RANGE;
    root + scale[(step % 5) as usize] + 12 * (step / 5) as u8
}

/// The note as a bandstand song: one plucked bell, ringing out.
fn song(midi: u8) -> SongFile {
    const NAMES: [&str; 12] = ["c", "d-", "d", "e-", "e", "f", "g-", "g", "a-", "a", "b-", "b"];
    let octave = midi / 12 - 1;
    let name = NAMES[(midi % 12) as usize];
    let text = format!(
        "[song]\ntitle = Count\nbpm = 120\nswing = 0\nkey = C\nloop = no\nmeter = 4/4\n\n\
         [instruments]\nbell : vol 15 13 11 10 9 8 7 6 5 5 4 4 3 3 2 2 1 1 0 | duty 2\npulse1 = bell\n\n\
         [pulse1]\nv11 @i bell o{octave} {name}4 r4 r2 |\n"
    );
    SongFile::parse(&text).unwrap_or_else(|e| panic!("count note {midi}: {e}"))
}

/// Render count note `midi`.
pub fn render(midi: u8) -> Rendered {
    render_with(&song(midi), Filters::default(), config()).expect("a count note renders")
}

/// Rendered notes, made the first time each is asked for.
#[derive(Default)]
pub struct Notes {
    made: HashMap<u8, StaticSoundData>,
}

impl Notes {
    pub fn get(&mut self, track: Track, n: u32) -> &StaticSoundData {
        let midi = pitch(track, n);
        self.made.entry(midi).or_insert_with(|| {
            let r = render(midi);
            let frames: Arc<[kira::Frame]> =
                r.frames.iter().map(|f| kira::Frame { left: f.left, right: f.right }).collect();
            StaticSoundData {
                sample_rate: r.sample_rate,
                frames,
                settings: Default::default(),
                slice: None,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counting_climbs_the_tunes_own_scale() {
        for t in Track::ALL {
            let (root, scale) = t.scale();
            let notes: Vec<u8> = (1..=RANGE).map(|n| pitch(t, n)).collect();
            assert_eq!(notes[0], root, "{}: one is the root", t.stem());
            assert!(notes.windows(2).all(|w| w[0] < w[1]), "{}: each count is higher", t.stem());
            assert!(notes.iter().all(|m| scale.contains(&((m - root) % 12))), "{}", t.stem());
            assert_eq!(pitch(t, RANGE + 1), root, "{}: then it starts low again", t.stem());
        }
    }

    #[test]
    fn a_count_note_is_a_short_ringing_bell() {
        let r = render(72);
        let secs = r.duration_secs();
        assert!(secs > 0.1 && secs < 1.5, "{secs}s");
        assert!(r.frames.iter().any(|f| f.left.abs() > 0.05));
    }
}
