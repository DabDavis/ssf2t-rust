//! What a fighter does: standing, walking, crouching, jumping, blocking, being hit and knocked out. `DOING` says which, and
//! STEP how far it is. Attacks and special moves are the characters' own, and still the original's.
use super::{fighter::*, hurt::{hurt, thrown}, input::random, object::*, pool::object_new, sound::*, vars::{obj::*, *}, *};

/// Sounds take the upper half of d1 and all of d3 along, so those are compared in play by the sound commands.
const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

/// Functions of fighter a6.
macro_rules! f {
    ($f:ident) => { |c| { let f = c.a(6); $f(c, f) } };
}

entries! {
    0x00434c => walk_set(D0) f!(walk_set);
    0x004372 => walk(D0 | D2 | A0) f!(walk);
    0x0047d4 => throw_escape(D0 | D1 | D2 | A0) f!(throw_escape);
    0x00503c => fighter_extra(D0 | A0 | A4) f!(fighter_extra);
    0x005078 => fighter_new(D0 | D1 | A0 | A4) f!(fighter_new);
    0x005196 => held(JUNK) f!(held);
    0x005246 => walk_anim(D0 | D1 | D2 | D6 | A0 | A4) |c| { let (f, n) = (c.a(6), c.dw(1)); walk_anim(c, f, n) };
    0x04dd78 => dust(D0 | A0 | A4) f!(dust);
    0x078270 => fighter_human(JUNK) f!(fighter_human);
    0x0782fe => stand(JUNK) f!(stand);
    0x0784a6 => to_stand(JUNK) f!(to_stand);
    0x078508 => to_crouch(JUNK) f!(to_crouch);
    0x0786d4 => special_after_hit(D1 | A0 | A1 | A2 | A3 | ZF) |c| { let f = c.a(6); let v = special_after_hit(c, f); c.set_z(!v); c.set_d(0, v as u32) };
    0x078794 => announce(D0 | A4) f!(announce);
    0x078866 => crouch(JUNK) f!(crouch);
    0x07895c => jump(JUNK) f!(jump);
    0x078b6e => turn(JUNK) f!(turn);
    0x078c56 => block(JUNK) f!(block);
    0x078dc6 => attack(JUNK) f!(attack);
    0x078e9c => special(JUNK) f!(special);
    0x079432 => voice_hurt(D1) f!(voice_hurt);
    0x079ae4 => over(JUNK) f!(over);
    0x07a290 => knocked_out(JUNK) f!(knocked_out);
    0x07a2ac => voice_out(D0 | A0) |c| { let f = c.a(6); voice_out(c, f, false) };
    0x07a88e => fly(JUNK) f!(fly);
    0x07ac78 => hurt_check(JUNK) f!(hurt_check);
    0x07ad94 => lead_settle(D0) f!(lead_settle);
    0x07ae8c => mask_off(D0 | D1 | D2 | A0 | A4) f!(mask_off);
    0x07b038 => round_over(JUNK) f!(round_over);
    0x07b33c => to_block(JUNK) f!(to_block);
    0x07b356 => to_block_low(JUNK) f!(to_block_low);
    0x07b372 => to_attack(JUNK) f!(to_attack);
    0x07b3a4 => to_fall(JUNK) f!(to_fall);
    0x07b3da => to_turn(JUNK) f!(to_turn);
    0x07b454 => crouch_down(JUNK) f!(crouch_down);
    0x07b47c => to_jump(JUNK) f!(to_jump);
    0x07ee60 => block_hold(0) |c| { let f = c.a(6); c.wb(f + 0x280, 3) };
    0x07f018 => cancel_times(D0) f!(cancel_times);
    0x07f06e => dizzy(D0 | D1 | A0) f!(dizzy);
}

/// Values of DOING.
const STAND: u8 = 0;
const CROUCH: u8 = 2;
const JUMP: u8 = 4;
const TURN: u8 = 6;
const BLOCK: u8 = 8;
const ATTACK: u8 = 0xa;
const HURT: u8 = 0xe;
const WON: u8 = 0x10;
const LOST: u8 = 0x12;
const THROWN: u8 = 0x14;

pub fn begin(c: &mut Ctx, f: u32, what: u8, step: u8) {
    c.wb(f + DOING, what);
    c.wb(f + STEP, step);
    c.wb(f + STEP2, 0);
}
pub fn next(c: &mut Ctx, a: u32) {
    let v = c.rb(a).wrapping_add(2);
    c.wb(a, v);
}
pub fn anim(c: &mut Ctx, f: u32, n: u16, i: u8) {
    fighter_anim(c, f, 0x10_0088, n, i);
}
pub fn anim_first(c: &mut Ctx, f: u32, n: u16) {
    fighter_anim(c, f, 0x10_0110, n, 0);
}
/// Walking forwards, backwards or on the spot: the variant is by stick and facing.
pub fn walk_anim(c: &mut Ctx, f: u32, n: u16) {
    let i = c.rb(f + WALK) ^ c.rb(f + FLIP);
    fighter_anim(c, f, 0x10_0000, n, i);
}
/// Another animation at the same place as the one shown.
pub fn anim_same(c: &mut Ctx, f: u32, n: u16) {
    let (i, t) = (c.rb(f + FRAME_FLAGS + 1), c.rw(f + FRAME_TIME));
    c.set_dw(3, t);
    anim(c, f, n, i);
    c.ww(f + FRAME_TIME, t);
}
pub fn anim_over(c: &mut Ctx, f: u32) -> bool {
    c.rw(f + FRAME_FLAGS) & 0x8000 != 0
}
fn human(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + HUMAN) != 0
}
/// The character's number in tables of functions.
fn who(c: &mut Ctx, f: u32) -> u8 {
    if c.rb(f + OLD) != 0 { return 0x10 }
    let n = c.rb(f + CHARACTER);
    if c.rb(f + 0x3b6) != 0 { n.wrapping_add(0x11) } else { n }
}
/// Calls the character's own function from a table; its result if it has one.
fn own(c: &mut Ctx, f: u32, table: u32) -> bool {
    let n = who(c, f);
    let at = c.code_l(table + 4 * n as u32);
    c.set_a(6, wide(f));
    c.set_d(0, 0);
    c.call(at);
    c.c.sr & m68k::Z == 0
}
pub fn attack_standing(c: &mut Ctx, f: u32) -> bool {
    own(c, f, 0x7_b15e)
}
pub fn attack_crouching(c: &mut Ctx, f: u32) -> bool {
    own(c, f, 0x7_b206)
}
fn stick(c: &mut Ctx, f: u32) -> u16 {
    c.rw(f + INPUT) & 0xf
}
fn holds_up(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + 0x1ad) == 0 && stick(c, f) & 8 != 0
}
fn holds_down(c: &mut Ctx, f: u32) -> bool {
    stick(c, f) & 4 != 0
}
pub fn stopped(c: &mut Ctx) -> bool {
    c.rb(OVER) != 0
}
fn blocking(c: &mut Ctx, f: u32) -> bool {
    blocks(c, f) != 0
}
pub fn flags_clear(c: &mut Ctx, f: u32) {
    c.wb(f + 0x1b2, 0);
    move_flags_clear(c, f);
}
pub fn at_wall(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + 0x5b) != 0 || c.rb(f + AT_WALL) != 0
}

