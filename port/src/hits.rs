//! Who hits whom: attack boxes against the other fighter's head, body and legs, projectiles against fighters and each
//! other, and what a hit does: damage, the kind of reaction (which hurt.rs plays), sparks, sounds, points.
//!
//! An attack box has 16 bytes: x and y from the attacker, half width and height; 4 the damage; 5 an x of its own for hitting, and
//! the number by which a hit is known to have been made; 6 the sound; 7 the special move; 8 the strength; 9 and A how damage
//! varies, B the kind of reaction; C how it may be blocked; D from which side, and how hard it pushes back; E set for supers.
use super::{fighter::*, input::{debug_show, random}, object::*, pool::object_new, sound::*, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

entries! {
    0x00580a => rank_set(D0 | D1 | A0) |c| rank_set(c);
    0x005c66 => rank_up(D0 | D1 | A0) |c| rank_up(c);
    0x0be518 => hits_frame(JUNK) |c| hits_frame(c);
    0x0be574 => fighter_hits(JUNK) |c| { let (f, it) = (c.a(6), c.a(2)); fighter_hits(c, f, it) };
    0x0beaee => projectile_hits(JUNK) |c| { let o = c.dw(0); projectile_hits(c, near(o)) };
    0x0bf272 => knockout(D0 | A0 | A4) |c| { let it = c.a(2); knockout(c, it) };
    0x0bf3b4 => hit_part(D1 | D2 | D3 | D4 | D5 | D6 | A0 | A4 | ZF) |c| {
        let (o, it, b) = (c.a(6), c.a(2), c.a(3));
        let v = hit_part(c, o, it, b);
        c.set_d(0, v as u32);
        c.set_z(!v);
    };
}

/// What was hit: 0 head, 2 body, 4 legs.
const PART: u32 = G - 0x56ea;
/// It was blocked: a special move then still takes a quarter of its damage; or, with the box's byte C, so many halvings.
const CHIP: u32 = G - 0x56e9;
const HALVED: u32 = G - 0x56e8;
/// The message (points) for the hit, and for one that knocks out.
const MESSAGE: u32 = G - 0x56ee;
const MESSAGE_OUT: u32 = G - 0x56ec;
/// The middle between the two boxes.
const SPARK: u32 = G - 0x56f4;

const BLOCKED: u32 = 0x49;
const REACTION: u32 = 0x4b;
const SHOT_HITS: u32 = 0x4f;

fn hits_frame(c: &mut Ctx) {
    debug_show(c, 0x41);
    if c.rb(HOLD) != 0 { return }
    for f in [P1, P2] { count_down(c, f + 0x1b3) }
    if c.rb(P1) & c.rb(P2) == 0 { return }
    for (f, it) in [(P1, P2), (P2, P1)] {
        // A debug switch keeps the computer from hitting.
        if c.rb(f + HUMAN) == 0 && c.rb(G + 0x2ef) != 0 {
            if f == P2 { return }
            continue;
        }
        fighter_hits(c, f, it);
    }
    for a in [P1 + 0x1d4, P1 + 0x2ae, P2 + 0x1d4, P2 + 0x2ae] {
        let o = c.rw(a);
        if o != 0 { projectile_hits(c, near(o)) }
    }
}

fn attack_box(c: &mut Ctx, o: u32) -> Option<u32> {
    c.set_d(1, 0);
    box_at(c, o, 0xc, 6, 4)
}
fn push_box(c: &mut Ctx, o: u32) -> Option<u32> {
    c.set_d(1, 0);
    box_at(c, o, 0xd, 8, 2)
}
fn attack_overlap(c: &mut Ctx, a: (u32, u32), b: (u32, u32)) -> (bool, Option<u16>) {
    let x = attack_x(c, a.1);
    let (hit, _, dy) = overlap(c, (a.0, a.1, x), b);
    // May go into a sound command later.
    if let Some(dy) = dy { c.set_dw(3, dy) }
    (hit, dy)
}
/// Cannot be hit now.
fn safe(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + 0x1b3) != 0 || c.rb(f + 0x1a1) != 0 || c.rb(f + 0x1bf) != 0
}

