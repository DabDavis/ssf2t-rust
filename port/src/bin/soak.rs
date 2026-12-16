//! Runs the game with the rewrites in place, as `play` does, next to the original alone.
//! Usage: soak ROM_PREFIX SECONDS [SEED]   (a seed ending in "v": two players)
//! SHOTS=N writes both pictures of every Nth frame to build/shotNNNNNN.ppm, the rewrites' on top.
//! With a sound.bin next to ROM_PREFIX it plays the sound too, and prints how much there was.
//! The rewrites take no time, so the two part ways where the original was too slow for a frame;
//! what is printed is when, and how the work is divided.
use ssf2t::{board::{Board, LINES}, bot::Bot, qsound::RATE, sound::Sound, video::Video};
use ssf2t_port::game::Game;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let frames = (a[1].parse::<f64>().unwrap() * 15625.0 / LINES as f64) as u64;
    let seed = a.get(2).map_or("1", |s| s);
    let dir = a[0].rsplit_once('/').map_or(".", |p| p.0);
    let start = |rewrites| {
        let mut b = Board::load(&a[0]).unwrap();
        b.video = Some(Video::load(&format!("{dir}/gfx.bin")).unwrap());
        if let Ok(mut s) = Sound::load(&format!("{dir}/sound.bin")) {
            s.writes();
            b.add_sound(s);
        }
        let mut g = Game::new(b);
        g.rewrites = rewrites;
        (g, Bot::new(seed.trim_end_matches('v').parse().unwrap(), seed.ends_with('v')), std::time::Duration::ZERO, (0, 0.0))
    };
    let mut runs = [start(true), start(false)];
    let (mut same, mut first) = (0, None);
    for f in 1..=frames {
        for (g, bot, t, loud) in &mut runs {
            let t0 = std::time::Instant::now();
            while g.b.frame() < f { g.step().unwrap() }
            if let Some(s) = &mut g.b.sound {
                loud.0 += s.writes().len();
                loud.1 += s.take().iter().flatten().map(|&v| (v as f64).powi(2)).sum::<f64>();
            }
            *t += t0.elapsed();
            g.b.inputs = bot.inputs(f);
        }
        let [x, y] = [0, 1].map(|i| &runs[i].0.b.video.as_ref().unwrap().frame);
        if std::env::var("SHOTS").is_ok_and(|n| f % n.parse::<u64>().unwrap() == 0) {
            let all: Vec<u8> = x.iter().chain(y).flat_map(|p| p.to_be_bytes()[1..].to_vec()).collect();
            std::fs::write(format!("build/shot{f:06}.ppm"), [format!("P6 384 {} 255\n", x.len() / 192).into_bytes(), all].concat()).unwrap();
        }
        if x == y { same += 1 } else { first.get_or_insert(f); }
    }
    println!("{same} of {frames} pictures the same{}", first.map_or(String::new(), |f| format!(", the first other one is {f}")));
    for ((g, _, t, (writes, sum)), what) in runs.iter().zip(["with rewrites", "original"]) {
        let loud = (sum / (2.0 * RATE * LINES as f64 * 64e-6 * frames as f64)).sqrt();
        println!("{what}: {writes} writes to the sound chip, loudness {loud:.0}");
        println!("{what}: {} rewrites, {} instructions, {:.2} ms a frame, unknown accesses {:X?}", g.ran.0, g.ran.1, t.as_secs_f64() * 1e3 / frames as f64, g.b.unknown);
    }
}