/// WALK by the stick: 1 right, 0 left, else the last with bit 1.
fn walk_set(c: &mut Ctx, f: u32) {
    let s = stick(c, f);
    let v = if s & 1 != 0 { 1 } else if s & 2 != 0 { 0 } else { c.rb(f + WALK) | 2 };
    c.wb(f + WALK, v);
}

/// Moves by the character's walking speed, 1/256 pixels: forwards, backwards and two for standing.
pub fn walk(c: &mut Ctx, f: u32) {
    let i = sx(c.rb(f + WALK) ^ c.rb(f + FLIP)) << 2;
    let at = off(c.rl(f + 0x30), i);
    let mut x = c.rw(at);
    if c.rb(f + FLIP) != 0 { x = x.wrapping_neg() }
    for (to, v) in [(X, x), (Y, c.rw(at + 2))] {
        let p = c.rl(f + to).wrapping_add((v as i16 as i32 as u32) << 8);
        c.wl(f + to, p);
    }
}

/// A held fighter may soften the throw with the stick and a strong button, within 14 frames; the computer
/// tosses a coin.
pub fn throw_escape(c: &mut Ctx, f: u32) {
    let person = human(c, f);
    if person && c.rb(f + 0x3b6) != 0 { return }
    let it = other(c, f);
    let t = c.rb(f + 0x2bc);
    if c.rb(it + 0x2bf) != 0 || t >= 0xe || c.rb(f + 0x2bd) != 0 { return }
    let soft = if person {
        c.wb(f + 0x2bc, t + 1);
        let now = c.rw(f + INPUT);
        now & 3 != 0 && now & !c.rw(f + INPUT_LAST) & 0x660 != 0
    } else {
        c.wb(f + 0x2bc, 0x10);
        let table = if matches!(c.rw(G + 0x2ce), 4 | 6 | 8) { 0x24_53f4 } else { 0x24_5374 };
        let level = c.rw(f + LEVEL);
        let bits = c.rl(off(table, level << 2));
        bits >> (random(c) & 0x1f) & 1 != 0
    };
    if soft { c.wb(f + 0x2bd, 1) }
}

/// Held by the opponent: where their frame says, in the picture it says.
pub fn held(c: &mut Ctx, f: u32) {
    let it = other(c, f);
    let by = if c.rb(it + OLD) != 0 { 0x10 } else { sx(c.rb(it + CHARACTER)) };
    let table = c.rl(off(0x10_0228, by << 2));
    let me = c.rb(f + CHARACTER) as u32;
    let at = c.rw(table + 2 * me);
    let frame = c.rl(it + ANIM);
    let n = c.rb(frame + 0x10) as u16;
    let a = off(off(table, at), n << 3);
    let flip = c.rb(it + FLIP);
    let mut x = c.rw(a);
    if flip != 0 { x = x.wrapping_neg() }
    let x = x.wrapping_add(c.rw(it + X));
    c.ww(f + X, x);
    let y = c.rw(a + 2).wrapping_add(c.rw(it + Y));
    c.ww(f + Y, y);
    let flags = c.rw(a + 4) as u8;
    let front = flags & 1 ^ c.rb(f + PLAYER2) ^ 1;
    c.wb(FRONT, front);
    c.wb(f + FLIP, flags >> 5 & 1 ^ flip);
    let i = c.rw(a + 6) as u8;
    anim(c, f, 0x3e, i);
}

/// Sets a fighter up for a round.
pub fn fighter_new(c: &mut Ctx, f: u32) {
    c.wb(f + ACTIVE, 1);
    c.wb(f + SHOWN, 1);
    let (old, person) = (c.rb(f + OLD) != 0, human(c, f));
    let third = person && c.rb(f + 0x3b6) != 0;
    let me = c.rb(f + CHARACTER);
    let n = if old { 0x10 } else if third { me.wrapping_add(0x11) } else { me } as u32;
    let boxes = c.rl(0x10_026c + 4 * if old && !person { 0x23 } else { n });
    c.wl(f + BOXES, boxes);
    for i in [0, 2] {
        let v = c.rw(0x7_f7ba + 4 * n + i);
        c.ww(f + 0x6c + i, v);
    }
    // Vega's mask and claw are drawn over him.
    c.wb(f + 0x14c, (me == 0xb) as u8);
    if me == 0xb { c.wl(f + 0x1b4, 0xb_8eec) }
    if c.rb(G + 0xd68) != 0 || c.rb(G + 0x317) != 0 {
        c.ww(f + HEALTH, 1);
        c.ww(f + HEALTH_LAST, 1);
    }
    if me == 1 {
        if let Some(o) = object_new(c) {
            c.wb(o, 1);
            c.wb(o + TYPE, 0x4f);
            c.ww(o + 0x26, f as u16);
        }
    }
    if me == 0xf {
        for i in 0..2 {
            let Some(o) = object_new(c) else { break };
            c.wb(o, 1);
            c.wb(o + TYPE, 0x69);
            c.wb(o + TYPE + 1, i);
            c.wl(o + 0x26, wide(f));
        }
    }
    c.wl(f + 0x38, 0x24_e1f4 + 0x20 * n);
}

/// One more object that goes with each fighter.
pub fn fighter_extra(c: &mut Ctx, f: u32) {
    if c.rb(G + 0x349) != 0 && c.rb(G + 0x363) == 0 { return }
    let Some(o) = object_new(c) else { return };
    c.wb(o, 1);
    c.wb(o + TYPE, 0x8f);
    c.ww(o + 0x26, f as u16);
    let player = c.rb(f + PLAYER2);
    c.wb(o + PLAYER, player);
    // Original: looks for the player's number in the new object, far behind its end.
    let list = if c.rb(o + PLAYER2) != 0 { 0xe } else { 0xc };
    c.wb(o + LIST, list);
}

/// Dust where a fighter falls.
pub fn dust(c: &mut Ctx, f: u32) {
    let Some(o) = object_new(c) else { return };
    c.wb(o, 1);
    c.wb(o + TYPE, 0x35);
    let kind = c.rb(f + 0x190);
    if kind != 0 {
        c.wb(o + SPECIAL, 1);
        c.ww(o + PALETTE, if kind == 2 { 6 } else { 0xf });
    }
    for a in [X, Y] {
        let v = c.rw(f + a);
        c.ww(o + a, v);
    }
    let v = c.rb(f + FLIP);
    c.wb(o + ANGLE, v);
}