/// One hit in a row too many for one who flies after such a hit.
fn juggled_out(c: &mut Ctx, it: u32, b: u32) -> bool {
    if c.rb(it + DOING) != 0xe || !matches!(c.rb(it + 0x55), 0x48 | 0x3e | 0x44) { return false }
    let most = match c.rb(b + 0xb) {
        0x3e | 0x4a => 3,
        0x44 | 0x48 | 0x42 | 0x46 => 5,
        _ => return true,
    };
    c.rb(it + 0x2ac) >= most
}

/// Does box `b` of `o` touch fighter `it`? PART then says where: if at more than one place, the one it is deepest in, by height.
fn hit_part(c: &mut Ctx, o: u32, it: u32, b: u32) -> bool {
    let mut best: Option<(u16, u8, u32)> = None;
    let mut parts = 0;
    for i in 0..3 {
        let Some(h) = box_at(c, it, 8 + i, 2 * i, 2) else { continue };
        let (true, Some(dy)) = attack_overlap(c, (o, b), (it, h)) else { continue };
        let depth = (dy as i16).unsigned_abs();
        c.set_dw(3, depth);
        parts |= 1 << i;
        let at = c.rl(BOX_AT + 4);
        c.wl(G - 0x5708 + 4 * i, at);
        c.ww(G - 0x570e + 2 * i, depth);
        if best.is_none_or(|x| depth > x.0) { best = Some((depth, 2 * i as u8, at)) }
    }
    c.ww(G - 0x56f0, parts);
    // With all three, the body is preferred to the head when it is as deep.
    if parts == 7 && c.rw(G - 0x570c) == c.rw(G - 0x570e) && best.is_some_and(|x| x.1 == 0) {
        let at = c.rl(G - 0x5704);
        best = best.map(|x| (x.0, 2, at));
    }
    let Some((_, part, at)) = best else { return false };
    c.wb(PART, part);
    c.wl(BOX_AT + 4, at);
    true
}

/// Both stand still for 14 frames.
fn stand_still(c: &mut Ctx, o: u32, it: u32) {
    for (a, own) in [(o, o + 0x62), (it, o + 0x70)] {
        let v = c.rb(own);
        c.wb(a + 0x47, if v != 0 { v } else { 0xe });
    }
}

/// The damage, and how much the one hit takes off it, of 32. Notes the messages.
fn damage(c: &mut Ctx, o: u32, it: u32, b: u32) -> (u16, u16) {
    let (table, level) = (c.rl(it + 0x38), c.rw(it + LEVEL));
    let defence = sx(c.rb(off(table, level)));
    let what = c.rb(b + 4);
    let special = what & 0x80 != 0;
    let i = (what & 0x3f) as u32;
    let (normal, out, i) = if i < 0x20 { (0x24_ea54, 0x24_ea76, i) } else { (0x24_ead8, 0x24_eae0, i - 0x20) };
    let m = c.rw(normal + 2 * i);
    c.ww(MESSAGE, m);
    let m = c.rw(if special { out } else { normal } + 2 * i);
    c.ww(MESSAGE_OUT, m);
    if what & 0x3f >= 0x20 {
        // By the health left.
        let t = 0x24_ea98 + 0x10 * i;
        let health = c.rw(it + HEALTH);
        let v = if health <= c.rw(t + 2) {
            c.rw(t + 4)
        } else if health >= c.rw(t + 6) {
            c.rw(t + 8)
        } else {
            let by = c.rw(t) & 63;
            health.wrapping_sub(((health as i16 as i32) >> by.min(31)) as u16)
        };
        return (v, defence);
    }
    let table = if fast_rules(c) { 0x24_e614 } else { 0x24_e834 };
    let mut level = c.rw(o + LEVEL);
    if c.rb(o + KIND) != 0 {
        let owner = near(c.rw(o + 0x26));
        level = if c.rb(b + 0xe) != 0 { c.rw(owner + LEVEL) } else { 0 };
    }
    (sx(c.rb(off(table + 0x20 * i, level))), defence)
}
fn fast_rules(c: &mut Ctx) -> bool {
    matches!(c.rw(G + 0x2ce), 2 | 4 | 6 | 8)
}

