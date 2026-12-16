//! Runs the rewrites of port/src against the originals while the bot plays.
//! Usage: natcheck ROM_PREFIX SECONDS [SEED...] [only=NAME,NAME] [swap [noise=HEX] | fuzz]   (a seed: a number, "v" after it for two players, "m" for special moves)
//! Each time the game enters a rewritten function, the original is run to its return, its
//! effects are noted and taken back, and the rewrite is run from the same state. Registers,
//! memory and hardware accesses must agree; the game then goes on as if nothing had happened.
//! swap: the rewrite's effects are kept instead (for the time the original takes, if no interrupt
//! comes in it), with noise in the registers the original leaves rubbish in, and every picture is compared
//! with an untouched run's, as is what goes to the sound chip if there is a sound.bin. noise= limits that to some registers (bits as in lib.rs; 20000: the flags).
//! fuzz: each call is also tried with some of the memory it reads changed, to get into branches
//! that play does not reach. The addresses of the original's instructions that ran go to build/cov.txt.
use m68k::Cpu;
use ssf2t::board::{Board, Journal, LINES};
use ssf2t::bot::Bot;
use ssf2t_port::{all, vars::{obj, CAMERA1, CAMERA2, CAMERA3, G, SCRATCH, SOUND_QUEUE, STAGE, TEXT, TILES_LEFT}, Ctx, Entry, BYTE_D2, BYTE_D3, ZF};
use ssf2t::{sound::Sound, video::Video};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const FLAGS: u32 = 0x2_0000;
static NOISE: AtomicU32 = AtomicU32::new(!0);

#[derive(Clone, Default)]
struct Tally {
    called: u64,
    lost: u64,
    bad: u64,
    /// Calls where the rewrite took the original's place.
    kept: u64,
    first: String,
    /// Trials with changed memory, and the first difference in one.
    tried: u64,
    bad_tried: u64,
    first_tried: String,
}

struct Machine {
    c: Cpu,
    b: Board,
    /// One bit per known instruction (PREFIX.ins, from the decomp's tools/flow.py); empty: not known.
    ins: std::sync::Arc<Vec<bool>>,
}

/// Functions that play reaches seldom or never, with one that gets the same arguments: at its
/// calls they are tried too.
const STAND_INS: [(&str, &str); 12] = [
    ("draw_frame", "draw_frame_no_fighters"),
    ("draw_frame", "redraw_frame_no_fighters"),
    ("draw_frame", "redraw_frame"),
    ("draw_frame", "draw_frame_few"),
    ("draw_frame", "redraw_frame_few"),
    ("draw_frame", "draw_frame_text"),
    ("draw_all", "draw_no_fighters"),
    ("draw_all", "draw_few"),
    ("draw_list_8_2", "draw_text"),
    ("draw_list_8_2", "draw_list_4_2"),
    ("draw_list_8_2", "draw_list_6_4"),
    ("draw_fighters", "draw_15a2"),
];

const REGS: [&str; 16] = ["d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7", "a0", "a1", "a2", "a3", "a4", "a5", "a6", "sp"];

/// What one call did, both ways. The machine is as it was before.
struct Outcome {
    /// The original did not return.
    lost: bool,
    errs: Vec<String>,
    orig: Journal,
    /// The processor after the original.
    end: Cpu,
    ret: u32,
}

/// Below the stack pointer everything is dead.
fn dead(a: u32, sp: u32) -> bool {
    // The interrupts' stack pointer has its upper byte set.
    let sp = sp & 0xff_ffff;
    a < sp && a >= sp.wrapping_sub(0x400) || SCRATCH.iter().any(|&(x, y)| (x..y).contains(&a))
}

