//! Objects other than the fighters: where they come from, and running them.
use super::{input::debug_meter, object::list_if_visible, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

entries! {
    0x003778 => object_new(A0 | ZF) |c| {
        let o = object_new(c);
        if let Some(o) = o { c.set_a(4, wide(o)) }
        c.set_d(0, o.is_some() as u32);
        c.set_z(o.is_none());
    };
    0x003794 => object_free(D0 | A0) |c| { let o = c.a(6); object_free(c, o) };
    0x00e1e8 => fight_frame(JUNK) fight_frame;
    0x02822a => objects_run(JUNK) |c| run(c, &OBJECTS);
    0x06b670 => trail_follow(D0 | D1 | A0 | A1 | A3 | A4) |c| { let o = c.a(6); trail_follow(c, o) };
    0x06ea4c => projectiles_run(JUNK) |c| run(c, &PROJECTILES);
    0x07794a => sparks_run(JUNK) |c| run(c, &SPARKS);
    0x0c8e1c => scenery_run(JUNK) |c| run(c, &SCENERY);
}

/// Ends of the list of free objects, and how many there are.
const FREE: u32 = G + 0x1580;
const FREE_COUNT: u32 = G + 0x154c;

pub fn object_new(c: &mut Ctx) -> Option<u32> {
    let n = c.rb(FREE_COUNT);
    if n == 0 { return None }
    let at = c.rw(FREE);
    let o = near(c.rw(near(at)));
    c.ww(FREE, at.wrapping_add(2));
    c.wb(FREE_COUNT, n - 1);
    Some(o)
}

fn object_free(c: &mut Ctx, o: u32) {
    for (a, n) in [(0, 3), (0xe, 3), (0x20, 1), (0x24, 1), (0x5a, 1), (PRIORITY, 1)] {
        for i in 0..n { c.ww(o + a + 2 * i, 0) }
    }
    c.wb(o + PLAYER, 0);
    let at = c.rw(FREE).wrapping_sub(2);
    c.ww(near(at), o as u16);
    c.ww(FREE, at);
    let n = c.rb(FREE_COUNT).wrapping_add(1);
    c.wb(FREE_COUNT, n);
}

/// An array of objects, the functions for their types, and the part the debug colours show it as.
struct Array {
    first: u32,
    count: u32,
    size: u32,
    functions: u32,
    part: u16,
}
const OBJECTS: Array = Array { first: G + 0x29a2, count: 0x3c, size: 0xc0, functions: 0x2_8286, part: 2 };
const PROJECTILES: Array = Array { first: G + 0x17a2, count: 8, size: 0xc0, functions: 0x6_ea7a, part: 8 };
const SPARKS: Array = Array { first: G + 0x1da2, count: 16, size: 0xc0, functions: 0x7_7978, part: 1 };
const SCENERY: Array = Array { first: G + 0x571e, count: 20, size: 0x80, functions: 0xc_8e48, part: 3 };

/// Calls the function of each object in use.
fn run(c: &mut Ctx, a: &Array) {
    debug_meter(c, a.part);
    for i in 0..a.count {
        let o = a.first + a.size * i;
        if c.rb(o) == 0 { continue }
        let n = c.rb(o + TYPE) as u32;
        let f = c.code_l(a.functions + 4 * n);
        // The functions keep these two.
        c.set_a(6, wide(o));
        c.set_dw(7, (a.count - 1 - i) as u16);
        c.set_d(0, 0);
        c.call(f);
    }
}

/// All that moves in a fight.
fn fight_frame(c: &mut Ctx) {
    for f in [0x7_7f02, 0xb_97ae, 0x6_ea4c, 0x7_794a, 0x2_822a, 0xc_8e1c, 0xc_c3ee] { c.call(f) }
}

/// The trail of pictures behind a fighter in a super move: each object shows where the fighter was some frames ago.
fn trail_follow(c: &mut Ctx, o: u32) {
    let two = c.rb(o + PLAYER) != 0;
    let (f, trail) = if two { (P2, G - 0x578a) } else { (P1, G - 0x57ea) };
    let i = c.rb(o + 0x21);
    if i == 0 {
        c.set_a(3, wide(f));
        c.set_a(4, wide(trail));
        c.set_a(6, wide(o));
        c.call(0x6_b6ca);
    }
    if c.rb(f + SUPER) == 0 { return }
    let at = c.code_w(0x6_b6c4 + 2 * i as u32);
    let at = trail.wrapping_add(at as i16 as u32);
    for (from, to) in [(0, X), (2, Y)] {
        let v = c.rw(at + from);
        c.ww(o + to, v);
    }
    // The picture's address has the way it faced in its top byte.
    let v = c.rl(at + 4);
    c.wb(o + FLIP, (v >> 24) as u8);
    c.wl(o + ANIM, v & 0xff_ffff);
    list_if_visible(c, o);
}
