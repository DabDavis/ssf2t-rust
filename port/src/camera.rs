//! The cameras in a fight.
use super::{input::debug_meter, palette::map_blocks, sound::sound_queue, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | A0 | A1 | A2 | A3 | A6;

entries! {
    0x0cc3ee => cameras_frame(JUNK) |c| { debug_meter(c, 4); cameras(c) };
    0x0cc6ea => camera1_frame(JUNK) camera1_frame;
    0x0cc99e => camera3_frame(JUNK) camera3_frame;
    0x0ccb00 => layer1_map(D0 | D1 | A0 | A1) |c| { let s = c.dw(0); layer_map(c, 0, s) };
    0x0ccb70 => layer2_map(D0 | D1 | A0 | A1) |c| { let s = c.dw(0); layer_map(c, 1, s) };
    0x0ccbe0 => layer3_map(D0 | D1 | A0 | A1) |c| { let s = c.dw(0); layer_map(c, 2, s) };
    0x0cdaae => floor(JUNK) floor;
    0x0cc4a6 => camera_frame(D0 | D1 | D2 | D3 | D4 | D5 | D6 | A1 | A2) camera_frame;
    0x0cc4d0 => camera_x(D0 | D1 | D2 | D3 | D4 | D5 | D6 | A1 | A2) |c| { if c.rb(CAMERA2 + 0x2a) == 0 { camera_x(c) } };
    0x0cc61e => camera_y(D0 | D1 | D2) |c| { if c.rb(CAMERA2 + 0x2b) == 0 { camera_y(c) } };
    0x0cdc32 => floor_frame(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | A3) floor_frame;
}

/// How far camera 2 moved in this frame, and the sides it went to.
const WENT_X: u32 = CAMERA2 + 0x30;
const WENT_Y: u32 = CAMERA2 + 0x32;
const SIDE_X: u32 = CAMERA2 + 0x24;
const SIDE_Y: u32 = CAMERA2 + 0x25;

fn camera_frame(c: &mut Ctx) {
    c.ww(WENT_X, 0);
    c.ww(WENT_Y, 0);
    if c.rb(CAMERA2 + 0x42) == 0 {
        if c.rb(CAMERA2 + 0x2a) == 0 { camera_x(c) }
        if c.rb(CAMERA2 + 0x2b) == 0 { camera_y(c) }
    }
    let x = c.rw(CAMERA2 + X).wrapping_sub(0xc0);
    c.ww(G + 0x36, x);
    let y = c.rw(CAMERA2 + Y);
    c.ww(G + 0x38, y);
}

/// Follows the fighters sideways. Close to each other, they may go as far as 40 hex pixels
/// from the edge; further apart, the camera keeps to the middle between them.
fn camera_x(c: &mut Ctx) {
    let [one, two] = [(P1, P2), (P2, P1)].map(|(f, other)| {
        let seen = if c.rb(f + 0x1f5) != 0 { other } else { f };
        let mut x = c.rw(seen + X);
        let mut lead = 0;
        if c.rb(f + 0x2a7) != 0 {
            lead = c.rw(f + 0x2aa);
            if c.rb(f + FLIP) == 0 { lead = lead.wrapping_neg() }
            x = x.wrapping_add(lead);
        }
        (f, x, lead)
    });
    let (l, r) = if two.1 as i16 > one.1 as i16 { (one, two) } else { (two, one) };
    let camera = c.rw(CAMERA2 + X);
    let (wl, wr) = (c.rw(l.0 + WIDTH), c.rw(r.0 + WIDTH));
    let (left, right) = (l.1.wrapping_sub(wl), r.1.wrapping_add(wr));
    let apart = right.wrapping_sub(left);
    let by = if apart < 0x100 {
        let by = right.wrapping_sub(camera).wrapping_sub(0x140);
        if by & 0x8000 == 0 {
            by
        } else {
            let by = left.wrapping_sub(camera).wrapping_sub(0x40);
            if by & 0x8000 == 0 { return }
            by
        }
    } else if apart < 0x180 {
        let (xl, xr) = (c.rw(l.0 + X), c.rw(r.0 + X));
        let sum = xl.wrapping_add(l.2).wrapping_sub(wl).wrapping_add(xr).wrapping_add(r.2).wrapping_add(wr);
        (sum >> 1).wrapping_sub(camera).wrapping_sub(0xc0)
    } else {
        return;
    };
    let (by, beyond, edge, side) = if by & 0x8000 == 0 {
        let (by, edge) = (by.min(6), c.rw(CAMERA_RIGHT));
        (by, edge < camera.wrapping_add(by), edge, 4)
    } else {
        let (by, edge) = (by.max(0xfffa), c.rw(CAMERA_LEFT));
        (by, edge >= camera.wrapping_add(by), edge, 0xc)
    };
    let to = if beyond { edge } else { camera.wrapping_add(by) };
    c.ww(CAMERA2 + X, to);
    c.ww(WENT_X, to.wrapping_sub(camera));
    c.wb(SIDE_X, side);
}

/// Rises an eighth of the height that the higher fighter is above the floor.
fn camera_y(c: &mut Ctx) {
    if c.rb(CAMERA3 + 0x42) != 0 || c.rb(HOLD) != 0 || c.rw(SCREEN_SHAKE) != 0 { return }
    let [a, b] = [P1, P2].map(|f| if c.rb(f + 0x163) != 0 { 0x28 } else { c.rw(f + Y) });
    let camera = c.rw(CAMERA2 + Y);
    let by = (a.max(b).min(0xa8).wrapping_sub(0x28) >> 3).wrapping_sub(camera) as i16;
    let (by, beyond, edge, side) = if by >= 0 {
        let (by, edge) = (if by < 3 { by } else { 2 }, c.rw(CAMERA_TOP));
        (by, edge <= camera.wrapping_add(by as u16), edge, 0)
    } else {
        let (by, edge) = (if by > -3 { by } else { -2 }, c.rw(CAMERA_BOTTOM));
        (by, edge as i16 >= camera.wrapping_add(by as u16) as i16, edge, 8)
    };
    let to = if beyond { edge } else { camera.wrapping_add(by as u16) };
    c.wb(SIDE_Y, side);
    c.ww(CAMERA2 + Y, to);
    c.ww(WENT_Y, to.wrapping_sub(camera));
}

/// The floor's line scroll: four tables take turns, and one is written anew if the camera has
/// moved since it was last used. How a stage's floor leans is up to functions of their own.
fn floor_frame(c: &mut Ctx) {
    const O: u32 = G + 0xfce;
    let v = c.rb(G + 0x2f).wrapping_add(0x10) & 0x30;
    c.wb(G + 0x2f, v);
    let v = c.rw(LINE_SCROLL + 2).wrapping_add(0x1000) & 0x3000;
    c.ww(LINE_SCROLL + 2, v);
    let i = c.rw(O + 0x24);
    let drawn_at = c.code_l(0xc_dc22 + i as u32);
    c.ww(O + 0x24, (i + 4) & 0xc);
    let y = c.rw(CAMERA2 + Y);
    c.ww(O + Y, y);
    c.ww(G + 0x46, y);
    let x = c.rw(CAMERA2 + X);
    let stage = c.rw(STAGE);
    if stage != 0xc && c.rw(drawn_at) == x { return }
    c.ww(drawn_at, x);
    floor_lean(c, stage, x);
}

fn floor(c: &mut Ctx) {
    const O: u32 = G + 0xfce;
    if c.rb(O + 2) != 0 { return floor_frame(c) }
    c.wb(O + 2, 2);
    let stage = 2 * c.rw(STAGE) as u32;
    for (field, table) in [(0xe, 0xc_db04), (0x10, 0xc_db2c), (0x12, 0xc_db54)] {
        let v = c.rw(table + stage);
        c.ww(O + field, v);
    }
    c.ww(G + 0x2e, 0x9200);
    c.wl(LINE_SCROLL, 0x92_1000);
    c.ww(O + 0x24, 0);
    c.ww(O + 0x2c, 0);
}

/// Writes a line scroll table from its middle: a line's x differs from the last one's by `by`
/// (16.16) as long as the floor lasts, and stays the same above it.
struct Lean { at: u32, x: u32, by: u32 }
impl Lean {
    fn put_up(&mut self, c: &mut Ctx) {
        self.at -= 2;
        c.ww(self.at, (self.x >> 16) as u16);
    }
    /// Lines further and further down the floor.
    fn down(&mut self, c: &mut Ctx, n: u32) {
        for _ in 0..n { self.flat_down(c, 1); self.x = self.x.wrapping_sub(self.by) }
    }
    fn flat_down(&mut self, c: &mut Ctx, n: u32) {
        for _ in 0..n { c.ww(self.at, (self.x >> 16) as u16); self.at += 2 }
    }
    fn up(&mut self, c: &mut Ctx, n: u32) {
        for _ in 0..n { self.x = self.x.wrapping_add(self.by); self.put_up(c) }
    }
    /// Up the screen, but leaning the other way: a ceiling.
    fn up_back(&mut self, c: &mut Ctx, n: u32) {
        for _ in 0..n { self.x = self.x.wrapping_sub(self.by); self.put_up(c) }
    }
    fn flat(&mut self, c: &mut Ctx, n: u32) {
        for _ in 0..n { self.put_up(c) }
    }
    /// The x of a line `n` further than this one.
    fn further(&self, n: u32) -> u32 { self.x.wrapping_add(self.by.wrapping_mul(n)) }
}

/// Each stage's floor. Beside the table, two points of it are kept for things that stand there.
fn floor_lean(c: &mut Ctx, stage: u16, x: u16) {
    const O: u32 = G + 0xfce;
    const ONE: u32 = O + 0x14;
    const TWO: u32 = O + 0x18;
    const MIDDLE: u32 = 0xc0_0000;
    let moved = c.rw(O + 0xe).wrapping_sub(x) as i16 as i32;
    let by = (c.rw(O + 0x10) as i16 as i32 * moved) as u32;
    let middle = c.rl(LINE_SCROLL).wrapping_add(c.rw(O + 0x12) as i16 as u32);
    let mut l = Lean { at: middle, x: MIDDLE, by };
    // The floor in front.
    match stage {
        0 => { l.down(c, 12); l.flat_down(c, 12) }
        4 => { l.down(c, 16); c.wl(ONE, l.x); l.flat_down(c, 8) }
        5 | 6 => { l.down(c, 24); c.wl(ONE, l.x) }
        9 => { l.down(c, 24); c.wl(TWO, l.x) }
        12 => { l.down(c, 9); l.flat_down(c, 16) }
        _ => l.down(c, 24),
    }
    let end = l.at;
    l = Lean { at: middle, x: MIDDLE, by };
    match stage {
        0 => {
            l.up(c, 24);
            c.wl(TWO, l.further(32));
            c.wl(end, l.further(40));
            c.wl(ONE, l.further(48));
            l.x = l.further(16);
            l.flat(c, 208);
        }
        1 => {
            l.up(c, 24);
            let one = l.x;
            c.wl(ONE, one);
            l.up(c, 16);
            l.flat(c, 16);
            let two = l.x;
            l.x = one;
            l.flat(c, 5);
            c.wl(TWO, two);
            l.up(c, 15);
            l.x = two;
            l.flat(c, 92);
            l.up_back(c, 64);
        }
        2 => { l.up(c, 24); c.wl(TWO, l.x); l.x = l.further(16); c.wl(ONE, l.x); l.flat(c, 208) }
        3 => { l.up(c, 8); c.wl(TWO, l.x); l.up(c, 18); c.wl(ONE, l.further(16)); l.flat(c, 126); l.up_back(c, 80) }
        4 => { l.up(c, 40); c.wl(TWO, l.x); l.x = l.further(16); l.flat(c, 192) }
        5 => { l.up(c, 40); c.wl(TWO, l.x); l.flat(c, 192) }
        6 => { l.up(c, 34); c.wl(TWO, l.further(32)); l.flat(c, 192) }
        7 => { c.wl(ONE, l.x); l.up(c, 24); c.wl(TWO, l.x); l.up(c, 16); l.flat(c, 192) }
        8 => {
            l.up(c, 8);
            c.wl(ONE, l.x);
            l.up(c, 16);
            c.wl(TWO, l.x);
            l.up(c, 16);
            let top = l.x;
            l.x = l.further(32);
            l.flat(c, 128);
            l.x = top;
            l.up_back(c, 64);
        }
        9 => { l.up(c, 24); c.wl(ONE, l.x); l.flat(c, 208) }
        10 => {
            l.up(c, 13);
            l.flat(c, 11);
            c.wl(TWO, l.further(22));
            l.x = l.further(44);
            c.wl(ONE, l.further(36));
            l.flat(c, 192);
        }
        11 => {
            l.up(c, 4);
            c.wl(ONE, l.x);
            l.up(c, 12);
            l.flat(c, 59);
            c.wl(TWO, l.further(16));
            l.x = l.further(32);
            l.flat(c, 149);
        }
        12 => {
            l.up(c, 9);
            let n = c.rw(CAMERA2 + Y).wrapping_add(0x6e) as u32 + 1;
            l.flat(c, n);
            c.wl(ONE, l.further(28));
            c.wl(TWO, l.further(60));
            // Above it, waves.
            const WAVES: u32 = 0xe_06e6;
            let t = c.rw(O + 0x2c);
            let i = 2 * (t & 0x3f) as u32;
            let wave = WAVES.wrapping_add(c.rw(WAVES + i) as i16 as u32);
            for i in 0..97 {
                let v = c.rw(wave + 2 * i);
                l.at -= 2;
                c.ww(l.at, v);
            }
            c.ww(O + 0x2c, t.wrapping_add(1));
        }
        13 => { l.up(c, 20); c.wl(TWO, l.further(16)); c.wl(ONE, l.further(39)); l.flat(c, 212) }
        14 => { l.up(c, 20); c.wl(ONE, l.further(49)); c.wl(TWO, l.further(52)); l.flat(c, 212) }
        _ => { l.up(c, 24); c.ww(O + 0x26, (l.x >> 16) as u16); l.flat(c, 208); c.wl(TWO, l.further(33)) }
    }
}

/// The three layers' cameras. Camera 2 follows the fighters, the others follow it.
fn cameras(c: &mut Ctx) {
    camera2_frame(c);
    floor(c);
    camera1_frame(c);
    camera3_frame(c);
    if c.rw(STAGE) == 12 {
        let y = c.rw(CAMERA2 + Y);
        c.ww(G + 0xff4, y);
    }
}

/// The four steps every camera starts with, a frame each: the step to do now.
fn start_step(c: &mut Ctx, camera: u32) -> u8 {
    let step = c.rb(camera + 3);
    if step == 6 {
        c.wb(camera + 2, 2);
        c.wb(camera + 3, 0);
    } else {
        c.wb(camera + 3, step + 2);
    }
    step
}
fn clear_sides(c: &mut Ctx, camera: u32) {
    for field in [0x1e, 0x1f, 0x24, 0x25] { c.wb(camera + field, 0) }
}

fn camera2_frame(c: &mut Ctx) {
    if c.rb(CAMERA2 + 2) != 0 { return camera_frame(c) }
    match start_step(c, CAMERA2) {
        0 => {
            c.wb(CAMERA2, 1);
            stage_layers(c);
            clear_sides(c, CAMERA2);
            c.wb(G + 0xd4f, 0);
        }
        2 => {}
        4 => layer2_fill(c),
        _ => {
            c.wb(CAMERA2 + 0x42, 0);
            c.wb(G + 0xd4f, 1);
        }
    }
}

fn camera1_frame(c: &mut Ctx) {
    if c.rb(CAMERA1 + 2) != 0 {
        camera1_x(c);
        camera1_y(c);
        return layer1_scroll(c);
    }
    match start_step(c, CAMERA1) {
        0 => layer1_fill(c),
        2 => {
            clear_sides(c, CAMERA1);
            layer1_scroll(c);
        }
        _ => {}
    }
}

fn camera3_frame(c: &mut Ctx) {
    if c.rb(CAMERA3 + 2) == 0 {
        match start_step(c, CAMERA3) {
            0 => {
                clear_sides(c, CAMERA3);
                c.wb(CAMERA3 + 0x42, 0);
            }
            2 => layer3_fill(c),
            _ => {}
        }
        return;
    }
    let side = c.rb(SIDE_X);
    c.wb(CAMERA3 + 0x24, side);
    if c.rb(CAMERA3 + 0x2a) == 0 {
        let x = follow_x(c, G + 0xfe6);
        c.ww(CAMERA3 + X, x);
    }
    camera3_y(c);
    if c.rb(CAMERA3 + 0x42) == 0 { show(c, CAMERA3, G + 0x3a) }
}

/// Where the line scroll puts a layer at this depth of the floor.
fn follow_x(c: &mut Ctx, lean: u32) -> u16 {
    c.rw(CAMERA2 + X).wrapping_add(c.rw(lean)).wrapping_sub(0xc0)
}

/// A camera's place into the scroll registers' copies.
fn show(c: &mut Ctx, camera: u32, to: u32) {
    let (x, y) = (c.rw(camera + X), c.rw(camera + Y));
    c.ww(to, x);
    c.ww(to + 2, y);
}

fn camera1_x(c: &mut Ctx) {
    let side = c.rb(SIDE_X);
    c.wb(CAMERA1 + 0x24, side);
    let mode = c.rb(CAMERA1 + 0x2a);
    match mode {
        0 => {
            let old = c.rw(CAMERA1 + X);
            let x = follow_x(c, G + 0xfe2);
            c.ww(CAMERA1 + X, x);
            let by = x.wrapping_sub(old);
            c.ww(G - 0x5676, by);
            c.wb(CAMERA1 + 0x24, if by & 0x8000 != 0 { 0xc } else { 4 });
        }
        // On its own, a quarter of a pixel each frame.
        2 | 4 => {
            let x = c.rl(CAMERA1 + X).wrapping_add(0x4000);
            c.wl(CAMERA1 + X, x);
            if mode == 2 && c.rb(CAMERA1 + 3) == 0 && x >> 16 >= 0x200 {
                c.wb(CAMERA1 + 3, 2);
                c.ww(CAMERA1 + Y, 0x100);
            }
            c.wb(CAMERA1 + 0x24, 4);
        }
        _ => {}
    }
}

/// How far camera 2 went up or down, 16.16; none while the screen shakes.
fn went_y(c: &mut Ctx, camera: u32) -> Option<i32> {
    if c.rw(SCREEN_SHAKE) != 0 { return None }
    let side = c.rb(SIDE_Y);
    c.wb(camera + 0x25, side);
    Some((c.rw(WENT_Y) as i32) << 16)
}
fn add_y(c: &mut Ctx, camera: u32, by: i32) {
    let y = c.rl(camera + Y).wrapping_add(by as u32);
    c.wl(camera + Y, y);
}

fn camera1_y(c: &mut Ctx) {
    let Some(by) = went_y(c, CAMERA1) else { return };
    let by = match c.rb(CAMERA1 + 0x2b) {
        2 => {
            let y = c.rw(CAMERA2 + Y);
            return c.ww(CAMERA1 + Y, y);
        }
        4 => by >> 1,
        6 => by.wrapping_add(by >> 2),
        8 => by.wrapping_add(by >> 3),
        0xa => by.wrapping_sub(by >> 3),
        0xc => (by >> 1) + (by >> 3),
        0xe => by,
        0x10 => by >> 2,
        0x12 => return camera1_rise(c),
        _ => return,
    };
    add_y(c, CAMERA1, by);
}

/// The layer goes up out of the screen, faster and faster, and ends with a bang.
fn camera1_rise(c: &mut Ctx) {
    const STEP: u32 = CAMERA1 + 4;
    const WAIT: u32 = CAMERA1 + 0x78;
    const SPEED: u32 = CAMERA1 + 0x70;
    const GONE: u32 = G + 0xcab;
    let done = match c.rb(STEP) {
        0 => {
            let stop = c.rw(G + 0xd50) != 0 || c.rb(GONE) != 0;
            if !stop {
                c.wb(STEP, 2);
                c.wb(WAIT, 0x1e);
            }
            stop
        }
        2 => {
            let t = c.rb(WAIT).wrapping_sub(1);
            c.wb(WAIT, t);
            if t == 0 {
                c.wb(STEP, 4);
                c.ww(SPEED, 0);
                c.ww(SPEED + 2, 0x30);
            }
            false
        }
        _ => {
            let v = c.rw(SPEED).wrapping_add(c.rw(SPEED + 2));
            c.ww(SPEED, v);
            add_y(c, CAMERA1, (v as i16 as i32) << 8);
            let y = c.rw(CAMERA1 + Y);
            if c.rb(GONE) == 0 && y >= 0x180 { c.wb(GONE, 1) }
            if y >= 0x200 {
                sound_queue(c, [0x196, 0x7_1010, 0x78]);
                c.call(0x4_e152);
            }
            y >= 0x200
        }
    };
    if done {
        c.wb(STEP, 0);
        c.wb(CAMERA1 + 0x2b, 2);
        let y = c.rw(CAMERA2 + Y);
        c.ww(CAMERA1 + Y, y);
    }
}

fn camera3_y(c: &mut Ctx) {
    let Some(by) = went_y(c, CAMERA3) else { return };
    let by = match c.rb(CAMERA3 + 0x2b) {
        2 => by,
        4 => (by >> 1) + (by >> 2),
        6 => by >> 1,
        8 => by.wrapping_sub(by >> 3),
        0xa => by.wrapping_add(by >> 2),
        0xc => {
            let y = c.rw(CAMERA2 + Y).wrapping_sub(c.rw(CAMERA3 + 0x32));
            c.ww(CAMERA3 + Y, y);
            return c.ww(CAMERA3 + 0x32, 0);
        }
        0xe => by >> 2,
        _ => return,
    };
    add_y(c, CAMERA3, by);
}

/// Shows layer 1 where its camera is, and writes the next column of its map each time the
/// camera has gone 32 pixels: the map is narrower than the stage.
fn layer1_scroll(c: &mut Ctx) {
    show(c, CAMERA1, G + 0x32);
    let last = c.rw(STAGE) == 15;
    let (x, drawn, side) = if last {
        (follow_x(c, G + 0xff4), CAMERA1 + 0x38, SIDE_X)
    } else {
        (c.rw(CAMERA1 + X), CAMERA1 + 0x1e, CAMERA1 + 0x24)
    };
    let v = c.rb(drawn);
    if x as u8 & 0x20 != v { return }
    c.wb(drawn, v ^ 0x20);
    let beside = 0xc_d42e + (c.rb(side) & 0xf) as u32;
    let x = x.wrapping_add(c.rw(beside));
    if last {
        map_column(c, CAMERA1, x, 0x1a0, 3);
    } else {
        let y = c.rw(CAMERA1 + Y).wrapping_add(c.rw(beside + 2));
        map_column(c, CAMERA1, x, !y, 16);
    }
}

/// Where a screen of 256 x 256 pixels has its blocks.
fn screen_blocks(c: &mut Ctx, camera: u32, i: u16) -> u32 {
    let list = c.rl(camera + 0x12).wrapping_add(i as i16 as u32);
    0x30_e000 + ((c.rw(list) as u32) << 7)
}

/// `n` blocks of 32 x 32 pixels of layer 1 from (x, y) down, y downwards. The map has room
/// for 512 pixels, two screens: the column goes round in it.
fn map_column(c: &mut Ctx, camera: u32, x: u16, y: u16, mut n: u32) {
    let mut to = 0x90_c000 + (((y & 0x100) << 5) + ((y & 0xe0) >> 1) + (x << 4 & 0x1e00)) as u32;
    let i = if c.rw(camera + 0xe) == 0 {
        ((y & 0x100) >> 5) + ((x & 0x300) >> 7)
    } else {
        ((y & 0x700) >> 4) + ((x & 0x700) >> 7)
    };
    c.ww(camera + 0x20, i);
    c.ww(camera + 0x22, i);
    let (row, column) = ((y & 0xe0) >> 4, (x & 0xe0) >> 1);
    let mut list = screen_blocks(c, camera, i) + (row + column) as u32;
    c.ww(camera + 0x28, row);
    c.ww(camera + 0x26, column);
    let mut here = ((!y & 0xe0) >> 5) as u32 + 1;
    while here < n {
        map_blocks(c, to, list, here);
        n -= here;
        to += 0x10 * (here - 1);
        to = to & 0xffff_cf80 | (to + 0x2000) & 0x3000;
        let i = c.rw(camera + 0x20).wrapping_add(c.rw(camera + 0x16)) & c.rw(camera + 0x18);
        c.ww(camera + 0x20, i);
        list = screen_blocks(c, camera, i) + column as u32;
        here = 8;
    }
    map_blocks(c, to, list, n);
}

/// The whole map of layer 1.
fn layer1_fill(c: &mut Ctx) {
    show(c, CAMERA1, G + 0x32);
    let x = c.rw(CAMERA1 + X).wrapping_sub(0x40);
    let y = !c.rw(CAMERA1 + Y).wrapping_add(0x160);
    for i in 0..16 { map_column(c, CAMERA1, x.wrapping_add(0x20 * i), y, 16) }
}

/// Copies map cells; the tiles of a layer start at a number of their own.
fn cells(c: &mut Ctx, to: u32, from: u32, n: u32, first_tile: u16) {
    for i in 0..n {
        let (tile, attr) = (c.rw(from + 4 * i), c.rw(from + 4 * i + 2));
        c.ww(to + 4 * i, tile.wrapping_add(first_tile));
        c.ww(to + 4 * i + 2, attr);
    }
}

fn layer2_fill(c: &mut Ctx) {
    show(c, CAMERA2, G + 0x36);
    let x = c.rw(CAMERA2 + X).wrapping_sub(0xc0);
    c.ww(G + 0x36, x);
    let list = c.rl(CAMERA2 + 0x12);
    for i in 0..8 {
        let from = 0x32_0000 + ((c.rw(list + 2 * i) as u32) << 10);
        cells(c, 0x90_6000 + 0x400 * i, from, 0x100, 0x2000);
    }
}

fn layer3_fill(c: &mut Ctx) {
    show(c, CAMERA3, G + 0x3a);
    let list = c.rl(CAMERA3 + 0x12);
    for i in 0..8 {
        let from = 0x31_0000 + ((c.rw(list + 2 * i) as u32) << 8);
        let to = if i < 4 { 0x90_9800 } else { 0x90_b800 - 0x400 };
        cells(c, to + 0x100 * i, from, 0x40, 0x5600);
    }
    cells(c, 0x90_8800, 0x31_9600, 0x80, 0x5600);
    for i in 0..0x120 { c.wl(0x90_9000 + 4 * i, 0x5601_0000) }
}

/// A layer's screens in a stage: the list, and how to step down in it.
fn layer_map(c: &mut Ctx, layer: u32, stage: u16) {
    let camera = CAMERA1 + 0x80 * layer;
    let stage = stage as u32;
    let big = c.code_w([0xc_cb2c, 0xc_cb9c, 0xc_cc0c][layer as usize] + 2 * stage);
    c.ww(camera + 0xe, big);
    let steps = 0xc_cc4c + 4 * big as u32;
    let (a, b) = (c.rl(steps), c.rl(steps + 4));
    c.wl(camera + 0x16, a);
    c.wl(camera + 0x1a, b);
    let list = c.rl(0xd_26fc + 0x80 * layer + 4 * stage);
    c.wl(camera + 0x12, list);
}

/// Everything about a stage's layers: maps, the cameras' limits and ways, scroll control, raster line.
fn stage_layers(c: &mut Ctx) {
    let stage = c.rw(STAGE);
    for layer in 0..3 { layer_map(c, layer, stage) }
    let s = stage as u32;
    for i in 0..4 {
        let v = c.rw(0xc_cda0 + 8 * s + 2 * i);
        c.ww(CAMERA_LEFT + 2 * i, v);
    }
    let v = c.rw(0xc_ce40 + 2 * s);
    c.ww(G + 0xc5c, v);
    for i in 0..6 {
        let v = c.rb(0xc_cd28 + 6 * s + i);
        c.wb(CAMERA1 + 0x80 * (i / 2) + 0x2a + i % 2, v);
    }
    c.ww(G + 0xcb0, stage);
    let t = 0xc_cf58 + 8 * s;
    let v = c.rw(G + 0x4e) & 0xf | c.rw(t);
    c.ww(G + 0x4e, v);
    let v = c.rw(t + 2);
    c.ww(G + 0x54, v);
    let v = c.rw(t + 4);
    c.ww(G + 0x2c2, v);
    let mut line = c.rw(0xc_d024 + 2 * s);
    if line != 0x106 && c.rb(G + 0x2de) != 0 { line = 0x100u16.wrapping_sub(line) }
    c.ww(0x80_4152, line);
}