/// `cov`: counts the original's instructions, and has the memory it reads noted. `known`: a run
/// that touches hardware not in this list, writes to ROM or runs what is not code has gone wild, and does not count.
fn compare(m: &mut Machine, e: &Entry, mut cov: Option<&mut Vec<u32>>, known: Option<&[u32]>) -> Outcome {
    for (n, bit) in [(2, BYTE_D2), (3, BYTE_D3)] { if e.junk & bit != 0 { m.c.d[n] &= 0xff } }
    let start = m.c.clone();
    let sp = start.a[7];
    let ret = (m.b.peek(sp) as u32) << 16 | m.b.peek(sp + 2) as u32;
    m.b.journal = Some(Journal { reads: cov.is_some().then(Vec::new), ..Default::default() });
    m.c.irq = 0;
    let mut back = false;
    for _ in 0..400_000 {
        if m.c.pc == ret && m.c.a[7] == sp.wrapping_add(4) {
            back = true;
            break;
        }
        if known.is_some() && !m.ins.is_empty() && !m.ins[m.c.pc as usize / 2 & 0x1f_ffff] { break }
        if let Some(n) = cov.as_mut().and_then(|v| v.get_mut(m.c.pc as usize / 2)) { *n += 1 }
        // A task switch leaves the function in a way that cannot be followed here.
        if m.c.step(&mut m.b).is_err() || m.c.stopped { break }
    }
    let end = std::mem::replace(&mut m.c, start);
    let mut left: Vec<(u32, u16)> = vec![];
    if back {
        let mut at: Vec<u32> = m.b.journal.as_ref().unwrap().undo.iter().map(|w| w.0).filter(|&a| !dead(a, sp)).collect();
        at.sort_unstable();
        at.dedup();
        left = at.into_iter().map(|a| (a, m.b.peek(a))).collect();
    }
    let orig = m.b.roll_back();
    if let Some(k) = known {
        back &= orig.seen.iter().map(|x| x.0).chain(orig.out.iter().map(|x| x.0)).all(|a| k.contains(&a));
    }
    if !back { return Outcome { lost: true, errs: vec![], orig, end, ret } }
    let before = m.c.clone();
    m.b.journal = Some(Journal { replay: Some(orig.seen.clone().into_iter()), ..Default::default() });
    let mut x = Ctx { c: &mut m.c, b: &mut m.b, lost: false, deep: false };
    (e.run)(&mut x);
    let lost = x.lost;
    let mut errs = vec![];
    let (was, want, mut got) = (regs(&before), regs(&end), regs(&m.c));
    got[15] = got[15].wrapping_add(4);
    for i in 0..16 {
        if e.junk >> i & 1 == 0 && got[i] != want[i] { errs.push(format!("{} {:X}, original {:X} (was {:X})", REGS[i], got[i], want[i], was[i])) }
    }
    if e.junk & ZF != 0 && (m.c.sr ^ end.sr) & m68k::Z != 0 { errs.push(format!("Z flag, original {}", end.sr >> 2 & 1)) }
    for &(a, v) in &left {
        let g = m.b.peek(a);
        if g != v { errs.push(format!("[{a:06X}] {g:04X}, original {v:04X}")) }
    }
    let mut firsts = std::collections::BTreeMap::new();
    for &(a, old) in &m.b.journal.as_ref().unwrap().undo { firsts.entry(a).or_insert(old); }
    for (a, old) in firsts {
        if !dead(a, sp) && left.binary_search_by_key(&a, |w| w.0).is_err() {
            let g = m.b.peek(a);
            if g != old { errs.push(format!("[{a:06X}] {g:04X}, original leaves {old:04X}")) }
        }
    }
    let mine = m.b.roll_back();
    if mine.out != orig.out { errs.push(format!("hardware writes {:X?}, original {:X?}", mine.out, orig.out)) }
    if let Some(a) = mine.strayed { errs.push(format!("hardware read {a:06X} out of turn")) }
    if mine.replay.is_some_and(|r| r.len() > 0) { errs.push("fewer hardware reads".into()) }
    if lost { errs.push("a called original did not return".into()) }
    errs.truncate(8);
    m.c = before;
    Outcome { lost: false, errs, orig, end, ret }
}

fn regs(c: &Cpu) -> [u32; 16] {
    std::array::from_fn(|i| if i < 8 { c.d[i] } else { c.a[i - 8] })
}

fn next(noise: &mut u32) -> u32 {
    *noise = noise.wrapping_mul(0x41c6_4e6d).wrapping_add(0x3039);
    *noise ^ *noise >> 13
}