/// A human player's fighter, for one frame.
fn fighter_human(c: &mut Ctx, f: u32) {
    match c.rb(f + STATE) {
        0 => {
            next(c, f + STATE);
            fighter_new(c, f);
            fighter_extra(c, f);
            c.wb(f + WALK, 2);
            c.wb(f + WALK_SHOWN, 2);
            anim_first(c, f, 2);
        }
        2 => alive(c, f),
        _ => knocked_out(c, f),
    }
}

fn alive(c: &mut Ctx, f: u32) {
    c.wb(f + 0x169, 0);
    let it = other(c, f);
    // While the opponent's 1FA is set everything here stands still.
    let still = c.rb(it + 0x1fa) != 0;
    if !still {
        // The stick's motions for the character's special moves.
        own(c, f, 0x7_b0b4);
    }
    if c.rb(G + 0x2f3) != 0 { anim_step(c, f); return }
    if c.rb(it + 0x1fa) != 0 { return }
    fighter_timers(c, f);
    if c.rb(f + THROWING) & 0x80 != 0 {
        throw_escape(c, f);
        return held(c, f);
    }
    match c.rb(f + DOING) {
        STAND => stand(c, f),
        CROUCH => crouch(c, f),
        JUMP => jump(c, f),
        TURN => turn(c, f),
        BLOCK => block(c, f),
        ATTACK => attack(c, f),
        WON | LOST => over(c, f),
        HURT => hurt(c, f),
        THROWN => thrown(c, f),
        n => {
            let at = c.code_w(0x7_82e8 + n as u32);
            c.set_a(6, wide(f));
            c.set_d(0, n as u32);
            c.call(off(0x7_82e8, at));
        }
    }
    hurt_check(c, f);
}

fn stand(c: &mut Ctx, f: u32) {
    if c.rb(f + STEP) == 0 {
        next(c, f + STEP);
        c.wb(f + AIR, 0);
        flags_clear(c, f);
        let n = who(c, f) as u32;
        c.wl(f + 0x30, 0x7_b912 + 0x10 * n);
        walk_anim(c, f, 0);
    }
    walk_set(c, f);
    // Debug switches: another character at the touch of a button.
    if c.rb(DEBUG) != 0 && c.rb(G + 0x92) & 0x10 != 0 {
        c.set_a(6, wide(f));
        if c.rw(f + INPUT) & !c.rw(f + INPUT_LAST) == 0x30 {
            let v = c.rb(f + 0x3b1).wrapping_add(1) & 7;
            c.wb(f + 0x3b1, v);
            return c.call(0x7_8426);
        }
        c.call(0x7_83dc);
        if c.c.sr & m68k::Z == 0 { return c.call(0x7_83f8) }
    }
    if stopped(c) { return round_over(c, f) }
    if !faces_right(c, f) { return to_turn(c, f) }
    if holds_down(c, f) { return crouch_down(c, f) }
    if attack_standing(c, f) { return to_attack(c, f) }
    if holds_up(c, f) { return to_jump(c, f) }
    if blocking(c, f) { return to_block(c, f) }
    if in_air(c, f) { return to_fall(c, f) }
    let now = c.rb(f + WALK);
    if now != c.rb(f + WALK_SHOWN) {
        c.wb(f + WALK_SHOWN, now);
        walk_anim(c, f, 0);
    }
    anim_step(c, f);
    walk(c, f);
}

/// Above the floor (28 hex); one below it is put on it.
pub fn in_air(c: &mut Ctx, f: u32) -> bool {
    let v = c.rw(f + Y) > 0x28;
    if !v { c.ww(f + Y, 0x28) }
    v
}

/// What comes after a move: standing, or at once the special move whose motion was made meanwhile.
pub fn to_stand(c: &mut Ctx, f: u32) {
    cancels_clear(c, f);
    c.ww(f + SHIFT_X, 0);
    if !human(c, f) {
        announce(c, f);
        c.set_a(6, wide(f));
        c.call(0x7_bd36);
        return c.call(0x7_be9c);
    }
    face_each_other(c);
    walk_set(c, f);
    let v = c.rb(f + WALK) | 2;
    c.wb(f + WALK, v);
    c.wb(f + WALK_SHOWN, v);
    flags_clear(c, f);
    begin(c, f, STAND, 0);
    if hit_before(c, f) { return special(c, f) }
    stand(c, f);
}
pub fn to_crouch(c: &mut Ctx, f: u32) {
    cancels_clear(c, f);
    if !human(c, f) {
        announce(c, f);
        c.ww(f + SHIFT_X, 0);
        c.set_a(6, wide(f));
        c.call(0x7_bd36);
        return c.call(0x7_bf0a);
    }
    face_each_other(c);
    c.ww(f + SHIFT_X, 0);
    flags_clear(c, f);
    begin(c, f, CROUCH, 0);
    if hit_before(c, f) { return special(c, f) }
    anim(c, f, 4, 2);
    crouch(c, f);
}
/// 16C: it was being hit until now. A special move started right then is a reversal.
pub fn hit_before(c: &mut Ctx, f: u32) -> bool {
    if c.rb(f + 0x16c) == 0 { return false }
    c.wb(f + 0x16c, 0);
    announce(c, f);
    special_after_hit(c, f)
}
fn special_after_hit(c: &mut Ctx, f: u32) -> bool {
    if !own(c, f, 0x7_8710) { return false }
    let v = c.rb(f + FACE_RIGHT);
    c.wb(f + FLIP, v);
    c.wb(f + 0x291, 4);
    c.wb(f + 0x292, 0);
    true
}
pub fn cancels_clear(c: &mut Ctx, f: u32) {
    c.wb(f + 0x195, 0);
    c.wb(f + 0x2b0, 0);
}

/// Leaves a text for the opponent (291, 292: which): hits in a row (1F4), or what 2C2 stands for at a knockout.
pub fn announce(c: &mut Ctx, f: u32) {
    let it = other(c, f);
    let hits = c.rb(f + 0x1f4);
    if hits != 0 {
        c.wb(it + 0x291, 1);
        c.wb(it + 0x292, hits - 1);
        let v = c.rb(f + 0x2c0);
        c.wb(it + 0x2c1, v);
    } else if c.rw(f + HEALTH) & 0x8000 != 0 && c.rw(it + HEALTH) & 0x8000 == 0 && c.rb(f + 0x2c2) != 0 {
        c.wb(it + 0x291, 5);
        c.wb(it + 0x292, 0);
    }
    c.wb(f + 0x1f4, 0);
    c.wb(f + 0x2c0, 0);
}

