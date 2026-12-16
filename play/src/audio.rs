//! The game's sound to the sound card. The card asks for samples in its own time and at its own rate; what is
//! waiting is played a little faster or slower to keep about LEAD of it in hand.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Seconds of sound kept waiting.
const LEAD: f64 = 0.05;
/// Samples the filter looks at for each made.
const TAPS: usize = 16;
const PHASES: usize = 256;

type Queue = Arc<Mutex<VecDeque<[i16; 2]>>>;

pub struct Audio {
    queue: Queue,
    _stream: cpal::Stream,
    pub name: String,
}

struct Mixer {
    queue: Queue,
    /// Game samples a second, and the same for each of the card's.
    rate: f64,
    step: f64,
    /// Windowed sinc, TAPS for each of PHASES places between two samples.
    filter: Vec<f32>,
    window: [[f32; 2]; TAPS],
    at: f64,
    /// Nothing to play: wait until there is LEAD again.
    dry: bool,
    /// Smoothed length of the queue.
    level: f64,
}

impl Mixer {
    fn new(queue: Queue, rate: f64, hz: f64) -> Mixer {
        Mixer { queue, rate, step: rate / hz, filter: sinc(), window: [[0.0; 2]; TAPS], at: 0.0, dry: true, level: 0.0 }
    }
    fn fill<T: SizedSample + FromSample<f32>>(&mut self, out: &mut [T], channels: usize) {
        let mut q = self.queue.lock().unwrap();
        let lead = LEAD * self.rate;
        // After a stall or fast forward: drop what would come too late.
        if q.len() as f64 > lead * 4.0 { let n = q.len() - lead as usize; q.drain(..n); self.level = lead }
        if self.dry && q.len() as f64 >= lead { (self.dry, self.level) = (false, lead) }
        self.level += (q.len() as f64 - self.level) * 0.05;
        let step = self.step * (1.0 + ((self.level - lead) / lead * 0.01).clamp(-0.01, 0.01));
        for frame in out.chunks_mut(channels) {
            let mut v = [0.0; 2];
            if !self.dry {
                self.at += step;
                while self.at >= 1.0 {
                    self.at -= 1.0;
                    self.window.rotate_left(1);
                    let s = q.pop_front();
                    self.dry |= s.is_none();
                    self.window[TAPS - 1] = s.unwrap_or_default().map(|v| v as f32 / 32768.0);
                }
                let f = &self.filter[(self.at * PHASES as f64) as usize * TAPS..][..TAPS];
                for (s, f) in self.window.iter().zip(f) { for c in 0..2 { v[c] += s[c] * f } }
            }
            for (c, o) in frame.iter_mut().enumerate() {
                let x = if channels == 1 { (v[0] + v[1]) / 2.0 } else { v.get(c).copied().unwrap_or(0.0) };
                *o = T::from_sample(x.clamp(-1.0, 1.0));
            }
        }
    }
}

fn sinc() -> Vec<f32> {
    let pi = std::f64::consts::PI;
    (0..PHASES).flat_map(|p| {
        let t: Vec<f64> = (0..TAPS).map(|i| {
            // The sample wanted lies between the middle two.
            let x = i as f64 - (TAPS / 2 - 1) as f64 - p as f64 / PHASES as f64;
            let w = (x / (TAPS / 2) as f64 * pi / 2.0).cos().max(0.0).powi(2);
            if x.abs() < 1e-9 { 1.0 } else { (pi * x).sin() / (pi * x) * w }
        }).collect();
        let sum: f64 = t.iter().sum();
        t.into_iter().map(move |v| (v / sum) as f32)
    }).collect()
}

impl Audio {
    pub fn new(rate: f64) -> Result<Audio, String> {
        let device = cpal::default_host().default_output_device().ok_or("no sound card")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let queue = Queue::default();
        let (hz, channels) = (config.sample_rate(), config.channels() as usize);
        let mixer = Mixer::new(queue.clone(), rate, hz as f64);
        fn open<T: SizedSample + FromSample<f32>>(d: &cpal::Device, c: cpal::StreamConfig, mut m: Mixer) -> Result<cpal::Stream, cpal::Error> {
            let channels = c.channels as usize;
            d.build_output_stream(c, move |out: &mut [T], _| m.fill(out, channels), |e| eprintln!("sound: {e}"), None)
        }
        let format = config.sample_format();
        let c = config.into();
        let stream = match format {
            SampleFormat::F32 => open::<f32>(&device, c, mixer),
            SampleFormat::I16 => open::<i16>(&device, c, mixer),
            SampleFormat::I32 => open::<i32>(&device, c, mixer),
            SampleFormat::U16 => open::<u16>(&device, c, mixer),
            f => return Err(format!("samples in {f} are not supported")),
        }.map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio { queue, _stream: stream, name: format!("{hz} Hz, {channels} channels, {format}") })
    }
    pub fn push(&self, s: Vec<[i16; 2]>) {
        self.queue.lock().unwrap().extend(s);
    }
    /// Seconds waiting to be played.
    pub fn waiting(&self, rate: f64) -> f64 {
        self.queue.lock().unwrap().len() as f64 / rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone made in the game's frames at 60 Hz (0.6% fast) comes out whole, at any rate of the card.
    #[test]
    fn tone() {
        let rate = 24038.46;
        for (hz, block) in [(48000.0, 1024), (44100.0, 441), (96000.0, 2048)] {
            let queue = Queue::default();
            let mut m = Mixer::new(queue.clone(), rate, hz);
            let (mut out, mut made, mut t) = (vec![], 0, 0.0);
            while t < 20.0 {
                t += block as f64 / hz;
                while (made as f64) < t * rate * 1.006 {
                    queue.lock().unwrap().extend((made..made + 403).map(|i| [(16384.0 * (i as f64 * 0.2).sin()) as i16; 2]));
                    made += 403;
                }
                let mut b = vec![0f32; block * 2];
                m.fill(&mut b, 2);
                out.extend(b.into_iter().step_by(2));
            }
            let late = &out[out.len() / 4..];
            let top = late.chunks(2000).map(|c| c.iter().fold(0f32, |a, v| a.max(v.abs())));
            assert!(top.clone().all(|v| (v - 0.5).abs() < 0.01), "{hz}: {:?}", top.collect::<Vec<_>>());
            let jump = late.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
            let most = 0.5 * 0.2 * (rate * 1.011 / hz) as f32;
            assert!(jump < most * 1.02, "{hz}: a jump of {jump}, at most {most}");
        }
    }
}