/// Checks one call. `keep`: leave the rewrite's effects in place.
fn check(m: &mut Machine, e: &Entry, t: &mut Tally, keep: bool, noise: &mut u32, cov: Option<&mut Vec<u32>>) {
    t.called += 1;
    let mut cov = cov.filter(|_| t.tried < 40_000 && (t.called < 2000 || t.called % 16 == 0));
    let r = compare(m, e, cov.as_deref_mut(), None);
    if r.lost {
        t.lost += 1;
        return;
    }
    if !r.errs.is_empty() {
        t.bad += 1;
        if t.first.is_empty() { t.first = format!("from {:06X}, frame {}: {}", r.ret, m.b.frame(), r.errs.join("; ")) }
    }
    if let Some(v) = cov { fuzz(m, e, t, noise, v, &r) }
    // Hardware accesses cannot be made twice, and an interrupt would find the work finished that
    // the original is still at: such calls stay the original's.
    if !keep || !m.b.quiet_until(r.end.cycles) || !r.orig.seen.is_empty() || !r.orig.out.is_empty() { return }
    t.kept += 1;
    let was = regs(&m.c);
    (e.run)(&mut Ctx { c: &mut m.c, b: &mut m.b, lost: false, deep: true });
    let want = regs(&r.end);
    for i in 0..15 {
        if e.junk & NOISE.load(Relaxed) & 1 << i != 0 && want[i] != was[i] {
            let v = next(noise);
            if i < 8 { m.c.d[i] = v } else { m.c.a[i - 8] = v }
        }
    }
    let z = if e.junk & ZF != 0 { m68k::Z } else { 0 };
    if NOISE.load(Relaxed) & FLAGS != 0 { m.c.sr = m.c.sr & (z | 0xffe0) | *noise as u16 >> 5 & 0x1f & !z }
    m.c.a[7] = m.c.a[7].wrapping_add(4);
    m.c.pc = r.ret;
    m.c.cycles = r.end.cycles;
}

/// Tries a call again with changes to what it read in `r`.
fn fuzz(m: &mut Machine, e: &Entry, t: &mut Tally, noise: &mut u32, cov: &mut Vec<u32>, r: &Outcome) {
    let sp = m.c.a[7];
    let reads = r.orig.reads.as_ref().unwrap();
    let mut at: Vec<u32> = vec![];
    for (i, &a) in reads.iter().enumerate() {
        let (a, v) = (a & !1, m.b.peek(a));
        // Half of a pointer: no use in changing those.
        let high = |v: u16| (1..0x40).contains(&v) || v == 0xff || v == 0x70 || v == 0xffff || (0x90..0x93).contains(&v);
        let long = reads.get(i + 1).is_some_and(|&b| b & !1 == a + 2) && high(v);
        let low = i > 0 && reads[i - 1] & !1 == a.wrapping_sub(2) && high(m.b.peek(a - 2));
        if !long && !low && !dead(a, sp) && !(sp..sp + 4).contains(&a) { at.push(a) }
    }
    at.sort_unstable();
    at.dedup();
    if at.is_empty() { return }
    let known: Vec<u32> = r.orig.seen.iter().map(|x| x.0).chain(r.orig.out.iter().map(|x| x.0)).chain([0x80_40e0]).collect();
    for _ in 0..if CAMERA_WAYS.contains(&e.name) || SCROLL_WAYS.contains(&e.name) { 0 } else { 4 } {
        let mut was = vec![];
        for _ in 0..1 + next(noise) % 3 {
            let a = at[next(noise) as usize % at.len()];
            let (old, n) = (m.b.peek(a), next(noise));
            let shift = n >> 4 & 8;
            let byte = old >> shift & 0xff;
            let new = match n & 15 {
                0..5 => 0,
                5..7 => 1,
                7 => 0xff,
                8 => 0x80,
                9 => byte + 1,
                10 => byte.wrapping_sub(1),
                11 => byte ^ 1 << (n >> 8 & 7),
                12 => (n >> 8 & 15) as u16,
                _ => n as u16 >> 8,
            } & 0xff;
            was.push((a, old));
            m.b.poke(a, old & !(0xff << shift) | new << shift);
        }
        attempt(m, e, t, cov, &known, was);
    }
    for _ in 0..4 {
        let was = made_up(m, e.name, noise);
        if was.is_empty() { return }
        attempt(m, e, t, cov, &known, was);
    }
}