fn crouch(c: &mut Ctx, f: u32) {
    let first = c.rb(f + STEP) == 0;
    anim_step(c, f);
    if in_air(c, f) { return to_fall(c, f) }
    if stopped(c) { return round_over(c, f) }
    if !faces_right(c, f) { return to_turn(c, f) }
    if holds_down(c, f) {
        if attack_crouching(c, f) { return to_attack(c, f) }
        if blocking(c, f) { return to_block_low(c, f) }
        // On the way up: down again.
        if !first && c.rb(f + FLIP) != 2 {
            c.wb(f + STEP, 0);
            anim_same(c, f, 4);
        }
        return;
    }
    if attack_standing(c, f) { return to_attack(c, f) }
    if holds_up(c, f) { return to_jump(c, f) }
    if blocking(c, f) { return to_block(c, f) }
    if !first {
        if anim_over(c, f) { to_stand(c, f) }
    } else if c.rb(f + FRAME_FLAGS + 1) != 2 {
        next(c, f + STEP);
        anim_same(c, f, 6);
    }
}

pub fn jump(c: &mut Ctx, f: u32) {
    match c.rb(f + STEP) {
        // Leaving the ground.
        0 => {
            anim_step(c, f);
            if c.rb(f + FRAME_FLAGS + 1) != 0 { return }
            next(c, f + STEP);
            c.wb(f + AIR, 1);
            c.wb(f + 0x1b2, 1);
        }
        2 => {
            let attacks = own(c, f, 0x7_b2ae);
            if !attacks { return jump_fly(c, f) }
            let special = c.c.sr & m68k::N != 0;
            cancel_times(c, f);
            c.wb(f + 0x18b, 1);
            c.wb(f + 0x1b2, 1);
            if !special {
                c.wb(f + STEP, 6);
                return jump_attack(c, f);
            }
            c.wb(f + STEP, 0);
            c.wb(f + STEP2, 0);
            if hit_stop(c, f) { return }
            move_faster(c, f);
            anim_step(c, f);
        }
        4 => landed(c, f),
        6 => jump_attack(c, f),
        // Pushing off from the wall.
        _ => push_off(c, f),
    }
}
pub fn push_off(c: &mut Ctx, f: u32) {
    let t = c.rb(f + 0x12d).wrapping_sub(1);
    c.wb(f + 0x12d, t);
    if t != 0 { return }
    c.wb(f + STEP, 2);
    c.wb(f + 0x126, 9);
    let flip = c.rb(f + FLIP) ^ 1;
    c.wb(f + FLIP, flip);
    launch(c, f, [0x400, 5, 0x600, 0x48], flip == 0);
    let chun = c.rb(f + CHARACTER) == 5;
    anim_first(c, f, if chun { 0x4e } else { 0x52 });
}
/// 47: both stand still for a moment after a hit.
pub fn hit_stop(c: &mut Ctx, f: u32) -> bool {
    let t = c.rb(f + 0x47);
    if t != 0 { c.wb(f + 0x47, t - 1) }
    t != 0
}
fn jump_attack(c: &mut Ctx, f: u32) {
    if hit_stop(c, f) { return }
    count_down(c, f + 0x195);
    jump_fly(c, f)
}
fn jump_fly(c: &mut Ctx, f: u32) {
    count_down(c, f + 0x2b0);
    move_faster(c, f);
    if c.rw(f + SPEED_Y) & 0x8000 != 0 && land(c, f) { return touch_down(c, f) }
    if !wall_jump(c, f) { anim_step(c, f); }
}

/// Speeds and what slows them, x then y; `left`: to the left.
pub fn launch(c: &mut Ctx, f: u32, [x, by_x, y, by_y]: [u16; 4], left: bool) {
    let turn = |v: u16| if left { v.wrapping_neg() } else { v };
    for (a, v) in [(SPEED_X, turn(x)), (BRAKE_X, turn(by_x)), (SPEED_Y, y), (BRAKE_Y, by_y)] { c.ww(f + a, v) }
}

/// Chun-Li and Vega push off from the edge of the screen, with the stick away from it.
fn wall_jump(c: &mut Ctx, f: u32) -> bool {
    let Some(wall) = (if stopped(c) { None } else { wall_near(c, f) }) else { return false };
    if c.rw(f + INPUT) >> (wall & 0x1f) & 1 == 0 { return false }
    wall_touch(c, f, wall, 8);
    cancels_clear(c, f);
    true
}
/// The wall such a fighter can push off from now: 0 left, 1 right.
pub fn wall_near(c: &mut Ctx, f: u32) -> Option<u8> {
    if !matches!(c.rb(f + CHARACTER), 5 | 0xb) { return None }
    let t = c.rb(f + 0x126);
    if t != 0 {
        c.wb(f + 0x126, t - 1);
        return None;
    }
    if c.rw(f + Y) < 0x68 || c.rw(f + SPEED_X) == 0 { return None }
    let mut wall = c.rb(f + 0x5b);
    if wall == 0 { wall = c.rb(f + AT_WALL) }
    (wall != 0).then(|| wall - 1)
}
pub fn wall_touch(c: &mut Ctx, f: u32, wall: u8, step: u8) {
    c.wb(f + FLIP, wall);
    c.wb(f + STEP, step);
    c.wb(f + 0x12d, 6);
    move_flags_clear(c, f);
    sound_at(c, 0x119_0051);
    let chun = c.rb(f + CHARACTER) == 5;
    anim_first(c, f, if chun { 0x4c } else { 0x50 });
}

fn touch_down(c: &mut Ctx, f: u32) {
    flags_clear(c, f);
    c.wb(f + STEP, 4);
    c.wb(f + 0x1e, 7);
    c.wb(f + AIR, 0);
    sound_at(c, 0x119_0051);
    anim_first(c, f, 0xa);
    if stopped(c) { return round_over(c, f) }
    c.wb(f + 0x2be, 1);
    if !faces_right(c, f) { return to_turn(c, f) }
    c.wb(f + 0x2be, 0);
}
fn landed(c: &mut Ctx, f: u32) {
    if stopped(c) { return round_over(c, f) }
    if !faces_right(c, f) { return to_turn(c, f) }
    if holds_down(c, f) {
        c.wb(f + 0x1e, 0);
        return crouch_down(c, f);
    }
    if attack_standing(c, f) { return to_attack(c, f) }
    if holds_up(c, f) { return to_jump(c, f) }
    if blocking(c, f) { return to_block(c, f) }
    let t = c.rb(f + 0x1e).wrapping_sub(1);
    c.wb(f + 0x1e, t);
    if t == 0 { to_stand(c, f) }
}

