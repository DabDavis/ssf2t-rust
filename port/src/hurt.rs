//! Being hit and being thrown, for human players and the computer alike. 55 is the kind of hit (even numbers), 76 that of
//! throw. 11A points to how far each frame of a blow pushes back; a fighter at the edge of the screen pushes the opponent.
use super::{cpu::*, fighter::*, input::random, moves::*, object::*, pool::object_new, sound::*, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

macro_rules! f {
    ($f:ident) => { |c| { let f = c.a(6); $f(c, f) } };
}

entries! {
    0x04ddbe => hit_dust(D0 | A0 | A4) f!(hit_dust);
    0x04e120 => earthquake(D0 | A0 | A4) |c| earthquake(c);
    0x0785c0 => to_block_again(JUNK) f!(to_block_again);
    0x078652 => to_landed(JUNK) f!(to_landed);
    0x078f4e => hurt(JUNK) f!(hurt);
    0x079208 => hurt_low(D0 | D1 | D6 | A0 | A4) f!(hurt_low);
    0x079c7a => thrown(JUNK) f!(thrown);
    0x07a622 => stars(D0 | D1 | D2 | D6 | A0 | A4) f!(stars);
    0x07a79e => dazed(JUNK) f!(dazed);
    0x07a80e => shake_off(D0 | D1 | D2 | A0) f!(shake_off);
}

const KIND: u32 = 0x55;
/// How hard the hit was, 0-2.
const STRENGTH: u32 = 0x1fd;
/// A counter for waiting in a step.
const WAIT: u32 = 0x1e;
const PUSHES: u32 = 0x11a;

fn zero<const N: usize>(c: &mut Ctx, f: u32, fields: [u32; N]) {
    for a in fields { c.wb(f + a, 0) }
}
/// Counts WAIT down: true at its end.
fn waited(c: &mut Ctx, f: u32) -> bool {
    let t = c.rb(f + WAIT).wrapping_sub(1);
    c.wb(f + WAIT, t);
    t == 0
}
/// By the picture shown.
fn crouches(c: &mut Ctx, f: u32) -> bool {
    let a = c.rl(f + ANIM);
    c.rb(a + 0x12) != 0
}

pub fn hurt(c: &mut Ctx, f: u32) {
    const HIGH: Flight = ([[0x200, 0, 0x600, 0x48], [0x280, 0, 0x280, 0x48], [0x100, 0x14, 0, 0]], 0x32);
    let kind = c.rb(f + KIND);
    let step = c.rb(f + STEP);
    let flight = match kind {
        0xe => return trip(c, f, step),
        0x10 => return hit_in_air(c, f, step),
        0x1a => return stand_and_fall(c, f, step),
        0x12 | 0x18 | 0x22 => ([[0x200, 0, 0x500, 0x48], HIGH.0[1], HIGH.0[2]], 0x26),
        0x1c | 0x26 | 0x2e | 0x34 | 0x3e | 0x44 => HIGH,
        0x48 => (HIGH.0, 0x26),
        0x1e => ([[0xfe00, 0, 0x600, 0x48], [0xfd80, 0, 0x280, 0x48], [0xff00, 0xffec, 0, 0]], 0x34),
        0x3a | 0x3c => ([[0x420, 0, 0x500, 0x48], [0x380, 0, 0x280, 0x48], [0x200, 0x28, 0, 0]], 0x26),
        _ => return stagger(c, f, step),
    };
    if step > 2 { return lie(c, f, step - 4) }
    if step == 0 {
        next(c, f + STEP);
        let quiet = matches!(kind, 0x3e | 0x44 | 0x48);
        if !quiet { announce(c, f) }
        c.wb(f + STEP2, 0);
        c.wl(f + PUSHES, 0x7_926a);
        fly_set(c, f, flight);
        c.wb(f + 0x1fe, if quiet && kind != 0x48 { 4 } else { 0 });
        match kind {
            0x18 | 0x3a => c.wb(f + 0x190, 1),
            0x22 => c.wb(f + 0x190, 2),
            0x48 => c.wb(f + 0x190, 3),
            _ => {}
        }
        if flight.1 != 0x26 || kind == 0x48 { c.ww(f + SPEED_X, 0) }
        if c.rb(f + 0x123) != 0 { stars(c, f) }
    }
    fly(c, f);
    if c.rb(f + 0x119) != 0 { return fly_push(c, f) }
    next(c, f + STEP);
    c.wb(f + 0x190, 0);
    on_the_floor(c, f);
}
fn on_the_floor(c: &mut Ctx, f: u32) {
    c.wb(f + WAIT, 0xa);
    dizzy_next(c, f);
}
/// One who is to be dizzy will be so on getting up.
fn dizzy_next(c: &mut Ctx, f: u32) {
    if c.rb(f + 0x123) != 0 {
        c.wb(f + 0x124, 1);
        c.wb(f + 0x123, 0);
    }
}

/// Lying on the floor, getting up, and being dizzy, if so.
fn lie(c: &mut Ctx, f: u32, step: u8) {
    match step {
        0 => {
            if !waited(c, f) { anim_step(c, f); return }
            next(c, f + STEP);
            let other_way = c.rb(f + 0x259) != 0;
            if other_way { c.wb(f + 0x259, 0) }
            anim(c, f, 0x28, other_way as u8);
        }
        2 => {
            anim_step(c, f);
            if c.rb(f + FRAME_FLAGS + 1) == 0 { return }
            safe_time(c, f);
            if c.rb(f + 0x124) | c.rb(f + 0x1f0) == 0 { return got_up(c, f) }
            next(c, f + STEP);
            zero(c, f, [STEP2, 0x143, 0x1bf, 0x196]);
        }
        _ => {
            if stopped(c) { return round_over(c, f) }
            if c.rb(f + OLD) != 0 { zero(c, f, [0x125, 0x124, 0x1f0, STEP2]) } else { dazed(c, f) }
            if c.rb(f + 0x124) | c.rb(f + 0x1f0) != 0 { return }
            let r = random(c) as u32 & 0x1e;
            let v = c.rw(0x7_adc4 + r);
            c.ww(f + 0x1f2, v);
            c.wb(f + 0x291, 3);
            c.wb(f + 0x292, 0);
            got_up(c, f);
        }
    }
}
fn got_up(c: &mut Ctx, f: u32) {
    c.wb(f + 0x2ac, 0);
    recovered(c, f);
    to_stand(c, f);
}
fn recovered(c: &mut Ctx, f: u32) {
    zero(c, f, [0x1bf, 0x196]);
    c.wb(f + 0x16c, 1);
    c.wb(f + 0x16e, 0);
}
fn safe_time(c: &mut Ctx, f: u32) {
    let r = random(c) as u32 & 0x1f;
    let v = c.rb(0x7_94b4 + r);
    c.wb(f + 0x143, v);
}

/// Dizzy, with birds or stars around the head: for how long, and what it is, is left to chance; shorter the first time.
pub fn stars(c: &mut Ctx, f: u32) {
    let table = if c.rb(f + 0x256) == 1 { 0x7_a67e } else { 0x7_a65e };
    let r = random(c) as u32 & 0x1f;
    let n = c.rb(table + r);
    let r = random(c) as u32 & 0x3e;
    let v = c.rw(0x7_a69e + 0x40 * n as u32 + r);
    c.ww(f + 0x60, v);
    c.wb(f + 0x1f0, 1);
    for angle in [0, 0x15, 0x2a] {
        let Some(o) = object_new(c) else { continue };
        c.wb(o, 1);
        c.wb(o + TYPE, 0x6a);
        c.wb(o + TYPE + 1, n);
        c.wb(o + ANGLE, angle);
        c.ww(o + 0x26, f as u16);
    }
}
fn dazed(c: &mut Ctx, f: u32) {
    if c.rb(f + STEP2) == 0 {
        next(c, f + STEP2);
        c.wb(f + 0x124, 1);
        c.wb(f + 0x125, 0);
        return anim_first(c, f, 0x2a);
    }
    if in_air(c, f) { return to_fall(c, f) }
    let t = c.rw(f + 0x60).wrapping_sub(1);
    c.ww(f + 0x60, t);
    let mut over = t == 0;
    if !over {
        anim_step(c, f);
        shake_off(c, f);
        if c.rb(f + 0x125) < 3 { return }
        // Shaking makes it pass faster.
        c.wb(f + 0x125, 0);
        let v = c.rw(f + FRAME_TIME);
        c.ww(f + FRAME_TIME, 1);
        let t = t.wrapping_sub(v);
        c.ww(f + 0x60, t);
        over = t as i16 <= 0;
    }
    if over { zero(c, f, [0x124, 0x1f0, STEP2]) }
    anim_step(c, f);
}
/// Counts new directions of the stick from the middle (2) and buttons (1); the computer tosses a coin.
fn shake_off(c: &mut Ctx, f: u32) {
    let by = if c.rb(f + HUMAN) != 0 {
        let last = c.rw(f + INPUT_LAST);
        let new = !last & c.rw(f + INPUT);
        2 * (last & 0xf == 0 && new & 0xf != 0) as u8 + (new & 0x770 != 0) as u8
    } else {
        let level = c.rw(f + LEVEL);
        let bits = c.rl(off(0x24_5474, level << 2));
        if bits >> (random(c) & 0x1f) & 1 == 0 { return }
        let n = if c.rb(f + OLD) != 0 { 0x10 } else { c.rb(f + CHARACTER) } as u32;
        c.code_b(0x7_a87c + n)
    };
    let v = c.rb(f + 0x125).wrapping_add(by);
    c.wb(f + 0x125, v);
}

/// The opponent of one who is hit at the edge of the screen goes back instead. `wall` is that edge.
fn push_opponent(c: &mut Ctx, f: u32, wall: u8) {
    let at = c.rl(f + PUSHES);
    let mut by = sx(c.rb(at));
    if by & 0x8000 != 0 { by = 0 } else { c.wl(f + PUSHES, at.wrapping_add(1)) }
    if c.rb(f + 0x19f) != 0 { return }
    let left = c.rw(f + 0x12a) & 0x8000 != 0;
    if wall != if left { 1 } else { 2 } { return }
    let it = other(c, f);
    let x = c.rw(it + X).wrapping_add(if left { by } else { by.wrapping_neg() });
    c.ww(it + X, x);
}
fn wall_at(c: &mut Ctx, f: u32) -> u8 {
    let v = c.rb(f + AT_WALL);
    if v != 0 { v } else { c.rb(f + 0x5b) }
}
fn fly_push(c: &mut Ctx, f: u32) {
    if c.rb(f + 0x19f) != 0 || c.rb(f + STEP2) < 4 { return }
    let wall = wall_at(c, f);
    push_opponent(c, f, wall);
}

/// Hit on the ground: shakes while both stand still, then slides back.
fn stagger(c: &mut Ctx, f: u32, step: u8) {
    if step == 0 { return stagger_begin(c, f) }
    let at = c.rl(f + 0x11e);
    let v = c.rb(at);
    if v != 0x11 {
        let x = c.rw(f + SHIFT_X).wrapping_add(sx(v));
        c.ww(f + SHIFT_X, x);
        c.wl(f + 0x11e, at.wrapping_add(1));
    }
    if hit_stop(c, f) { return }
    let at = c.rl(f + PUSHES);
    let v = sx(c.rb(at));
    if v & 0x8000 != 0 { return stagger_end(c, f) }
    c.wl(f + PUSHES, at.wrapping_add(1));
    let (by, wall) = if c.rb(f + 0x54) != 0 { (v, 2) } else { (v.wrapping_neg(), 1) };
    if c.rb(f + 0x19f) == 0 && (c.rb(f + AT_WALL) == wall || c.rb(f + 0x5b) == wall) {
        let it = other(c, f);
        let x = c.rw(it + X).wrapping_sub(by);
        c.ww(it + X, x);
    } else {
        let x = c.rw(f + X).wrapping_add(by);
        c.ww(f + X, x);
        if in_air(c, f) { return to_fall(c, f) }
    }
    hurt_low(c, f);
    anim_step(c, f);
}
fn stagger_begin(c: &mut Ctx, f: u32) {
    next(c, f + STEP);
    let own = c.rb(f + 0x2a4);
    let strength = if own != 0 { own - 1 } else { c.rb(f + STRENGTH) };
    c.wb(f + STRENGTH, strength);
    c.wl(f + 0x11e, 0x7_9238);
    c.ww(f + SHIFT_X, 0);
    let own = c.rb(f + 0x2a2);
    let push = if own != 0 { own - 1 } else { strength } as u32;
    let at = c.rw(0x7_9250 + 2 * push);
    c.wl(f + PUSHES, off(0x7_9250, at));
    face_the_hit(c, f);
    let kind = c.rb(f + KIND);
    // Electric shocks and fire have a picture of their own.
    let special = match kind {
        0x2a | 0x32 | 0x46 => 1,
        0x30 => 2,
        0x36 => 5,
        _ => 0,
    };
    if special != 0 {
        anim(c, f, 0x2c, special);
        return hit_dust(c, f);
    }
    let i = if matches!(kind, 0x16 | 0x2c | 0x38 | 0x40 | 0x42) { sx(c.rb(f + 0x12c)) << 1 } else { sx(kind) };
    let n = c.code_w(off(0x7_90d4, i));
    anim(c, f, n, strength);
    hit_dust(c, f);
    if strength == 2 && kind <= 2 { sweat(c, f, kind == 2) }
}
fn face_the_hit(c: &mut Ctx, f: u32) {
    let v = c.rb(f + 0x54) ^ 1;
    c.wb(f + FLIP, v);
}
fn stagger_end(c: &mut Ctx, f: u32) {
    // A debug switch.
    if c.rb(DEBUG) != 0 && c.rb(G + 0x93) & 0x44 == 0x40 { c.wb(f + 0x1ef, 0x2d) }
    c.wb(f + 0x16c, 1);
    c.wb(f + 0x1bf, 0);
    c.ww(f + SHIFT_X, 0);
    let frame = c.rl(f + ANIM);
    let blocks = c.rb(frame + 0x11) != 0;
    c.wb(f + 0x16e, if blocks { 2 } else { 1 });
    if blocks { return to_block_again(c, f) }
    if crouches(c, f) { return to_crouch(c, f) }
    let v = c.rb(f + HUMAN) == 0 && c.rb(f + KIND) == 0x20;
    c.wb(f + 0x196, v as u8);
    to_stand(c, f);
}
/// Blocks on after a blocked hit, or goes over to an attack, for which a human player needs some luck.
fn to_block_again(c: &mut Ctx, f: u32) {
    cancels_clear(c, f);
    c.ww(f + SHIFT_X, 0);
    let low = crouches(c, f);
    if c.rb(f + HUMAN) == 0 {
        announce(c, f);
        c.wb(f + 0x1ac, 1);
        script_after_move(c, f);
        return cpu_to_block_again(c, f, low);
    }
    face_each_other(c);
    c.wb(f + DOING, 8);
    c.wb(f + STEP, if low { 4 } else { 0 });
    if hit_before(c, f) { return special(c, f) }
    if random(c) & 1 != 0 { return }
    if if low { attack_crouching(c, f) } else { attack_standing(c, f) } { to_attack(c, f) }
}
/// Comes down on their feet after a hit in the air.
fn to_landed(c: &mut Ctx, f: u32) {
    cancels_clear(c, f);
    c.ww(f + SHIFT_X, 0);
    let human = c.rb(f + HUMAN) != 0;
    if !human {
        announce(c, f);
        script_after_move(c, f);
        c.wb(f + 0x258, 1);
        zero(c, f, [0x287, 0x288, 0x255]);
    }
    face_each_other(c);
    flags_clear(c, f);
    begin(c, f, 4, 4);
    c.wb(f + WAIT, 7);
    c.wb(f + AIR, 0);
    sound_at(c, 0x119_0051);
    if human && hit_before(c, f) { return special(c, f) }
    anim_first(c, f, 0xa);
    if human { return jump(c, f) }
    push_apart(c);
    if !cpu_reacts_after(c, f) { cpu_jump(c, f) }
}

/// Kinds 6 and 8 of hit: which picture is for standing and which for crouching is decided anew each frame, for the computer by
/// what it is hit with.
fn hurt_low(c: &mut Ctx, f: u32) {
    if !matches!(c.rb(f + KIND), 6 | 8) { return }
    let n = if c.rb(f + HUMAN) != 0 {
        if c.rw(f + INPUT) & 4 != 0 { 0x20 } else { 0x1e }
    } else {
        let it = other(c, f);
        let a = c.rl(it + ANIM);
        let with = c.rb(a + 0x17);
        if crouches(c, f) {
            if !matches!(with, 6 | 0x11 | 0x13 | 0x15 | 0x17 | 0x18 | 0x23 | 0x27 | 0x28 | 0x2f | 0x41) { return }
            0x1e
        } else {
            if !matches!(with, 4 | 5 | 0x12 | 0x14 | 0x26 | 0x2b | 0x37 | 0x38) { return }
            0x20
        }
    };
    anim_first(c, f, n);
}

fn hit_dust(c: &mut Ctx, f: u32) {
    let Some(o) = object_new(c) else { return };
    c.wb(o, 1);
    c.wb(o + TYPE, 0x35);
    c.wb(o + TYPE + 1, 1);
    c.ww(o + 0x26, f as u16);
    if c.rb(f + KIND) == 0x2a {
        c.wb(o + SPECIAL, 1);
        c.ww(o + PALETTE, 0xf);
    }
    let v = c.rb(f + FLIP);
    c.wb(o + ANGLE, v);
    let i = sx(c.rb(f + STRENGTH));
    let v = c.code_b(off(0x4_de02, i));
    c.wb(o + WAIT, v);
}
/// What a hard blow to the head makes fly; after one to the body only sometimes.
fn sweat(c: &mut Ctx, f: u32, body: bool) {
    let which = if body {
        let r = random(c) as u32 & 0x1f;
        let v = c.code_b(0x4_d0a0 + r);
        if v == 0 { return }
        v - 1
    } else {
        0
    };
    let Some(o) = object_new(c) else { return };
    c.wb(o, 1);
    c.wb(o + TYPE, 0x23);
    c.wb(o + TYPE + 1, if body { 2 } else { 0 });
    let which = if body { which } else { random(c) & 1 };
    c.wb(o + PLAYER, which);
    c.ww(o + 0x26, f as u16);
    let v = c.rb(f + PLAYER2);
    c.wb(o + 0x93, v);
}
fn earthquake(c: &mut Ctx) {
    if c.rb(G + 0xd68) != 0 || c.rb(G + 0x317) != 0 || c.rb(G + 0xddb) != 0 { return }
    let Some(o) = object_new(c) else { return };
    c.wb(o, 1);
    c.wb(o + TYPE, 0x36);
    c.wb(o + WAIT, 8);
    c.wb(G + 0xddb, 1);
}

/// Is lifted off the ground by the hit, in a small arc.
fn arc_begin(c: &mut Ctx, f: u32) {
    next(c, f + STEP);
    c.wb(f + 0x118, 0);
    c.wb(f + 0x145, 0);
    c.wb(f + AIR, 0xff);
    let left = c.rb(f + FLIP) != 0;
    launch(c, f, [0x200, 0, 0x5c0, 0x48], left);
    let v = c.rw(f + SPEED_X);
    c.ww(f + 0x12a, v);
    c.wl(f + PUSHES, 0x7_926a);
}
/// One frame of it; the wall it is at, or nothing while it sticks to the wall.
fn arc(c: &mut Ctx, f: u32, voice: bool) -> Option<u8> {
    let t = c.rb(f + 0x145);
    if t != 0 {
        c.wb(f + 0x118, 1);
        c.wb(f + 0x145, t - 1);
        if t != 1 { return None }
    }
    move_faster(c, f);
    let wall = wall_at(c, f);
    if wall != 0 && c.rb(f + 0x118) == 0 {
        if voice { voice_hurt(c, f) }
        at_the_wall(c, f);
    }
    Some(wall)
}
fn trip(c: &mut Ctx, f: u32, step: u8) {
    match step {
        0 => {
            next(c, f + STEP);
            face_the_hit(c, f);
            if c.rb(f + CHARACTER) == 0xe { c.wb(f + 0x259, 1) }
            announce(c, f);
            anim(c, f, 0x24, 0);
        }
        2 => {
            if hit_stop(c, f) { return }
            arc_begin(c, f);
            if c.rb(f + 0x123) != 0 { stars(c, f) }
        }
        4 => {
            let Some(wall) = arc(c, f, true) else { return };
            if land(c, f) {
                next(c, f + STEP);
                c.wb(f + AIR, 0);
                sound_at(c, 0x119_0051);
                anim(c, f, 0x24, 1);
                return on_the_floor(c, f);
            }
            push_opponent(c, f, wall);
            anim_step(c, f);
        }
        _ => lie(c, f, step - 6),
    }
}
fn hit_in_air(c: &mut Ctx, f: u32, step: u8) {
    match step {
        0 => {
            next(c, f + STEP);
            announce(c, f);
            c.wb(f + STEP2, 0);
            face_the_hit(c, f);
            anim(c, f, 0x2c, 0);
        }
        2 => {
            if hit_stop(c, f) { return }
            arc_begin(c, f);
            let y = c.rw(f + Y).wrapping_add(0x10);
            c.ww(f + Y, y);
        }
        _ => {
            let Some(wall) = arc(c, f, false) else { return };
            if c.rw(f + SPEED_Y) & 0x8000 != 0 && land(c, f) {
                safe_time(c, f);
                recovered(c, f);
                return to_landed(c, f);
            }
            push_opponent(c, f, wall);
            anim_step(c, f);
        }
    }
}
/// Stands for a second, then falls.
fn stand_and_fall(c: &mut Ctx, f: u32, step: u8) {
    match step {
        0 => {
            next(c, f + STEP);
            announce(c, f);
            c.wb(f + WAIT, 0x3c);
            return anim_first(c, f, 0x2e);
        }
        2 => {
            if !waited(c, f) { anim_step(c, f); return }
            next(c, f + STEP);
            c.wb(f + STEP2, 0);
            c.wl(f + PUSHES, 0x7_926a);
            fly_set(c, f, ([[0x200, 0, 0x600, 0x48], [0x280, 0, 0x280, 0x48], [0x100, 0x14, 0, 0]], 0x26));
            c.wb(f + 0x1fe, 0);
            c.ww(f + SPEED_Y, 0);
            c.ww(f + SPEED_X, 0);
            c.wb(f + 0x47, 0);
            fly(c, f);
            next(c, f + STEP);
            anim_first(c, f, 0x2e);
            if c.rb(f + 0x123) != 0 { stars(c, f) }
        }
        4 => {
            fly(c, f);
            if c.rw(f + SPEED_Y) & 0x8000 != 0 {
                next(c, f + STEP);
                anim(c, f, 0x26, 0);
            }
        }
        6 => {
            fly(c, f);
            if c.rb(f + 0x119) == 0 {
                next(c, f + STEP);
                return on_the_floor(c, f);
            }
        }
        _ => return lie(c, f, step - 8),
    }
    fly_push(c, f);
}

/// Thrown: how to fly is by the kind of throw. The damage comes at the touch of the floor.
pub fn thrown(c: &mut Ctx, f: u32) {
    const LOW: [u16; 4] = [0x280, 0, 0x280, 0x48];
    const REST: [u16; 4] = [0x100, 0x14, 0, 0];
    let kind = c.rb(f + 0x76);
    let step = c.rb(f + STEP);
    let fei = c.rb(f + CHARACTER) == 7;
    let flight = match kind {
        0 => ([[0x380, 0, 0x380, 0x48], LOW, REST], 0x30),
        2 => ([[0x200, 0, 0x600, 0x58], LOW, REST], 0x36),
        4 => ([[0x400, 0, 0x400, 0x58], [0x180, 0, 0x180, 0x48], REST], 0x30),
        6 => ([[0x300, 0, 0x600, 0x58], LOW, REST], 0x36),
        8 => ([[0x380, 0, 0xfa00, 0x80], [0x280, 0, 0x400, 0x48], REST], 0x30),
        0xa => ([[0xfe00, 0, if fei { 0x760 } else { 0x600 }, 0x58], [0xfd80, 0, 0x280, 0x48], [0xff00, 0xffec, 0, 0]], if fei { 0x52 } else { 0x30 }),
        0xc => ([[0x700, 0, 0x100, 0x58], [0x580, 0, 0x180, 0x48], [0x180, 0x14, 0, 0]], 0x30),
        0xe => ([[0x280, 0, 0x880, 0x58], LOW, REST], 0x36),
        _ => return dropped(c, f, step),
    };
    if step > 2 { return lie(c, f, step - 4) }
    if step == 0 {
        if !matches!(kind, 0 | 8) && hit_stop(c, f) { return }
        next(c, f + STEP);
        c.wb(f + STEP2, 0);
        fly_set(c, f, flight);
        c.wb(f + 0x12e, (kind == 8) as u8);
        if c.rw(f + HEALTH) & 0x8000 != 0 { voice_out(c, f, kind == 0xa) }
        if c.rb(f + 0x123) != 0 { return stars(c, f) }
    }
    fly_thrown(c, f);
    if c.rb(f + 0x119) == 0 { throw_ends(c, f) }
}
fn throw_ends(c: &mut Ctx, f: u32) {
    next(c, f + STEP);
    if c.rw(f + HEALTH) & 0x8000 == 0 { return on_the_floor(c, f) }
    c.wb(f + WAIT, 0xa);
    next(c, f + STATE);
    begin(c, f, 2, 0);
    flags_clear(c, f);
    zero(c, f, [0x190, 0x124, 0x1f0]);
}
/// Let go of in the air: lands, and waits for the damage.
fn dropped(c: &mut Ctx, f: u32, step: u8) {
    match step {
        0 => {
            if hit_stop(c, f) { return }
            next(c, f + STEP);
            c.wb(f + STEP2, 0);
            let left = c.rb(f + 0x54) == 0;
            launch(c, f, [0x280, 0, 0x280, 0x48], left);
            c.wb(f + 0x12e, 0);
        }
        2 => {
            move_faster(c, f);
            if c.rw(f + SPEED_Y) & 0x8000 != 0 && land(c, f) {
                next(c, f + STEP);
                anim(c, f, 0x26, 4);
            }
        }
        4 => {
            let health = c.rw(f + HEALTH);
            if health & 0x8000 != 0 { voice_out(c, f, false) }
            if health == c.rw(f + HEALTH_LAST) { return }
            next(c, f + STEP);
            c.ww(f + HEALTH_LAST, health);
            c.wb(f + WAIT, 0x12);
            anim(c, f, 0x26, 5);
        }
        6 => {
            if !waited(c, f) { return }
            next(c, f + STEP);
            c.wb(f + WAIT, 0x14);
            anim(c, f, 0x26, 4);
            if c.rb(f + 0x123) != 0 { stars(c, f) }
        }
        8 => if waited(c, f) { throw_ends(c, f) },
        _ => lie(c, f, step - 0xa),
    }
}
/// The damage of the throw.
fn thrown_damage(c: &mut Ctx, f: u32) {
    let by = c.rw(f + 0x78);
    if by == 0 { return }
    c.ww(f + 0x78, 0);
    for a in [HEALTH, HEALTH_LAST] {
        let v = c.rw(f + a).wrapping_sub(by);
        c.ww(f + a, v);
    }
    if c.rb(G + 0xd63) != 0 { return }
    let (a, it) = (c.rw(f + 0x7a), c.rb(f + PLAYER2) ^ 1);
    message_put(c, a, it as u16);
}
/// As `fly`, but for what happens at the wall and the floor.
fn fly_thrown(c: &mut Ctx, f: u32) {
    match c.rb(f + STEP2) {
        0 => {
            next(c, f + STEP2);
            c.wb(f + 0x119, 1);
            c.wb(f + 0x118, 0);
            c.wb(f + 0x145, 0);
            c.wb(f + AIR, 0xfe);
            let n = c.rw(f + 0x128);
            anim(c, f, n, 0);
        }
        2 => if !hit_stop(c, f) || c.rb(f + 0x47) == 0 {
            next(c, f + STEP2);
            fly_launch(c, f, 0);
        },
        4 => {
            let t = c.rb(f + 0x145);
            if t != 0 {
                c.wb(f + 0x118, 1);
                return c.wb(f + 0x145, t - 1);
            }
            move_faster(c, f);
            if at_wall(c, f) && c.rb(f + 0x118) == 0 {
                voice_hurt(c, f);
                at_the_wall(c, f);
                thrown_damage(c, f);
            }
            if c.rw(f + SPEED_Y) & 0x8000 == 0 || !land(c, f) { anim_step(c, f); return }
            thrown_damage(c, f);
            next(c, f + STEP2);
            dust(c, f);
            voice_hurt(c, f);
            if c.rb(f + 0x12e) != 0 { earthquake(c) }
            c.wb(f + WAIT, 4);
            c.wb(f + AIR, 0);
            let n = c.rw(f + 0x128);
            anim(c, f, n, 1);
        }
        // Throws have no other set of pictures, though 1FE could ask for one.
        step => fly_bounce(c, f, step, 0),
    }
}
