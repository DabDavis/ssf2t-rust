//! The cameras in a fight.
use super::{vars::{obj::*, *}, *};

entries! {
    0x0cc4a6 => camera_frame(D0 | D1 | D2 | D3 | D4 | D5 | D6 | A1 | A2) camera_frame;
    0x0cc4d0 => camera_x(D0 | D1 | D2 | D3 | D4 | D5 | D6 | A1 | A2) |c| { if c.rb(CAMERA2 + 0x2a) == 0 { camera_x(c) } };
    0x0cc61e => camera_y(D0 | D1 | D2) |c| { if c.rb(CAMERA2 + 0x2b) == 0 { camera_y(c) } };
    0x0cdc32 => floor_frame(D0 | D1 | D2 | D3 | A0 | A1 | A2 | A3) floor_frame;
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
    let table = c.rl(LINE_SCROLL);
    c.ww(drawn_at, x);
    let f = c.code_w(0xc_dcde + 2 * stage as u32);
    c.set_a(0, table);
    c.set_a(1, drawn_at);
    c.set_a(6, wide(O));
    c.call(0xc_dcde + f as u32);
}