fn turn(c: &mut Ctx, f: u32) {
    let first = c.rb(f + STEP) == 0;
    anim_step(c, f);
    if stopped(c) { return round_over(c, f) }
    if holds_down(c, f) {
        if first { next(c, f + STEP) }
        if attack_crouching(c, f) { return to_attack(c, f) }
        if blocking(c, f) { return to_block_low(c, f) }
        if anim_over(c, f) { return to_crouch(c, f) }
        if first { anim_turn(c, f, 0xe) }
        return;
    }
    if first && stick(c, f) & 3 != 0 { return to_stand(c, f) }
    if attack_standing(c, f) { return to_attack(c, f) }
    if holds_up(c, f) { return to_jump(c, f) }
    if blocking(c, f) { return if first { to_block(c, f) } else { to_block_low(c, f) } }
    if anim_over(c, f) { return to_stand(c, f) }
    if !first {
        c.wb(f + STEP, 0);
        anim_turn(c, f, 0xc);
    }
}
/// As `anim_same`, which keeps the time in another register.
pub fn anim_turn(c: &mut Ctx, f: u32, n: u16) {
    let d3 = c.d(3);
    anim_same(c, f, n);
    c.set_d(3, d3);
}

/// Steps: 0 blocking, 2 no longer, 4 blocking low, 6 no longer.
fn block(c: &mut Ctx, f: u32) {
    let step = c.rb(f + STEP);
    if step & 2 == 0 {
        if stopped(c) { return round_over(c, f) }
        if !faces_right(c, f) {
            c.wb(f + 0x280, 3);
            let low = holds_down(c, f);
            c.wb(f + 0x281, 1 + low as u8);
            return to_turn(c, f);
        }
    }
    anim_step(c, f);
    if step & 2 != 0 && anim_over(c, f) { return if step == 2 { to_stand(c, f) } else { to_crouch(c, f) } }
    let on = blocking(c, f);
    let low = holds_down(c, f);
    let to = if on { 0 } else { 2 } | if low { 4 } else { 0 };
    if to != step {
        c.wb(f + STEP, to);
        anim_same(c, f, [0x12, 0x14, 0x16, 0x18][to as usize / 2]);
    }
    if if low { attack_crouching(c, f) } else { attack_standing(c, f) } { return to_attack(c, f) }
    if holds_up(c, f) { to_jump(c, f) }
}

/// A normal attack: the character's own function.
fn attack(c: &mut Ctx, f: u32) {
    if c.rb(f + 0x47) == 0 {
        if c.rb(f + THROWING) != 0 { cancels_clear(c, f) }
        count_down(c, f + 0x195);
    }
    count_down(c, f + 0x2b0);
    c.wb(f + 0x18b, 1);
    let n = who(c, f);
    let at = c.code_l(0x7_8e18 + 4 * n as u32);
    c.set_a(6, wide(f));
    c.set_d(0, 4 * n as u32);
    c.call(at);
}
/// A special move.
pub fn special(c: &mut Ctx, f: u32) {
    cancels_clear(c, f);
    c.wb(f + 0x280, 0);
    let n = who(c, f);
    let at = c.code_l(0x7_8eca + 4 * n as u32);
    c.set_a(6, wide(f));
    c.set_d(0, 4 * n as u32);
    c.call(at);
}

pub fn round_over(c: &mut Ctx, f: u32) {
    flags_clear(c, f);
    c.wb(f + 0x124, 0);
    c.wb(f + 0x1f0, 0);
    let (over, me) = (c.rb(OVER), c.rb(f + PLAYER2));
    let (what, how) = if over & 0x80 != 0 { (LOST, 4) } else if over >> (me & 7) & 1 != 0 { (WON, 0) } else { (LOST, 2) };
    begin(c, f, what, 0);
    c.wb(f + 0x1a3, how);
    anim_first(c, f, 2);
}
/// The round is over: stands for a moment, waits for DEB to clear, then shows joy, or that it has lost. 1A3: 0 won, 2 lost,
/// 4 a draw, 6 joy at once.
pub fn over(c: &mut Ctx, f: u32) {
    let (how, step) = (c.rb(f + 0x1a3), c.rb(f + STEP));
    if how == 6 || how == 0 && step == 8 {
        // Original: 10 for the old characters, but nothing of their own for 3B6.
        let n = if c.rb(f + OLD) != 0 { 0x10 } else { c.rb(f + CHARACTER) } as u32;
        let at = c.code_l(0x7_9b66 + 4 * n);
        c.set_a(6, wide(f));
        c.set_d(0, 4 * n);
        // Some toss a coin for the pose with a bit of d2, of which they set only the lower half; the upper is 0 in the original.
        c.set_d(2, 0);
        return c.call(at);
    }
    let go = match step {
        0 => {
            c.wb(f + 0x1e, 5);
            true
        }
        4 => {
            let go = c.rb(G + 0xdeb) == 0;
            if go { c.wb(f + 0x1e, 0x28) }
            go
        }
        8 => {
            if how == 2 { anim_step(c, f); }
            return;
        }
        _ => {
            let t = c.rb(f + 0x1e).wrapping_sub(1);
            c.wb(f + 0x1e, t);
            t == 0
        }
    };
    if go { next(c, f + STEP) }
    if go && step == 6 && how != 0 {
        c.wb(f + 0x1a0, 1);
        return anim_first(c, f, 0x3c);
    }
    if !(how == 4 && step == 0) && human(c, f) && in_air(c, f) { to_fall(c, f) }
}
fn to_block(c: &mut Ctx, f: u32) {
    begin(c, f, BLOCK, 0);
    c.wb(f + 0x280, 0);
    anim_first(c, f, 0x12);
}
fn to_block_low(c: &mut Ctx, f: u32) {
    begin(c, f, BLOCK, 4);
    c.wb(f + 0x280, 0);
    anim_first(c, f, 0x16);
}
pub fn to_attack(c: &mut Ctx, f: u32) {
    begin(c, f, ATTACK, 0);
    c.wb(f + 0x280, 0);
    c.wb(f + 0x2be, 0);
    c.wb(f + 0x18b, 1);
    cancel_times(c, f);
}
pub fn to_fall(c: &mut Ctx, f: u32) {
    begin(c, f, JUMP, 2);
    c.wb(f + 0x280, 0);
    launch(c, f, [0, 0, 0, 0x48], false);
    c.wb(f + AIR, 1);
    anim_first(c, f, 0x10);
}
fn to_turn(c: &mut Ctx, f: u32) {
    let v = c.rb(f + FACE_RIGHT);
    c.wb(f + FLIP, v);
    let low = holds_down(c, f);
    if if low { attack_crouching(c, f) } else { attack_standing(c, f) } { return to_attack(c, f) }
    c.wb(f + 0x2be, 0);
    if low {
        if blocking(c, f) { return to_block_low(c, f) }
        begin(c, f, TURN, 2);
        return anim_first(c, f, 0xe);
    }
    if holds_up(c, f) { return to_jump(c, f) }
    if blocking(c, f) { return to_block(c, f) }
    if stick(c, f) & 3 != 0 { return to_stand(c, f) }
    begin(c, f, TURN, 0);
    anim_first(c, f, 0xc);
}
fn crouch_down(c: &mut Ctx, f: u32) {
    if attack_crouching(c, f) { return to_attack(c, f) }
    if blocking(c, f) { return to_block_low(c, f) }
    begin(c, f, CROUCH, 0);
    anim_first(c, f, 4);
}
/// Each character has speeds for jumping forwards, backwards and up.
fn to_jump(c: &mut Ctx, f: u32) {
    begin(c, f, JUMP, 0);
    c.wb(f + 0x280, 0);
    walk_set(c, f);
    let n = who(c, f) as u32;
    let flip = c.rb(f + FLIP);
    let i = sx(c.rb(f + WALK) ^ flip) << 3;
    let at = off(0x7_b4f2 + 0x20 * n, i);
    let v = [0, 2, 4, 6].map(|i| c.rw(at + i));
    launch(c, f, v, flip != 0);
    walk_anim(c, f, 8);
}