/// Has fighter `it` blocked the hit, so that it does no damage? `o` is who hits, or the projectile.
fn blocked(c: &mut Ctx, o: u32, it: u32, b: u32) -> bool {
    c.wb(CHIP, 0);
    c.wb(HALVED, 0);
    let late = c.rb(o + 0x280);
    c.wb(o + 0x280, 0);
    let frame = c.rl(it + ANIM);
    let mut blocks = c.rb(frame + 0x11);
    if blocks == 0 {
        if late == 0 { return false }
        blocks = c.rb(o + 0x281);
    }
    let low = blocks != 1;
    let ok = match c.rb(b + 0xb) {
        // Standing, not against a kick at the legs.
        0..=0xa | 0x10 | 0x16 | 0x2c | 0x2e | 0x30 => low || c.rb(PART) != 4,
        // From above: only standing.
        0xc | 0x24 | 0x26 | 0x34 | 0x4a => !low,
        0xe | 0x28 => low,
        _ => true,
    };
    if !ok { return false }
    let halved = c.rb(b + 0xc) & 0x7f;
    c.wb(HALVED, halved);
    c.wb(it + BLOCKED, 1);
    if halved == 0 && c.rb(b + 4) & 0x80 != 0 {
        c.wb(CHIP, 1);
        return false;
    }
    rank_up(c);
    halved == 0
}
/// Some chance, and the defence of the one hit; less for one who has little health left. Never 0.
fn damage_varied(c: &mut Ctx, o: u32, it: u32, b: u32, (v, defence): (u16, u16)) -> u16 {
    let weak = c.rw(o + HEALTH) < 0x3c;
    let row = c.rb(b + if weak { 0xa } else { 9 }) as u16;
    let r = (row << 5).wrapping_add(random(c) as u16 & 0x1f);
    let mut v = v.wrapping_add(sx(c.rb(off(0xe_7996, r))));
    if v as i16 <= 0 { v = 1 }
    let less = |v: u16, by: u16| {
        let w = v.wrapping_sub(v.wrapping_mul(by) >> 5);
        if w == 0 { 1 } else { w }
    };
    v = less(v, defence);
    let health = c.rw(it + HEALTH);
    if health < 0x1f {
        let by = sx(c.rb(0xe_7d96 + health as u32));
        v = less(v, by);
    }
    v
}
/// Takes the damage off; true if that was the end.
fn hurt_by(c: &mut Ctx, o: u32, it: u32, b: u32, shot: bool, d: (u16, u16)) -> bool {
    let mut v = damage_varied(c, o, it, b, d);
    if c.rb(CHIP) != 0 { v = (v >> 2).max(1) }
    let halved = c.rb(HALVED) & 63;
    if halved != 0 && !shot { v = v.checked_shr(halved as u32).unwrap_or(0).max(1) }
    let health = c.rw(it + HEALTH).wrapping_sub(v);
    c.ww(it + HEALTH, health);
    if health & 0x8000 == 0 { return false }
    c.ww(it + HEALTH, 0xffff);
    true
}

/// Where the hit came from: 54 is the way it pushes.
fn side(c: &mut Ctx, f: u32, it: u32, b: u32) {
    let v = match c.rb(b + 0xd) & 0xf {
        0 => c.rb(f + FLIP),
        1 => (c.rw(f + X) < c.rw(it + X)) as u8,
        2 => c.rb(f + FLIP) ^ 1,
        _ => c.rb(f + FACE_RIGHT),
    };
    c.wb(it + 0x54, v);
}