/// Compares in a changed state, then puts back what was changed.
fn attempt(m: &mut Machine, e: &Entry, t: &mut Tally, cov: &mut Vec<u32>, known: &[u32], was: Vec<(u32, u16)>) {
    let o = compare(m, e, Some(cov), Some(known));
    if !o.lost {
        t.tried += 1;
        if !o.errs.is_empty() {
            t.bad_tried += 1;
            if t.first_tried.is_empty() {
                let set: Vec<_> = was.iter().map(|&(a, v)| format!("[{a:06X}] {v:04X}>{:04X}", m.b.peek(a))).collect();
                t.first_tried = format!("from {:06X}, frame {}, {}: {}", o.ret, m.b.frame(), set.join(" "), o.errs.join("; "));
            }
        }
    }
    for &(a, v) in was.iter().rev() { m.b.poke(a, v) }
}

/// These jump by what they read, so they only get invented stages and camera modes that exist.
const SCROLL_WAYS: [&str; 2] = ["scroll_copies", "raster_scroll"];
const CAMERA_WAYS: [&str; 5] = ["cameras_frame", "camera1_frame", "camera3_frame", "floor", "floor_frame"];

/// Invented data for the functions that read pictures and texts, put into graphics RAM: ROM
/// data uses only some of what the original understands. What was there before.
fn made_up(m: &mut Machine, name: &str, noise: &mut u32) -> Vec<(u32, u16)> {
    const PLACE: u32 = 0x92_d000;
    let mut was = vec![];
    let mut set = |b: &mut Board, a: u32, v: u16| {
        was.push((a, b.peek(a)));
        b.poke(a, v);
    };
    let mut n = |below: u32| (next(noise) >> 3) % below;
    if SCROLL_WAYS.contains(&name) {
        for (a, v) in [(G + 0xcb0, n(16)), (G + 0x2de, n(2) << 8), (G + 0x342, 1), (CAMERA2, n(2) << 8), (G + 0x94, n(2) << 7)] {
            set(&mut m.b, a, v as u16);
        }
        return was;
    }
    if CAMERA_WAYS.contains(&name) {
        // Any stage, and any way for the cameras to go.
        set(&mut m.b, STAGE, n(16) as u16);
        for (camera, x_ways, y_ways) in [(CAMERA1, 4, 10), (CAMERA3, 2, 8)] {
            let v = n(x_ways) << 9 | n(y_ways) << 1;
            set(&mut m.b, camera + 0x2a, v as u16);
        }
        set(&mut m.b, CAMERA1 + 4, (n(3) << 9) as u16);
        for a in [CAMERA1, CAMERA2, CAMERA3] {
            set(&mut m.b, a + obj::X, n(0x400) as u16);
            set(&mut m.b, a + obj::Y, n(0x300) as u16);
        }
        set(&mut m.b, CAMERA2 + 0x32, (n(9) as u16).wrapping_sub(4));
        return was;
    }
    if name == "draw_text" {
        let mut text = vec![0x20, 0x80];
        for _ in 0..n(30) {
            match n(8) {
                0 => text.extend([0x7c, n(0x180) as u16, n(0x100) as u16]),
                1 | 2 => text.extend([0x7e, n(8) as u16]),
                3 | 4 => text.push(n(0x1e) as u16 * 2),
                _ => text.push(0x80 + n(0xff00) as u16),
            }
        }
        text.push(0x7f);
        for (i, v) in text.into_iter().enumerate() { set(&mut m.b, PLACE + 2 * i as u32, v) }
        set(&mut m.b, TEXT, 0x100);
        set(&mut m.b, TEXT + obj::ANIM, (PLACE >> 16) as u16);
        set(&mut m.b, TEXT + obj::ANIM + 2, PLACE as u16);
        if n(3) == 0 { set(&mut m.b, TILES_LEFT, n(12) as u16) }
        return was;
    }
    if name != "draw_object" && name != "draw_overlay" { return was }
    let o = m.c.a[1] & 0xff_ffff;
    if o < 0xff_0000 { return was }
    let [frame, pic] = [0, 0x100].map(|x| PLACE + x);
    let old = (m.b.peek(o + obj::ANIM) as u32) << 16 | m.b.peek(o + obj::ANIM + 2) as u32;
    let count = 1 + n(12) as u16;
    let each = n(2) == 0;
    let mut v = vec![count | (each as u16) << 15, n(0x100) as u16, n(0x80) as u16];
    if n(4) == 0 { v[1] |= (n(0x100) as u16) << 8 }
    if n(4) == 0 && name == "draw_object" { v.push(0x3fff) }
    v.extend([n(0x100) as u16, n(0x100) as u16]);
    for _ in 0..count * 2 + 4 {
        match n(10) {
            0 => v.extend(if each { vec![0, 0] } else { vec![0] }),
            1 => v.extend([0xf200, n(0x400) as u16, n(0x400) as u16]),
            2 => v.push(0xff00 | n(6) as u16),
            3 => {
                v.extend([0xf000, (n(0x100) as u16) << 8, 1 + n(0x8000) as u16]);
                if each { v.push(n(0x100) as u16) }
                v.push(n(4) as u16);
            }
            _ => {
                v.push(1 + n(0x8000) as u16);
                if each { v.push(n(0x100) as u16) }
            }
        }
    }
    for (i, x) in v.into_iter().enumerate() { set(&mut m.b, pic + 2 * i as u32, x) }
    for i in 0..12 {
        let x = m68k::Bus::read16(&mut m.b, old + 2 * i);
        set(&mut m.b, frame + 2 * i, x);
    }
    set(&mut m.b, frame + 4, (pic >> 16) as u16);
    set(&mut m.b, frame + 6, pic as u16);
    set(&mut m.b, frame + 0x12, n(4) as u16);
    set(&mut m.b, frame + 0x14, n(0x10000) as u16);
    set(&mut m.b, o + obj::ANIM, (frame >> 16) as u16);
    set(&mut m.b, o + obj::ANIM + 2, frame as u16);
    set(&mut m.b, o + obj::FLIP, (n(4) << 8 | [0, 0, 1, 0xff][n(4) as usize]) as u16);
    set(&mut m.b, o + obj::PALETTE, n(0x20) as u16);
    set(&mut m.b, o + 0x10, n(0x100) as u16);
    set(&mut m.b, o + obj::TYPE, [0x100, 0x8f00][n(2) as usize]);
    if n(3) == 0 { set(&mut m.b, TILES_LEFT, n(12) as u16) }
    if name == "draw_overlay" {
        let x = [0, 0x100][n(2) as usize];
        set(&mut m.b, o, 0x101);
        set(&mut m.b, o + 0x1a2, 0x100);
        set(&mut m.b, o + 0x14c, 0x100);
        set(&mut m.b, o + 0x1a4, n(0x100) as u16);
        set(&mut m.b, o + 0x1a6, n(0x100) as u16);
        set(&mut m.b, o + 0x1a8, (pic >> 16) as u16);
        set(&mut m.b, o + 0x1aa, pic as u16);
        set(&mut m.b, o + obj::PLAYER2 - 1, x >> 8);
        set(&mut m.b, o + obj::CHARACTER - 1, n(17) as u16);
    } else {
        set(&mut m.b, o + obj::KIND, [0, 0x400][n(2) as usize]);
    }
    was
}