/// For how long the attack that begins now can still become another.
fn cancel_times(c: &mut Ctx, f: u32) {
    let n = if c.rb(f + OLD) != 0 { 0x10 } else { c.rb(f + CHARACTER) } as u32;
    if human(c, f) && c.rb(f + 0x3b6) != 0 {
        let v = c.code_b(0x7_f04c + n);
        return c.wb(f + 0x195, v);
    }
    for (i, a) in [0x195, 0x2b0].into_iter().enumerate() {
        let v = c.code_b(0x7_f04c + 2 * n + i as u32);
        c.wb(f + a, v);
    }
}

/// Where a move's lead (`stay_on_screen`) becomes the fighter's own place.
fn lead_settle(c: &mut Ctx, f: u32) {
    if c.rb(f + 0x2a7) == 0 { return }
    let mut v = c.rw(f + 0x2aa);
    if c.rb(f + FLIP) == 0 { v = v.wrapping_neg() }
    let x = c.rw(f + X).wrapping_add(v);
    c.ww(f + X, x);
    c.wb(f + 0x2a7, 0);
}

/// Has the fighter been hit in this frame? Health is below what it was, or 49 is set.
pub fn hurt_check(c: &mut Ctx, f: u32) {
    if c.rb(f + STATE) != 2 { return }
    let mut health = c.rw(f + HEALTH) as i16;
    c.set_dw(3, health as u16);
    if c.rb(f + 0x49) == 0 && health >= 0 {
        if health as u16 == c.rw(f + HEALTH_LAST) { return }
        lead_settle(c, f);
        let it = other(c, f);
        let first = c.rb(G + 0xdee) == 0;
        c.wb(G + 0xdee, 1);
        if first {
            c.wb(it + 0x291, 2);
            c.wb(it + 0x292, 0);
        }
        let n = c.rb(f + 0x257).wrapping_add(1);
        c.wb(f + 0x257, n);
        let v = c.rb(f + 0x12c) ^ 1;
        c.wb(f + 0x12c, v);
        let more = c.rw(f + 0x78);
        if more != 0 {
            quiet_message(c, it, it);
            c.ww(f + 0x78, 0);
            health = health.wrapping_sub(more as i16);
            c.set_dw(3, health as u16);
            if health < 0 {
                health = -1;
                c.set_dw(3, 0xffff);
                c.ww(f + HEALTH, 0xffff);
            }
        }
    }
    if health < 0 {
        // `THROWN` sees to it when the fall is over.
        if c.rb(f + DOING) == THROWN { return }
        let over = c.rb(OVER);
        let me = c.rb(f + PLAYER2);
        if over & 0x80 != 0 || over >> (me & 7) & 1 == 0 { return lose(c, f) }
        // The round is over already.
        let more = c.rw(f + 0x78);
        c.ww(f + 0x78, 0);
        if more != 0 {
            let it = other(c, f);
            quiet_message(c, f, it);
        }
        health = 0;
        c.set_dw(3, 0);
    }
    hit(c, f, health as u16);
}
/// The message kept in 7A of fighter `from`, with the number of player `to`.
fn quiet_message(c: &mut Ctx, from: u32, to: u32) {
    if c.rb(G + 0xd63) != 0 { return }
    let (a, b) = (c.rw(from + 0x7a), c.rb(to + PLAYER2));
    message_put(c, a, b as u16);
}

fn hit(c: &mut Ctx, f: u32, health: u16) {
    c.wb(f + 0x1ac, 0);
    c.wb(f + 0x190, 0);
    c.ww(f + HEALTH_LAST, health);
    c.ww(f + HEALTH, health);
    flags_clear(c, f);
    // What kind of hit it was, from where the attack left it.
    for (from, to) in [(0x4b, 0x55), (0x4c, 0x1fd), (0x19e, 0x2a0), (0x2a1, 0x2a2), (0x2a3, 0x2a4), (0x71, 0x19f), (0x19c, 0x1fc)] {
        let v = c.rb(f + from);
        c.wb(f + to, v);
    }
    let shock = c.rb(f + 0x124) | c.rb(f + 0x1f0);
    c.wb(f + 0x124, 0);
    c.wb(f + 0x1f0, 0);
    if shock != 0 {
        let r = random(c) as u32 & 0x1e;
        let v = c.rw(0x7_adc4 + r);
        c.ww(f + 0x1f2, v);
    } else {
        dizzy(c, f);
    }
    begin(c, f, HURT, 0);
    let low = c.rb(f + 0x123) == 0 && matches!(c.rb(f + 0x55), 0x16 | 0x20);
    c.wb(f + 0x1bf, low as u8);
    c.wb(f + 0x49, 0);
    mask_off(c, f);
    hurt(c, f);
}

/// How to fall is in a table, by the kind of the last hit.
fn lose(c: &mut Ctx, f: u32) {
    next(c, f + STATE);
    flags_clear(c, f);
    for a in [0x190, 0x124, 0x1f0] { c.wb(f + a, 0) }
    let kind = c.rb(f + 0x4b) as u32;
    let v = c.code_b(0x7_ae66 + kind / 2);
    begin(c, f, v, 0);
    knocked_out(c, f);
}

