//! The game's music path with no audio device, for demo videos: bandstand's live sound
//! pulled one video frame at a time, steered by `Game::music_cue` exactly as
//! `audio::music::Player` steers it, with the counting notes mixed on top. Written out
//! as a WAV that ffmpeg lays under the video.

use bandstand::live::playback::{LiveHandle, LiveSound, LiveSoundData, ENGINE_RATE};
use bandstand::live::Engine;
use kira::sound::Sound;
use robot_buddy_game::audio::music::{config, notes, Cue, Track, FADE_SECS};

/// The WAV's sample rate (a typical output device).
pub const RATE: u32 = 48_000;

/// A counting note ringing out: its frames and where it's got to.
struct Voice {
    frames: Vec<[f32; 2]>,
    rate: u32,
    at: f64,
}

pub struct Band {
    sound: LiveSound,
    handle: LiveHandle,
    playing: Cue,
    voices: Vec<Voice>,
    pub samples: Vec<[f32; 2]>,
    fps: f32,
}

impl Band {
    pub fn new(fps: f32) -> Band {
        let (sound, handle) = LiveSoundData::new().split();
        Band { sound, handle, playing: Cue::SILENT, voices: Vec::new(), samples: Vec::new(), fps }
    }

    /// Same as the game's `Player::sync`: a new tune starts a fresh engine, crossfaded;
    /// a new buddy, battery or mood re-arranges the one that's playing.
    pub fn follow(&mut self, want: Cue, counts: &[u32]) {
        if want != self.playing {
            if want.track != self.playing.track {
                match want.track {
                    Some(t) => {
                        let mut engine = Engine::with_config(&t.song(), ENGINE_RATE, config())
                            .expect("songs are checked by tests");
                        for i in want.inputs() {
                            engine.post(i);
                        }
                        let fade_in = if t == Track::Hooray { 0.01 } else { FADE_SECS };
                        self.handle.play(engine, fade_in, FADE_SECS);
                    }
                    None => {
                        self.handle.stop(FADE_SECS);
                    }
                }
            } else {
                for i in want.inputs() {
                    self.handle.post(i);
                }
            }
            self.playing = want;
        }
        if let Some(t) = self.playing.track {
            for &n in counts {
                let r = notes::render(notes::pitch(t, n));
                self.voices.push(Voice {
                    frames: r.frames.iter().map(|f| [f.left, f.right]).collect(),
                    rate: r.sample_rate,
                    at: 0.0,
                });
            }
        }
    }

    /// Render exactly the audio for frame number `frame` (so sound and picture never drift).
    pub fn render_frame(&mut self, frame: usize) {
        let want = ((frame + 1) as f64 * RATE as f64 / self.fps as f64).round() as usize;
        let info = kira::info::MockInfoBuilder::new().build();
        let mut buf = [kira::Frame::ZERO; 128];
        while self.samples.len() < want {
            let k = (want - self.samples.len()).min(buf.len());
            self.sound.process(&mut buf[..k], 1.0 / RATE as f64, &info);
            for f in &buf[..k] {
                let mut s = [f.left, f.right];
                for v in &mut self.voices {
                    let i = v.at as usize;
                    if i + 1 < v.frames.len() {
                        let u = (v.at - i as f64) as f32;
                        for c in 0..2 {
                            s[c] += v.frames[i][c] * (1.0 - u) + v.frames[i + 1][c] * u;
                        }
                    }
                    v.at += v.rate as f64 / RATE as f64;
                }
                self.samples.push(s);
            }
            self.voices.retain(|v| (v.at as usize) + 1 < v.frames.len());
        }
    }

    pub fn write_wav(&self, path: &str) {
        let n = self.samples.len() as u32 * 4;
        let mut b = Vec::with_capacity(44 + n as usize);
        b.extend(b"RIFF");
        b.extend((36 + n).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(RATE.to_le_bytes());
        b.extend((RATE * 4).to_le_bytes());
        b.extend(4u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend(n.to_le_bytes());
        for s in &self.samples {
            for v in s {
                b.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
        }
        std::fs::write(path, b).expect("write the soundtrack");
    }
}