struct Report {
    tally: Vec<Tally>,
    frames: u64,
    differ: Option<u64>,
    /// Where memory differed then, and since which frame.
    ram: String,
    /// Writes to the sound chip compared, how many were not the same, and the frame of the first.
    sound: (usize, usize, u64),
    cov: Vec<u32>,
}

fn run(prefix: &str, seconds: f64, seed: &str, entries: &[&'static Entry], swap: bool, fuzz: bool) -> Report {
    let mut ins = vec![];
    if let Ok(v) = std::fs::read_to_string(format!("{prefix}.ins")) {
        ins = vec![false; 0x20_0000];
        for l in v.lines() { ins[usize::from_str_radix(l, 16).unwrap() / 2] = true }
    }
    let ins = std::sync::Arc::new(ins);
    let machine = || {
        let mut b = Board::load(prefix).unwrap();
        if swap {
            let dir = prefix.rsplit_once('/').map_or(".", |p| p.0);
            b.video = Some(Video::load(&format!("{dir}/gfx.bin")).unwrap());
            if let Ok(mut s) = Sound::load(&format!("{dir}/sound.bin")) {
                s.writes();
                b.add_sound(s);
            }
        }
        let mut c = Cpu::new();
        c.reset(&mut b);
        Machine { c, b, ins: ins.clone() }
    };
    let bot = || Bot::named(seed);
    let (mut m, mut bot1) = (machine(), bot());
    let mut plain = swap.then(|| (machine(), bot()));
    let mut at = vec![0u16; 0x20_0000];
    for (i, e) in entries.iter().enumerate() { at[e.at as usize / 2] = i as u16 + 1 }
    let mut tally = vec![Tally::default(); entries.len()];
    let mut cov = if fuzz { vec![0u32; 0x20_0000] } else { vec![] };
    let others: Vec<Vec<(usize, &Entry)>> = entries.iter().map(|e| {
        STAND_INS.iter().filter(|x| fuzz && x.0 == e.name).filter_map(|x| entries.iter().enumerate().find(|f| f.1.name == x.1).map(|f| (f.0, *f.1))).collect()
    }).collect();
    let frames = (seconds * 15625.0 / LINES as f64) as u64;
    let (mut frame, mut noise, mut differ) = (0, 1, None);
    // What went to the sound chip and has not been compared yet, for each register.
    let mut chip: Vec<[VecDeque<u16>; 2]> = vec![Default::default(); 256];
    let mut sound = (0, 0, 0);
    // Since which frame each word of memory outside of the stacks has differed from the plain run's.
    let mut since = vec![0; if swap { 0x8000 } else { 0 }];
    let mut ram = String::new();
    while frame < frames {
        if m.b.frame() != frame {
            frame = m.b.frame();
            if let Some((p, pb)) = &mut plain {
                while p.b.frame() != frame { p.b.step(&mut p.c).unwrap() }
                for (i, at) in since.iter_mut().enumerate().take(0x7f00).skip(0x900) {
                    let a = 0xff_0000 + 2 * i as u32;
                    let same = m.b.peek(a) == p.b.peek(a) || (SOUND_QUEUE..SOUND_QUEUE + 0x1000).contains(&a) || SCRATCH.iter().any(|&(x, y)| (x..y).contains(&a));
                    if same { *at = 0 } else if *at == 0 { *at = frame }
                }
                if p.b.video.as_ref().unwrap().frame != m.b.video.as_ref().unwrap().frame {
                    differ = Some(frame);
                    let mut first: Vec<_> = since.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, &f)| (f, 0xff_0000 + 2 * i as u32)).collect();
                    first.sort();
                    let v: Vec<_> = first.iter().take(24).map(|&(f, a)| format!("{f}: [{a:06X}] {:04X}, plain {:04X}", m.b.peek(a), p.b.peek(a))).collect();
                    let mut v = v;
                    for a in (0x70_0000..0x71_0000).chain(0x90_0000..0x93_0000).step_by(2) {
                        let (x, y) = (m.b.peek(a), p.b.peek(a));
                        if x != y && v.len() < 48 { v.push(format!("[{a:06X}] {x:04X}, plain {y:04X}")) }
                    }
                    ram = v.join("; ");
                    break;
                }
                p.b.inputs = pb.inputs(frame);
                for (i, b) in [&mut m.b, &mut p.b].into_iter().enumerate() {
                    let Some(s) = &mut b.sound else { continue };
                    s.take();
                    for (_, r, v) in s.writes() { chip[r as usize][i].push_back(v) }
                }
                for [x, y] in &mut chip {
                    let n = x.len().min(y.len());
                    sound.0 += n;
                    let bad = x.drain(..n).zip(y.drain(..n)).filter(|(a, b)| a != b).count();
                    if bad > 0 && sound.1 == 0 { sound.2 = frame }
                    sound.1 += bad;
                }
            }
            m.b.inputs = bot1.inputs(frame);
        }
        m.b.step(&mut m.c).unwrap();
        if let Some(&i) = at.get(m.c.pc as usize / 2) {
            // Outside of tasks and interrupts (power-on) a5 is not the game's.
            if i != 0 && m.c.a[5] & 0xff_ffff == G {
                let i = i as usize - 1;
                for &(j, e) in &others[i] {
                    let pc = m.c.pc;
                    m.c.pc = e.at;
                    check(&mut m, e, &mut tally[j], false, &mut noise, Some(&mut cov));
                    m.c.pc = pc;
                }
                check(&mut m, entries[i], &mut tally[i], swap, &mut noise, fuzz.then_some(&mut cov));
            }
        }
    }
    Report { tally, frames: frame, differ, ram, sound, cov }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let mut only = None;
    a.retain(|s| match s.strip_prefix("noise=") {
        Some(n) => {
            NOISE.store(u32::from_str_radix(n, 16).expect("hex"), Relaxed);
            false
        }
        None => true,
    });
    let (mut swap, mut fuzz) = (false, false);
    a.retain(|s| match s.strip_prefix("only=") {
        Some(n) => {
            only = Some(n.split(',').map(String::from).collect::<Vec<_>>());
            false
        }
        None if s == "swap" => {
            swap = true;
            false
        }
        None if s == "fuzz" => {
            fuzz = true;
            false
        }
        None => true,
    });
    let entries: Vec<&'static Entry> = all().filter(|e| only.as_ref().is_none_or(|o| o.iter().any(|n| n == e.name))).collect();
    let seeds: Vec<String> = if a.len() > 2 { a[2..].to_vec() } else { vec!["1".into()] };
    let runs: Vec<_> = seeds.into_iter().map(|s| {
        let (p, t, e) = (a[0].clone(), a[1].parse().unwrap(), entries.clone());
        (s.clone(), std::thread::spawn(move || run(&p, t, &s, &e, swap, fuzz)))
    }).collect();
    let mut sum = vec![Tally::default(); entries.len()];
    let mut failed = false;
    let mut cov = vec![0u32; if fuzz { 0x20_0000 } else { 0 }];
    for (s, r) in runs {
        let r = r.join().unwrap();
        for (x, y) in cov.iter_mut().zip(&r.cov) { *x = x.saturating_add(*y) }
        for (x, y) in sum.iter_mut().zip(r.tally) {
            x.called += y.called;
            x.lost += y.lost;
            x.bad += y.bad;
            x.kept += y.kept;
            if x.first.is_empty() && !y.first.is_empty() { x.first = format!("seed {s}, {}", y.first) }
            x.tried += y.tried;
            x.bad_tried += y.bad_tried;
            if x.first_tried.is_empty() && !y.first_tried.is_empty() { x.first_tried = format!("seed {s}, {}", y.first_tried) }
        }
        if swap {
            match r.differ {
                Some(f) => println!("seed {s}: picture {f} differs from the plain run; memory since {}", r.ram),
                None => println!("seed {s}: {} pictures the same as in the plain run", r.frames),
            }
            if r.sound.0 > 0 { println!("seed {s}: {} writes to the sound chip, {} not the same{}", r.sound.0, r.sound.1, if r.sound.1 > 0 { format!(", the first at frame {}", r.sound.2) } else { String::new() }) }
            failed |= r.differ.is_some() || r.sound.1 * 20 > r.sound.0;
        }
    }
    for (e, t) in entries.iter().zip(&sum) {
        let more = match (swap, fuzz) {
            (true, _) => format!(" {:9} kept", t.kept),
            (_, true) => format!(" {:6} tries {:5} bad", t.tried, t.bad_tried),
            _ => String::new(),
        };
        println!("{:06X} {:28} {:9} calls {:6} lost {:6} bad{more} {}", e.at, e.name, t.called, t.lost, t.bad, t.first);
        if t.bad_tried > 0 { println!("       {}", t.first_tried) }
        failed |= t.bad > 0;
    }
    if fuzz {
        let out: String = cov.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, n)| format!("{:06X} {n}\n", i * 2)).collect();
        std::fs::write(format!("{}/cov.txt", a[0].rsplit_once('/').map_or(".", |p| p.0)), out).unwrap();
    }
    let (called, bad) = (sum.iter().filter(|t| t.called > t.lost).count(), sum.iter().filter(|t| t.bad > 0).count());
    println!("{} rewrites: {called} checked, {} not reached, {bad} with differences", entries.len(), entries.len() - called);
    std::process::exit(failed as i32);
}