/// Fighter f against the other.
fn fighter_hits(c: &mut Ctx, f: u32, it: u32) {
    let Some(b) = attack_box(c, f) else { return c.wb(it + 0x4a, 0) };
    if safe(c, it) { return }
    // Each number hits only once.
    let mut n = c.rb(b + 5);
    if n & 0x80 != 0 { n = c.rb(b) }
    if n == c.rb(it + 0x4a) { return }
    let kind = c.rb(b + 0xb);
    let pause = match kind {
        0x2c => 0xa,
        0x16 | 0x1a => 0x12,
        _ => 0,
    };
    if pause != 0 && c.rb(it + 0x14b) != 0 { return }
    if juggled_out(c, it, b) || !hit_part(c, f, it, b) { return }
    if pause != 0 { c.wb(it + 0x14b, pause) }
    if c.rb(it + HUMAN) == 0 {
        let v = c.rw(G + 0xde4).wrapping_add(1);
        c.ww(G + 0xde4, v);
    }
    c.wb(it + 0x4a, n);
    let strength = c.rb(b + 8);
    c.wb(it + 0x4c, strength);
    c.wb(it + 0x166, 0);
    stand_still(c, f, it);
    side(c, f, it, b);
    let d = damage(c, f, it, b);
    if !blocked(c, f, it, b) && hurt_by(c, f, it, b, false, d) {
        if c.rb(b + 4) & 0x80 != 0 { out_by_special(c, f) }
        knockout(c, it);
        if c.rb(G + 0xd68) == 0 { for a in [CHIP, HALVED, it + BLOCKED] { c.wb(a, 0) } }
    }
    let v = c.rb(b + 7);
    c.wb(it + 0x19c, v);
    c.wb(it + 0x71, 0);
    if c.rb(f + HUMAN) == 0 && c.rb(f + 0x188) != 4 && c.rb(f + 0x148) == 0 { c.wb(f + 0x287, 1) }
    reaction(c, f, it, b);
    meter_for_hit(c, f, it, b);
    hit_noted(c, it, b);
    spark(c, f, it, b);
    points_message(c, f, it);
}
/// For the winner's picture: who, 1 or 2.
fn out_by_special(c: &mut Ctx, f: u32) {
    let v = c.rb(f + PLAYER2).wrapping_add(1);
    c.wb(G + 0xdf2, v);
}
fn points_message(c: &mut Ctx, f: u32, it: u32) {
    if c.rb(it + BLOCKED) != 0 || c.rb(G + 0xd63) != 0 { return }
    let player = c.rb(f + PLAYER2);
    let out = c.rw(it + HEALTH) & 0x8000 != 0;
    let m = c.rw(if out { MESSAGE_OUT } else { MESSAGE });
    c.set_d(1, 0);
    message_put(c, m, player as u16);
}

/// Super meter for hitting, less for one that is blocked; none for special moves.
fn meter_for_hit(c: &mut Ctx, f: u32, it: u32, b: u32) {
    if c.rb(f + OLD) != 0 || c.rb(f + HUMAN) != 0 && c.rb(f + 0x3b6) != 0 || c.rb(b + 4) & 0x80 != 0 { return }
    let mut at = 0xe_7896 + 0x10 * c.rb(f + CHARACTER) as u32;
    if c.rb(it + BLOCKED) != 0 { at += 8 }
    at += 2 * (c.rb(b + 8) & 3) as u32;
    let v = c.rw(at);
    meter_add(c, f, v as u8);
}

/// What kind of hit it is to be for the one hit.
fn reaction(c: &mut Ctx, o: u32, it: u32, b: u32) {
    let frame = c.rl(it + ANIM);
    for a in [0x19e, 0x2a1, 0x2a3] { c.wb(it + a, 0) }
    let special = c.rb(b + 4) & 0x80 != 0;
    if special { c.wb(it + 0x19e, 1) }
    let mut kind = c.rb(b + 0xb);
    if c.rb(o + 0x4d) != 0 { kind = c.rb(o + 0x4e) }
    let air = c.rb(it + AIR) != 0;
    let blocked = c.rb(it + BLOCKED) != 0;
    let low = c.rb(frame + 0x12) != 0;
    let part = c.rb(PART);
    let mut push = 0;
    // The kinds that count towards `juggled_out`.
    let mut juggles = false;
    let block = if low { 8 } else { 6 };
    let to = match kind {
        0..=0xa | 0xc | 0xe | 0x10 | 0x1e if air => 0x10,
        0x14 | 0x16 | 0x20 | 0x28 | 0x2c | 0x38 | 0x40 if air => 0x12,
        0x2a | 0x30 | 0x32 | 0x36 if air => 0x18,
        0x42 | 0x3e | 0x44 | 0x4a if air => {
            juggles = true;
            match kind {
                0x42 => 0x44,
                0x4a => 0x3e,
                _ => kind,
            }
        }
        0x10 => 0x10,
        0x24 => {
            let missed = air || if blocked { c.rb(o + HUMAN) == 0 } else { c.rw(it + HEALTH) & 0x8000 != 0 };
            c.wb(o + 0x90, if missed { 0xff } else { 1 });
            if air { 0x10 } else if blocked { block } else if low { 0xa } else { 0xc }
        }
        0x46 if air && !blocked => {
            juggles = true;
            0x48
        }
        _ if blocked => block,
        0..=0xa => if low { 0xa } else { part },
        0xc | 0x4a => if low { 0xa } else {
            push = if special { 3 } else { 1 };
            0xc
        },
        0x12 => 0x12,
        0x14 | 0x28 | 0x40 => {
            push = 3;
            kind
        }
        0x16 | 0x2c | 0x38 | 0x42 => {
            push = 1;
            if kind == 0x42 { 0x38 } else { kind }
        }
        0x3e | 0x44 | 0x48 => {
            juggles = true;
            kind
        }
        0x2a | 0x30 | 0x46 => {
            push = 3;
            if low { 0x30 } else { kind }
        }
        0x32 | 0x36 => {
            push = 3;
            if part != 0 { 0x36 } else { kind }
        }
        _ => kind,
    };
    c.wb(it + REACTION, to);
    if juggles {
        let n = c.rb(it + 0x2ac).wrapping_add(1);
        c.wb(it + 0x2ac, n);
    }
    if push == 0 { return }
    c.wb(it + 0x2a3, push);
    for v in [c.rb(b + 0xd) >> 4, c.rb(o + 0x56)] { if v != 0 { c.wb(it + 0x2a1, v) } }
}