/// A hit makes dizzy (123) when the sum of their weights (5E) gets over a limit, which changes each time.
fn dizzy(c: &mut Ctx, f: u32) {
    const WEIGHT: u32 = G - 0x5714;
    if c.rw(f + 0x1f2) != 0 { return }
    let before = c.rw(f + 0x5e);
    c.ww(G - 0x5716, before);
    c.ww(WEIGHT, 0);
    if c.rb(f + 0x49) != 0 { return }
    if c.rb(f + 0x123) != 0 { return get_dizzy(c, f) }
    let special = c.rb(f + 0x1fc) as u32;
    let kind = c.rb(f + 0x55);
    let (weight, time) = if special != 0 {
        let n = if special == 0xb && c.rw(G + 0x2ce) != 0 { 0x17 } else { special };
        (c.rw(0x7_ee68 + 4 * n), c.rw(0x7_ee6a + 4 * n))
    } else if c.rb(f + 0x2a0) != 0 {
        (if matches!(kind, 0x16 | 0x2c) { 8 } else { 0xc }, 0x64)
    } else {
        let table = match kind {
            6 | 8 => return,
            0xc => 0x7_f13c,
            0xe => {
                return dizzy_add(c, f, 8, 0x82);
            }
            _ => 0x7_f114,
        };
        let strength = 4 * c.rb(f + 0x1fd) as u32;
        (c.code_w(table + strength), c.code_w(table + 2 + strength))
    };
    dizzy_add(c, f, weight, time);
}
fn dizzy_add(c: &mut Ctx, f: u32, weight: u16, time: u16) {
    let t = c.rw(f + 0x5c).wrapping_add(time);
    c.ww(f + 0x5c, t);
    let mut sum = weight;
    let more = |c: &mut Ctx, table: u32| { let r = random(c) as u32 & 0x1f; sx(c.rb(table + r)) };
    sum = sum.wrapping_add(more(c, 0x7_f39a));
    if c.rb(f + 0x166) == 0 {
        // By who hits, then by who is hit; never below 1.
        let it = other(c, f);
        for (who, table) in [(it, 0x7_f3ba), (f, 0x7_f5ba)] {
            let n = c.rb(who + CHARACTER) as u32;
            sum = sum.wrapping_add(more(c, table + 0x20 * n));
            if sum & 0x8000 != 0 { sum = 1 }
        }
    }
    c.ww(G - 0x5714, sum);
    let total = c.rw(f + 0x5e).wrapping_add(sum);
    c.ww(f + 0x5e, total);
    let at = c.rb(f + 0x2b1);
    let limit = c.rw(0x7_f1c6 + at as u32);
    if total < limit { return }
    c.wb(f + 0x2b1, at.wrapping_add(2) & 0x1e);
    get_dizzy(c, f);
}
fn get_dizzy(c: &mut Ctx, f: u32) {
    let n = c.rb(f + 0x256).wrapping_add(1);
    c.wb(f + 0x256, n);
    c.wb(f + 0x123, 1);
    c.ww(f + 0x5e, 0);
    c.ww(f + 0x5c, 0);
    // The fall that goes before.
    let kind = match c.rb(f + 0x55) {
        0x2a | 0x30 | 0x32 | 0x36 | 0x46 => 0x18,
        0x3e | 0x44 => 0x1c,
        0xe | 0x18 | 0x1a | 0x1c | 0x1e | 0x22 | 0x3a => return,
        _ => 0x12,
    };
    c.wb(f + 0x55, kind);
}

/// Vega may lose his mask after the eighth hit.
fn mask_off(c: &mut Ctx, f: u32) {
    if c.rb(f + 0x14c) == 0 { return }
    let n = c.rb(f + 0x162);
    if n < 8 { return c.wb(f + 0x162, n + 1) }
    if 0xdfdfu16 >> (random(c) & 0xf) & 1 != 0 { return }
    c.wb(f + 0x14c, 0);
    let third = human(c, f) && c.rb(f + 0x3b6) != 0;
    if let Some(o) = object_new(c) {
        c.wb(o, 1);
        c.wb(o + TYPE, 0x28);
        c.ww(o + 0x26, f as u16);
        let x = c.rw(f + X);
        c.ww(o + X, x);
        let y = c.rw(f + Y).wrapping_add(0x50);
        c.ww(o + Y, y);
        let v = c.rb(f + FLIP);
        c.wb(o + FLIP, v);
        c.wb(o + 0x82, third as u8);
        if c.rb(G + 0xd63) == 0 {
            let it = c.rb(f + PLAYER2) ^ 1;
            message_put(c, 0x2012, it as u16);
        }
    }
    let boxes = c.rl(0x10_026c + if third { 0x88 } else { 0x84 });
    c.wl(f + BOXES, boxes);
}

pub fn voice_hurt(c: &mut Ctx, f: u32) {
    let n = if c.rb(f + OLD) != 0 { 0x10 } else { c.rb(f + CHARACTER) } as u32;
    let v = c.code_l(0x7_944a + 4 * n);
    sound_at(c, v);
}
/// `back`: thrown over the shoulder, so it goes the other way.
pub fn voice_out(c: &mut Ctx, f: u32, back: bool) {
    let n = c.rb(f + CHARACTER) as u32;
    let mut v = c.rl(0x7_9c98 + 4 * n);
    if c.rb(f + PLAYER2) != 0 { v = v.rotate_left(16) }
    let side = if (c.rb(f + 0x54) != 0) != back { 0x3_0020 } else { 0x4_2020 };
    let d3 = c.d(3) & 0xffff_0000 | 0x120;
    sound_queue(c, [v, side, d3]);
}

/// How to fly: speeds (as `launch`) up to the first touch of the floor, the second and to rest, and the animation.
pub type Flight = ([[u16; 4]; 3], u16);
const FLY_NORMAL: Flight = ([[0x300, 0, 0x700, 0x48], [0x280, 0, 0x300, 0x48], [0x100, 0x14, 0, 0]], 0x26);
const FLY_FRONT: Flight = (FLY_NORMAL.0, 0x32);
const FLY_BACK: Flight = ([[0xfd00, 0, 0x700, 0x48], [0xfd80, 0, 0x300, 0x48], [0xff00, 0xffec, 0, 0]], 0x34);
const FLY_HIGH: Flight = ([[0x200, 0, 0x600, 0x58], [0x280, 0, 0x280, 0x48], [0x100, 0x14, 0, 0]], 0x36);