/// Counts hits in a row and their points, and makes the sound.
fn hit_noted(c: &mut Ctx, it: u32, b: u32) {
    let is_super = c.rb(b + 0xe) != 0;
    if c.rw(it + HEALTH) & 0x8000 != 0 && is_super { c.wb(it + 0x2c2, 1) }
    let strength = if c.rb(b + 4) & 0x80 == 0 { c.rb(b + 8) } else if is_super { 8 } else { 3 };
    if c.rb(it + DOING) == 0xe && !matches!(c.rb(it + 0x55), 6 | 8) {
        if c.rb(it + 0x123) | c.rb(it + 0x1f0) | c.rb(it + 0x124) != 0 {
            c.wb(it + 0x1f4, 0);
        } else {
            let n = c.rb(it + 0x1f4).wrapping_add(1);
            c.wb(it + 0x1f4, n);
            let last = c.rb(it + 0x29c);
            if n == 1 { points(c, it, last) }
            points(c, it, if strength == last && strength != 8 { strength.wrapping_add(4) } else { strength });
            // With a debug switch the count is heard instead.
            if c.rb(DEBUG) != 0 && c.rb(G + 0x92) & 0x10 != 0 {
                sound_queue(c, [0x100 | 0xc7u8.wrapping_add(n) as u32, 0x3e8, 0]);
                return c.wb(it + 0x29c, strength);
            }
        }
    }
    c.wb(it + 0x29c, strength);
    let (two, one) = if c.rb(it + BLOCKED) | c.rb(CHIP) | c.rb(HALVED) != 0 {
        (0x58, 0x124)
    } else {
        match c.rb(b + 6) {
            0x36 => (0x5d, 0x131),
            0x3e => (0x5c, 0x12e),
            0x86 => (0x56, 0x120),
            n => {
                let at = off(0xb_e956, (n as u16).wrapping_sub(0x28) << 2);
                (c.code_w(at), c.code_w(at + 2))
            }
        }
    };
    let n = if c.rb(it + PLAYER2) != 0 { two } else { one };
    let side = if c.rb(it + 0x54) != 0 { 0x3_1020 } else { 0x4_1020 };
    let d3 = c.d(3) & 0xffff_0000 | 0x1e0;
    sound_queue(c, [n as u32, side, d3]);
}
/// Points for a row of hits, kept as decimal digits by the other fighter.
fn points(c: &mut Ctx, it: u32, n: u8) {
    let f = other(c, it);
    let v = if n != 8 {
        c.rw(off(0xb_ea08, (n as u16) << 1)) as u32
    } else {
        let i = c.rb(it + 0x2c0);
        c.wb(it + 0x2c0, i.wrapping_add(1));
        c.code_l(0xb_e9b8 + 4 * (i & 7) as u32)
    };
    c.wl(f + 0x298, v);
    let mut carry = 0;
    for i in (0..4).rev() {
        let (x, y) = (c.rb(f + 0x294 + i), c.rb(f + 0x298 + i));
        let mut low = (x & 0xf) + (y & 0xf) + carry;
        if low > 9 { low += 6 }
        let mut v = (x & 0xf0) as u16 + (y & 0xf0) as u16 + low as u16;
        carry = (v > 0x9f) as u8;
        if carry != 0 { v += 0x60 }
        c.wb(f + 0x294 + i, v as u8);
    }
}

/// The two boxes' middle.
fn spark_at(c: &mut Ctx) {
    for i in [0, 2] {
        let (x, y) = (c.rw(BOX_AT + i), c.rw(BOX_AT + 4 + i));
        let v = (((x.wrapping_sub(y)) as i16 >> 1) as u16).wrapping_add(y);
        c.ww(SPARK + i, v);
    }
}
fn spark_new(c: &mut Ctx, o: u32, kind: u8, which: u8) -> Option<u32> {
    let n = object_new(c)?;
    if kind == 0x20 { spark_at(c) }
    c.wb(n, 1);
    c.wb(n + TYPE, kind);
    c.wb(n + TYPE + 1, which);
    for (a, i) in [(X, 0), (Y, 2)] {
        let v = c.rw(SPARK + i);
        c.ww(n + a, v);
    }
    let v = c.rb(o + FLIP);
    c.wb(n + FLIP, v);
    Some(n)
}
fn spark(c: &mut Ctx, f: u32, it: u32, b: u32) {
    let blocked = c.rb(CHIP) | c.rb(HALVED) == 0 && c.rb(it + BLOCKED) != 0;
    let which = if blocked { 3 } else { c.rb(it + 0x4c) };
    if let Some(o) = spark_new(c, f, 0x20, which) {
        c.ww(o + 0x26, f as u16);
        if blocked { return }
    }
    // Vega's claw draws blood.
    if c.rb(f + CHARACTER) == 0xb && c.rb(b + 4) & 0x40 != 0 {
        if let Some(o) = spark_new(c, f, 0x23, 8) { c.ww(o + 0x26, f as u16) }
    }
}
/// Where a projectile ends.
fn shot_spark(c: &mut Ctx, shot: u32) {
    let kind = c.rb(shot + TYPE) as u32;
    let mut which = c.code_b(0xb_f37e + kind);
    let player = c.rb(shot + PLAYER);
    let turned = which & 0x80 != 0 && player & 0x80 != 0;
    if which & 0x80 != 0 { which = if turned { 7 } else { 6 } }
    if let Some(o) = spark_new(c, shot, 0x20, which) { if turned { c.wb(o + PLAYER, player) } }
}
/// The end of the round comes in slow motion, or so: DEB runs it.
fn knockout(c: &mut Ctx, it: u32) {
    let Some(o) = object_new(c) else { return };
    c.wb(G + 0xdeb, 1);
    c.wb(o, 1);
    c.wb(o + TYPE, 0x38);
    c.ww(o + 0x26, it as u16);
    c.wb(o + PLAYER, 0);
    if c.rw(it + HEALTH) & 0x8000 != 0 { c.wb(o + TYPE + 1, 1) }
}