pub fn fly_set(c: &mut Ctx, f: u32, (speeds, n): Flight) {
    for (i, v) in speeds.into_iter().enumerate() {
        for (a, v) in [(0, v[0]), (4, v[1]), (2, v[2]), (6, v[3])] { c.ww(f + 0x100 + 8 * i as u32 + a, v) }
    }
    c.ww(f + 0x128, n);
}
pub fn fly_launch(c: &mut Ctx, f: u32, touch: u32) {
    let at = f + 0x100 + 8 * touch;
    let v = [0, 4, 2, 6].map(|a| c.rw(at + a));
    for (a, v) in [SPEED_X, BRAKE_X, SPEED_Y, BRAKE_Y].into_iter().zip(v) { c.ww(f + a, v) }
    if c.rb(f + 0x54) == 0 {
        c.ww(f + SPEED_X, v[0].wrapping_neg());
        // The brake is only turned for the slide at the end; before it is always 0.
        if touch == 2 { c.ww(f + BRAKE_X, v[1].wrapping_neg()) }
    }
}
fn fly_anim(c: &mut Ctx, f: u32, part: u8) {
    let (n, i) = (c.rw(f + 0x128), c.rb(f + 0x1fe));
    anim(c, f, n, i.wrapping_add(part));
}

/// Flies through the air, falls, bounces and slides to a rest: then 119 is 0 again.
pub fn fly(c: &mut Ctx, f: u32) {
    match c.rb(f + STEP2) {
        0 => {
            next(c, f + STEP2);
            c.wb(f + 0x119, 1);
            c.wb(f + 0x118, 0);
            c.wb(f + 0x145, 0);
            let y = c.rw(f + Y).wrapping_add(0x10);
            c.ww(f + Y, y);
            c.wb(f + AIR, 0xff);
            // Burning and the like.
            match c.rb(f + 0x190) {
                0 => fly_anim(c, f, 0),
                1 => anim(c, f, 0x2c, 3),
                3 => anim(c, f, 0x2c, 6),
                _ => anim(c, f, 0x2c, 4),
            }
        }
        2 => {
            if !hit_stop(c, f) || c.rb(f + 0x47) == 0 {
                next(c, f + STEP2);
                c.wb(f + 0x1e, 0);
                fly_launch(c, f, 0);
            }
            let v = c.rw(f + SPEED_X);
            c.ww(f + 0x12a, v);
        }
        4 => {
            let t = c.rb(f + 0x145);
            if t != 0 {
                c.wb(f + 0x118, 1);
                c.wb(f + 0x145, t - 1);
                if t != 1 { anim_step(c, f); return }
            }
            move_faster(c, f);
            if at_wall(c, f) && c.rb(f + 0x118) == 0 {
                voice_hurt(c, f);
                at_the_wall(c, f);
            }
            if c.rw(f + SPEED_Y) & 0x8000 != 0 && land(c, f) {
                next(c, f + STEP2);
                dust(c, f);
                voice_hurt(c, f);
                c.wb(f + 0x1e, 4);
                c.wb(f + AIR, 0);
                return fly_anim(c, f, 1);
            }
            anim_step(c, f);
        }
        step => {
            let i = c.rb(f + 0x1fe);
            fly_bounce(c, f, step, i);
        }
    }
}
/// Stops at the wall for a moment.
pub fn at_the_wall(c: &mut Ctx, f: u32) {
    c.wb(f + 0x145, 0xc);
    c.ww(f + SPEED_X, 0);
    if c.rw(f + SPEED_Y) & 0x8000 == 0 { c.ww(f + SPEED_Y, 0) }
}
/// The rest of it, from the first touch of the floor on. `i`: the first of its pictures.
pub fn fly_bounce(c: &mut Ctx, f: u32, step: u8, i: u8) {
    let n = c.rw(f + 0x128);
    match step {
        6 => {
            let t = c.rb(f + 0x1e).wrapping_sub(1);
            c.wb(f + 0x1e, t);
            if t != 0 { anim_step(c, f); return }
            next(c, f + STEP2);
            fly_launch(c, f, 1);
            c.wb(f + AIR, 1);
            anim(c, f, n, i.wrapping_add(2));
        }
        8 => {
            move_faster(c, f);
            if at_wall(c, f) { c.ww(f + SPEED_X, 0) }
            if !land(c, f) { anim_step(c, f); return }
            next(c, f + STEP2);
            fly_launch(c, f, 2);
            c.wb(f + AIR, 0);
            anim(c, f, n, i.wrapping_add(3));
        }
        _ => {
            if !slide(c, f) || at_wall(c, f) {
                c.wb(f + STEP2, 0);
                c.wb(f + 0x119, 0);
            }
            anim_step(c, f);
        }
    }
}

/// Lost the round: falls, by the kind of the last hit, and lies there.
pub fn knocked_out(c: &mut Ctx, f: u32) {
    let kind = c.rb(f + DOING);
    let step = c.rb(f + STEP);
    let flight = match kind {
        2 => {
            if step == 0 {
                next(c, f + STEP);
                announce(c, f);
                c.wb(f + 0x1a0, 1);
            }
            anim_step(c, f);
            return;
        }
        6 => match step {
            // Stands for a second, then falls.
            0 => {
                next(c, f + STEP);
                announce(c, f);
                c.wb(f + 0x1e, 0x3c);
                c.wb(f + 0x1fe, 0);
                anim_first(c, f, 0x2e);
                return voice_out(c, f, false);
            }
            2 => {
                let t = c.rb(f + 0x1e).wrapping_sub(1);
                c.wb(f + 0x1e, t);
                if t != 0 { anim_step(c, f); return }
                c.wb(f + STEP2, 0);
                fly_set(c, f, FLY_NORMAL);
                c.ww(f + SPEED_Y, 0);
                c.wb(f + 0x47, 0);
                fly(c, f);
                // Original: the second step is never used, as both the start and the end of this one go on by one.
                c.wb(f + STEP, 6);
                return anim_first(c, f, 0x2e);
            }
            4 => {
                fly(c, f);
                if c.rw(f + SPEED_Y) & 0x8000 != 0 {
                    next(c, f + STEP);
                    anim(c, f, 0x26, 0);
                }
                return;
            }
            6 => return fly_on(c, f),
            _ => { anim_step(c, f); return }
        },
        8 => FLY_FRONT,
        0xa => FLY_BACK,
        0xe => FLY_HIGH,
        _ => FLY_NORMAL,
    };
    if step == 0 {
        next(c, f + STEP);
        if kind != 0xe { announce(c, f) }
        c.wb(f + STEP2, 0);
        voice_out(c, f, false);
        fly_set(c, f, flight);
        c.wb(f + 0x1fe, 0);
        if kind == 0xe { c.wb(f + 0x12e, 0) }
        if matches!(kind, 4 | 0xc) { c.wb(f + 0x190, if kind == 0xc { 2 } else { 1 }) }
    }
    if step <= 2 { fly_on(c, f) } else { anim_step(c, f); }
}
fn fly_on(c: &mut Ctx, f: u32) {
    fly(c, f);
    if c.rb(f + 0x119) != 0 { return }
    next(c, f + STEP);
    c.wb(f + 0x1a0, 1);
}