/// Projectiles: their HEALTH is below 0 when they are to go.
fn projectile_hits(c: &mut Ctx, o: u32) {
    if c.rb(o) != 1 || c.rw(o + HEALTH) & 0x8000 != 0 { return }
    let owner = near(c.rw(o + 0x26));
    let it = other(c, owner);
    shot_at_fighter(c, o, owner, it);
    if c.rw(o + HEALTH) & 0x8000 == 0 { shot_at_shots(c, o, it) }
    if c.rw(o + HEALTH) & 0x8000 == 0 { shot_beaten(c, o, it) }
}
fn shot_at_fighter(c: &mut Ctx, o: u32, owner: u32, it: u32) {
    if c.rb(it) != 1 || c.rb(HOLD) != 0 || c.rb(o + 0x47) != 0 || safe(c, it) { return }
    if c.rb(owner + HUMAN) == 0 && c.rb(G + 0x2ef) != 0 { return }
    let Some(b) = attack_box(c, o) else { return };
    if juggled_out(c, it, b) || !hit_part(c, o, it, b) { return }
    let v = c.rb(o + SHOT_HITS).wrapping_sub(1);
    c.wb(o + SHOT_HITS, v);
    let strength = c.rb(b + 8);
    c.wb(it + 0x4c, strength);
    c.wb(o + 0x166, 0);
    let v = c.rb(o + FLIP);
    c.wb(it + 0x54, v);
    stand_still(c, o, it);
    let d = damage(c, o, it, b);
    if !blocked(c, o, it, b) && hurt_by(c, o, it, b, true, d) {
        c.wb(o + SHOT_HITS, 0xff);
        if c.rb(b + 4) & 0x80 != 0 {
            let f = other(c, it);
            out_by_special(c, f);
        }
        if c.rb(G + 0xd68) == 0 { for a in [CHIP, it + BLOCKED] { c.wb(a, 0) } }
    }
    let v = c.rb(b + 7);
    c.wb(it + 0x19c, v);
    c.wb(it + 0x71, 1);
    reaction(c, o, it, b);
    hit_noted(c, it, b);
    let out = c.rw(it + HEALTH) & 0x8000 != 0;
    if !out && c.rb(o + SHOT_HITS) & 0x80 == 0 {
        spark(c, o, it, b);
    } else {
        if out || c.rb(it + BLOCKED) == 0 { knockout(c, it) }
        shot_spark(c, o);
        c.ww(o + HEALTH, 0xfffe);
    }
    let f = other(c, it);
    points_message(c, f, it);
}
/// Against the other fighter's projectiles: both go, unless only one is of the strong sort (24 is 5).
fn shot_at_shots(c: &mut Ctx, o: u32, it: u32) {
    let Some(b) = push_box(c, o) else { return };
    for a in [0x1d4, 0x2ae] {
        let shot = c.rw(it + a);
        if shot == 0 { continue }
        let shot = near(shot);
        if c.rb(shot) == 0 || c.rw(shot + HEALTH) & 0x8000 != 0 { continue }
        let Some(b2) = push_box(c, shot) else { continue };
        if !attack_overlap(c, (o, b), (shot, b2)).0 { continue }
        let strong = [o, shot].map(|x| c.rb(x + 0x24) == 5);
        if strong[0] || !strong[1] { c.ww(shot + HEALTH, 0xffff) }
        if strong[1] || !strong[0] { c.ww(o + HEALTH, 0xffff) }
    }
}
/// Some attacks (bit 7 of the box's byte C) put projectiles out.
fn shot_beaten(c: &mut Ctx, o: u32, it: u32) {
    if c.rb(o + 0x24) != 0 { return }
    let Some(b2) = push_box(c, o) else { return };
    if c.rb(it) == 0 { return }
    let Some(b) = attack_box(c, it) else { return };
    if c.rb(b + 0xc) & 0x80 != 0 && attack_overlap(c, (it, b), (o, b2)).0 { c.ww(o + HEALTH, 0xffff) }
}

/// The game gets harder the better it is played: C8C, kept between two limits, gives the level 0-1F.
fn rank_up(c: &mut Ctx) {
    if c.rb(G + 0x2e5) == 3 { return }
    let v = c.rw(G + 0xc8c).wrapping_add(1);
    c.ww(G + 0xc8c, v);
    rank_set(c);
}
fn rank_set(c: &mut Ctx) {
    if c.rb(G + 0x349) != 0 || c.rb(DEMO) != 0 || c.rb(G + 0x317) != 0 { return }
    let fixed = c.rb(G + 0xca0) != 0 || [P1, P2].iter().any(|f| c.rb(f + HUMAN) == 0 && c.rb(f + OLD) != 0);
    if fixed {
        for (a, v) in [(0xc8e, 0x69), (0xc90, 0xff), (0xc52, 0x1f)] { c.ww(G + a, v) }
        return;
    }
    let table = if fast_rules(c) { 0x24_dff4 } else { 0x24_ddf4 };
    let at = (c.rw(G + 0x2d2) << 6).wrapping_add(c.rw(G + 0xc9e) << 2);
    let limits = c.rl(off(table, at));
    c.wl(G + 0xc8e, limits);
    let v = c.rw(G + 0xc8c).min(0xff).max((limits >> 16) as u16).min(limits as u16);
    c.ww(G + 0xc8c, v);
    let level = sx(c.rb(0x5db8 + v as u32));
    c.ww(G + 0xc52, level);
}
