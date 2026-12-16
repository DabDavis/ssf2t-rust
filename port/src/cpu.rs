//! The computer's fighter. It follows scripts made of commands (wait, walk, jump, attack, block...), which set wishes
//! that the states below (the counterparts of those in moves.rs) carry out. 200 is the kind of script: 0 far away, 2 near,
//! 4 an answer to an attack, 6 a reaction to what the opponent does; the last two come in between and go back to 218.
use super::{fighter::*, hurt::*, input::random, moves::*, object::*, sound::sound_at, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

macro_rules! f {
    ($f:ident) => { |c| { let f = c.a(6); $f(c, f) } };
}
/// Functions with an answer in Z (clear: yes) and d0.
macro_rules! q {
    ($f:ident) => { |c| { let f = c.a(6); let v = $f(c, f); c.set_d(0, v as u32); c.set_z(!v) } };
}

entries! {
    0x07bb22 => fighter_cpu(JUNK) f!(fighter_cpu);
    0x07bc56 => act(JUNK) f!(act);
    0x07bc7a => cpu_stand(JUNK) f!(cpu_stand);
    0x07bd36 => script_after_move(JUNK) f!(script_after_move);
    0x07be9c => cpu_to_stand(JUNK) f!(cpu_to_stand);
    0x07bede => cpu_stand_again(JUNK) f!(cpu_stand_again);
    0x07bf0a => cpu_to_crouch(JUNK) f!(cpu_to_crouch);
    0x07bf4e => cpu_crouch_again(JUNK) f!(cpu_crouch_again);
    0x07c15c => cpu_crouch(JUNK) f!(cpu_crouch);
    0x07c282 => cpu_jump(JUNK) f!(cpu_jump);
    0x07c582 => cpu_turn(JUNK) f!(cpu_turn);
    0x07c6a8 => cpu_block(JUNK) f!(cpu_block);
    0x07c8d0 => cpu_round_over(JUNK) f!(cpu_round_over);
    0x07c91c => cpu_to_block(JUNK) f!(cpu_to_block);
    0x07c9b6 => cpu_to_turn(JUNK) f!(cpu_to_turn);
    0x07ca46 => cpu_crouch_down(JUNK) f!(cpu_crouch_down);
    0x07ca7e => cpu_to_jump(JUNK) f!(cpu_to_jump);
    0x07cb24 => script_far(JUNK) f!(script_step);
    0x07cb72 => script_near(JUNK) f!(script_step);
    0x07cbbe => script_answer(JUNK) f!(script_step);
    0x07cc4a => script_reaction(JUNK) f!(script_step);
    0x07d5a0 => script_next(JUNK) f!(script_next);
    0x07d5d0 => cpu_timers_save(0) f!(cpu_timers_save);
    0x07d082 => goal_by_opponent(D1 | D2 | A0) |c| { let f = c.a(6); let v = goal_by_opponent(c, f); c.set_d(0, v as u32) };
    0x07d6f4 => cpu_sense_box(D0 | A0) f!(cpu_sense_box);
    0x07d840 => cpu_senses(JUNK) f!(cpu_senses);
    0x07d9ae => cpu_reacts_after(JUNK | ZF) q!(cpu_reacts_after);
    0x07db02 => attack_watch(JUNK) f!(attack_watch);
    0x07ddce => free_time(D0 | D1 | D2 | A0) f!(free_time);
    0x07e36e => scripts_begin(D0 | D1 | A0 | A1 | A2) f!(scripts_begin);
    0x07e378 => scripts_pick(D0 | D1 | A1 | A2) f!(scripts_pick);
    0x07e42a => script_react(D0 | D1 | A0) f!(script_react);
    0x07e4a2 => script_attack(D0 | D1 | D2 | A0 | A3) f!(script_attack);
    0x07e5a0 => script_read(JUNK) f!(script_read);
}

/// The kind of script followed.
const SCRIPT: u32 = 0x200;
/// How far the script and its command are.
const SCRIPT_STEP: u32 = 0x201;
const COMMAND_STEP: u32 = 0x202;
/// The command and what comes with it, four bytes.
const COMMAND: u32 = 0x204;
const ARG: u32 = 0x205;
/// Wishes: to walk right (1) or left (0), to crouch, to jump, to attack, to block.
const GO: u32 = 0x211;
const LOW: u32 = 0x212;
const JUMP: u32 = 0x213;
const ATTACK: u32 = 0x147;
const BLOCK: u32 = 0x215;
/// Where to walk.
const GOAL: u32 = 0x222;
/// Set when a state has given way to another that is to run in the same frame.
const AGAIN: u32 = 0x258;

fn zero<const N: usize>(c: &mut Ctx, f: u32, fields: [u32; N]) {
    for a in fields { c.wb(f + a, 0) }
}
fn set_low(c: &mut Ctx, a: u32, v: u8) {
    c.ww(a, v as u16);
}
/// The character's number; 10 for an old one.
fn who(c: &mut Ctx, f: u32) -> u32 {
    if c.rb(f + OLD) != 0 { 0x10 } else { c.rb(f + CHARACTER) as u32 }
}
fn idle(c: &mut Ctx, f: u32) {
    let v = c.rb(f + GO) | 2;
    c.wb(f + GO, v);
}
fn rnd32(c: &mut Ctx) -> u32 {
    random(c) as u32 & 0x1f
}

fn fighter_cpu(c: &mut Ctx, f: u32) {
    match c.rb(f + STATE) {
        0 => {
            next(c, f + STATE);
            fighter_new(c, f);
            fighter_extra(c, f);
            cpu_sense_box(c, f);
            c.wb(f + 0x273, 2);
            scripts_begin(c, f);
            c.wb(f + WALK, 2);
            c.wb(f + WALK_SHOWN, 2);
            // The bonus stages: 1 for whoever is not at home in them.
            let stage = c.rw(G + 0xd50);
            let v = stage != 0 && (stage != 1 || c.rb(f + WINS) == 0);
            c.wb(f + 0x1ee, v as u8);
            let me = c.rb(f + CHARACTER) as u32;
            for i in [0, 2] {
                let v = c.rw(0x24_eae8 + 4 * me + i);
                c.ww(f + 0x23a + i, v);
            }
            anim_first(c, f, 2);
        }
        2 => cpu_alive(c, f),
        _ => knocked_out(c, f),
    }
}

fn cpu_alive(c: &mut Ctx, f: u32) {
    // Gouki's entrance, and Bison's end by his hand.
    let scene = if c.rb(f + OLD) != 0 { 0xb_799a } else if c.rw(G + 0xd50) == 0 && c.rb(f + CHARACTER) == 8 { 0xb_05fa } else { 0 };
    if scene != 0 && c.rb(G + 0x312) != 0 {
        c.set_a(6, wide(f));
        return c.call(scene);
    }
    if c.rb(G + 0x2f3) != 0 { anim_step(c, f); return }
    let it = other(c, f);
    if c.rb(it + 0x1fa) != 0 { return }
    zero(c, f, [0x194, 0x16f, 0x19b]);
    fighter_timers(c, f);
    if c.rb(f + THROWING) & 0x80 != 0 {
        throw_escape(c, f);
        return held(c, f);
    }
    free_time(c, f);
    cpu_senses(c, f);
    attack_watch(c, f);
    // Not while hurt or thrown.
    let mut thinks = !matches!(c.rb(f + DOING), 0xe | 0x14);
    loop {
        if thinks { script_step(c, f) }
        c.wb(f + AGAIN, 0);
        act(c, f);
        if c.rb(f + AGAIN) == 0 { break }
        thinks = true;
    }
    hurt_check(c, f);
}

fn act(c: &mut Ctx, f: u32) {
    let function = match c.rb(f + DOING) {
        0 => return cpu_stand(c, f),
        2 => return cpu_crouch(c, f),
        4 => return cpu_jump(c, f),
        6 => return cpu_turn(c, f),
        8 => return cpu_block(c, f),
        0xa => {
            let n = who(c, f);
            c.code_l(0x7_c848 + 4 * n)
        }
        0xc => return,
        0xe => return hurt(c, f),
        0x10 | 0x12 => return over(c, f),
        _ => return thrown(c, f),
    };
    c.set_a(6, wide(f));
    c.set_d(0, 0);
    c.call(function);
}

/// What the script wishes, if anything: that is begun, and the state asking is over.
fn choose(c: &mut Ctx, f: u32, low: bool) -> bool {
    let v = cpu_reacts(c, f);
    if v != 0 {
        let what = c.rb(f + 0x19a);
        react(c, f, v, what);
        return true;
    }
    let v = cpu_attacks(c, f);
    if v != 0 { answer(c, f, v); return true }
    choose_move(c, f, low) || block_wish(c, f)
}
fn choose_move(c: &mut Ctx, f: u32, low: bool) -> bool {
    if c.rb(f + ATTACK) != 0 {
        begin(c, f, 0xa, 0);
        c.wb(f + 0x18b, 1);
        c.wb(f + 0x188, if low { 2 } else { 0 });
        c.wb(f + 0x161, 1);
        c.wb(f + AGAIN, 1);
        return true;
    }
    if !low && c.rb(f + JUMP) != 0 { cpu_to_jump(c, f); return true }
    false
}
fn block_wish(c: &mut Ctx, f: u32) -> bool {
    let v = c.rb(f + BLOCK) != 0;
    if v { cpu_to_block(c, f) }
    v
}
fn wants_low(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + LOW) != 0
}

fn cpu_stand(c: &mut Ctx, f: u32) {
    if c.rb(f + STEP) == 0 {
        next(c, f + STEP);
        c.wb(f + AIR, 0);
        c.wb(f + 0x255, 0);
        flags_clear(c, f);
        let mut n = who(c, f);
        // Original: one character further, not 11 hex.
        if n != 0x10 && c.rb(f + 0x3b6) != 0 { n += 1 }
        c.wl(f + 0x30, 0x7_b912 + 0x10 * n);
        walk_anim(c, f, 0);
    }
    let go = c.rb(f + GO);
    c.wb(f + WALK, go);
    if stopped(c) { return cpu_round_over(c, f) }
    if !faces_right(c, f) { return cpu_to_turn(c, f) }
    if wants_low(c, f) { return cpu_crouch_down(c, f) }
    if choose(c, f, false) { return }
    if go != c.rb(f + WALK_SHOWN) {
        c.wb(f + WALK_SHOWN, go);
        walk_anim(c, f, 0);
    }
    anim_step(c, f);
    walk(c, f);
}
fn cpu_stand_again(c: &mut Ctx, f: u32) {
    stand_up(c, f);
    push_apart(c);
    cpu_stand(c, f);
}
fn stand_up(c: &mut Ctx, f: u32) {
    face_each_other(c);
    let v = c.rb(f + WALK) | 2;
    c.wb(f + WALK, v);
    c.wb(f + WALK_SHOWN, v);
    flags_clear(c, f);
    begin(c, f, 0, 0);
}
/// After a move. The opponent may have given cause for a reaction meanwhile.
fn cpu_to_stand(c: &mut Ctx, f: u32) {
    c.wb(f + AGAIN, 1);
    stand_up(c, f);
    zero(c, f, [0x287, 0x288]);
    push_apart(c);
    if !cpu_reacts_after(c, f) { cpu_stand(c, f) }
}

fn cpu_crouch(c: &mut Ctx, f: u32) {
    let first = c.rb(f + STEP) == 0;
    anim_step(c, f);
    if stopped(c) { return cpu_round_over(c, f) }
    if !faces_right(c, f) { return cpu_to_turn(c, f) }
    let low = wants_low(c, f);
    if choose(c, f, low) { return }
    if low {
        if !first && c.rb(f + FLIP) != 2 {
            c.wb(f + STEP, 0);
            anim_same(c, f, 4);
        }
    } else if !first {
        if anim_over(c, f) { cpu_stand_again(c, f) }
    } else if c.rb(f + FRAME_FLAGS + 1) != 2 {
        next(c, f + STEP);
        anim_same(c, f, 6);
    }
}
fn crouch_set(c: &mut Ctx, f: u32) {
    face_each_other(c);
    begin(c, f, 2, 0);
    flags_clear(c, f);
    anim(c, f, 4, 2);
}
fn cpu_crouch_again(c: &mut Ctx, f: u32) {
    crouch_set(c, f);
    push_apart(c);
    cpu_crouch(c, f);
}
fn cpu_to_crouch(c: &mut Ctx, f: u32) {
    c.wb(f + AGAIN, 1);
    crouch_set(c, f);
    zero(c, f, [0x287, 0x288]);
    push_apart(c);
    if !cpu_reacts_after(c, f) { cpu_crouch(c, f) }
}
fn cpu_crouch_down(c: &mut Ctx, f: u32) {
    if choose(c, f, true) { return }
    begin(c, f, 2, 0);
    anim_first(c, f, 4);
}

pub fn cpu_jump(c: &mut Ctx, f: u32) {
    match c.rb(f + STEP) {
        0 => {
            anim_step(c, f);
            if c.rb(f + FRAME_FLAGS + 1) != 0 { return }
            next(c, f + STEP);
            c.wb(f + AIR, 1);
            c.wb(f + 0x255, 0);
        }
        2 => {
            match air_attack(c, f) {
                Air::Nothing => {}
                Air::Attack => {
                    c.wb(f + 0x18b, 1);
                    c.wb(f + 0x1b2, 1);
                    c.wb(f + STEP, 8);
                }
                Air::Special => {
                    c.wb(f + 0x18b, 1);
                    c.wb(f + 0x1b2, 1);
                    c.wb(f + STEP, 0);
                    c.wb(f + STEP2, 0);
                    if c.rb(f + 0x47) != 0 { return }
                    move_faster(c, f);
                    anim_step(c, f);
                    return;
                }
            }
            cpu_fly(c, f);
        }
        4 => {
            if stopped(c) { return cpu_round_over(c, f) }
            if !faces_right(c, f) { return cpu_to_turn(c, f) }
            if wants_low(c, f) {
                c.wb(f + 0x1e, 0);
                return cpu_crouch_down(c, f);
            }
            if choose(c, f, false) { return }
            let t = c.rb(f + 0x1e);
            let t = if t >= 8 { 7 } else { t }.wrapping_sub(1);
            c.wb(f + 0x1e, t);
            if t == 0 { cpu_stand_again(c, f) }
        }
        6 => push_off(c, f),
        _ => if !hit_stop(c, f) { cpu_fly(c, f) },
    }
}

enum Air { Nothing, Attack, Special }

/// Is it time for the attack this jump was for? By how near the opponent is, and for one on the
/// ground by height, too.
fn air_attack(c: &mut Ctx, f: u32) -> Air {
    if c.rb(f + 0x22b) == 0 { return Air::Nothing }
    let me = c.rb(f + CHARACTER);
    let own = |c: &mut Ctx, at: u32| {
        c.set_a(6, wide(f));
        c.set_d(0, 0);
        c.call(at);
        c.c.sr
    };
    if c.rb(f + 0x14d) != 0 {
        if c.rb(f + OLD) != 0 && c.rb(f + 0x186) == 0 && own(c, 0xb_78fa) & m68k::Z == 0 { return Air::Special }
        if me == 0xd { return if own(c, 0xb_5150) & m68k::Z == 0 { Air::Special } else { Air::Nothing } }
    }
    let it = other(c, f);
    let near = if c.rw(it + Y) < 0x38 {
        (c.rw(f + SPEED_Y) & 0x8000 != 0 || c.rw(f + 0x23c) <= c.rw(f + Y)) && c.rw(f + 0x238) >= c.rw(f + GAP) && c.rw(f + 0x23a) >= c.rw(f + GAP + 2)
    } else {
        c.rw(f + 0x228) >= c.rw(f + GAP)
    };
    let special = if near {
        let n = who(c, f);
        let at = c.code_l(0x7_c53c + 4 * n);
        own(c, at) & m68k::N != 0
    } else {
        if me != 7 || c.rb(f + 0x146) == 0 || own(c, 0xa_ffea) & m68k::N == 0 { return Air::Nothing }
        true
    };
    if special { Air::Special } else { Air::Attack }
}

fn cpu_fly(c: &mut Ctx, f: u32) {
    let t = c.rb(f + 0x14e);
    if t != 0 {
        c.wb(f + 0x14e, t - 1);
        if t == 1 { c.wb(f + 0x22b, 1) }
    }
    move_faster(c, f);
    if c.rw(f + SPEED_Y) & 0x8000 != 0 {
        if land(c, f) {
            flags_clear(c, f);
            c.wb(f + STEP, 4);
            c.wb(f + 0x1e, 7);
            c.wb(f + AIR, 0);
            c.wb(f + JUMP, 0);
            sound_at(c, 0x119_0051);
            return anim_first(c, f, 0xa);
        }
        if c.rb(f + 0x217) != 0 {
            if let Some(wall) = wall_near(c, f) { return wall_touch(c, f, wall, 6) }
        }
    }
    anim_step(c, f);
}

fn cpu_turn(c: &mut Ctx, f: u32) {
    let first = c.rb(f + STEP) == 0;
    anim_step(c, f);
    if stopped(c) { return cpu_round_over(c, f) }
    if wants_low(c, f) {
        if first { next(c, f + STEP) }
        if choose(c, f, true) { return }
        if anim_over(c, f) { return cpu_crouch_again(c, f) }
        if first { anim_turn(c, f, 0xe) }
        return;
    }
    if first && c.rb(f + GO) & 2 == 0 { return cpu_stand_again(c, f) }
    if choose(c, f, false) { return }
    if anim_over(c, f) { return cpu_stand_again(c, f) }
    if !first {
        c.wb(f + STEP, 0);
        anim_turn(c, f, 0xc);
    }
}

/// Steps as for `block` in moves.rs.
fn cpu_block(c: &mut Ctx, f: u32) {
    let step = c.rb(f + STEP);
    if step & 2 == 0 {
        if stopped(c) { return cpu_round_over(c, f) }
        if !faces_right(c, f) { return cpu_to_turn(c, f) }
    }
    anim_step(c, f);
    if step & 2 != 0 && anim_over(c, f) { return if step == 2 { cpu_stand_again(c, f) } else { cpu_crouch_again(c, f) } }
    let v = cpu_reacts(c, f);
    if v != 0 {
        let what = c.rb(f + 0x19a);
        return react(c, f, v, what);
    }
    let v = cpu_attacks(c, f);
    if v != 0 { return answer(c, f, v) }
    let to = if c.rb(f + BLOCK) != 0 { 0 } else { 2 } | if c.rb(f + 0x27b) != 1 { 4 } else { 0 };
    if to != step {
        c.wb(f + STEP, to);
        anim_same(c, f, [0x12, 0x14, 0x16, 0x18][to as usize / 2]);
    }
    if c.rb(f + ATTACK) != 0 {
        let low = wants_low(c, f);
        choose_move(c, f, low);
    } else if c.rb(f + JUMP) != 0 {
        cpu_to_jump(c, f);
    }
}

fn cpu_round_over(c: &mut Ctx, f: u32) {
    c.wb(f + 0x124, 0);
    c.wb(f + 0x1f0, 0);
    let (won, me) = (c.rb(OVER), c.rb(f + PLAYER2));
    let (what, how) = if won & 0x80 != 0 { (0x12, 4) } else if won >> (me & 7) & 1 != 0 { (0x10, 0) } else { (0x12, 2) };
    begin(c, f, what, 0);
    c.wb(f + 0x1a3, how);
    anim_first(c, f, 2);
}
fn cpu_to_block(c: &mut Ctx, f: u32) {
    let low = c.rb(f + 0x27b) == 2;
    // Original: step 2, not 4 as for a human player.
    begin(c, f, 8, if low { 2 } else { 0 });
    anim_first(c, f, if low { 0x16 } else { 0x12 });
}
pub fn cpu_to_block_again(c: &mut Ctx, f: u32, low: bool) {
    c.wb(f + AGAIN, 1);
    face_each_other(c);
    c.wb(f + DOING, 8);
    c.wb(f + STEP, if low { 4 } else { 0 });
    zero(c, f, [0x287, 0x288]);
    cpu_reacts_after(c, f);
}
fn cpu_to_turn(c: &mut Ctx, f: u32) {
    let v = c.rb(f + FACE_RIGHT);
    c.wb(f + FLIP, v);
    let low = wants_low(c, f);
    if choose(c, f, low) { return }
    if !low && c.rb(f + GO) & 2 == 0 { return cpu_stand_again(c, f) }
    begin(c, f, 6, if low { 2 } else { 0 });
    anim_first(c, f, if low { 0xe } else { 0xc });
}
fn cpu_to_jump(c: &mut Ctx, f: u32) {
    begin(c, f, 4, 0);
    let n = who(c, f);
    let flip = c.rb(f + FLIP);
    let to = c.rb(f + 0x227) ^ (flip != 0) as u8;
    c.wb(f + WALK, to);
    let at = off(0x7_b4f2 + 0x20 * n, sx(to ^ flip) << 3);
    let v = [0, 2, 4, 6].map(|i| c.rw(at + i));
    launch(c, f, v, flip != 0);
    walk_anim(c, f, 8);
}

/// Begins a reaction to `what` the opponent does. `how`: 1 now, 2 in place of another reaction, 3 the cause is gone.
fn react(c: &mut Ctx, f: u32, how: u8, what: u8) {
    c.wb(f + 0x27d, what);
    if how == 3 { return go_back(c, f) }
    interrupt(c, f, how, 6, 4);
    script_react(c, f);
    interrupted(c, f);
}
/// Begins the answer to an attack.
fn answer(c: &mut Ctx, f: u32, how: u8) {
    let v = c.rb(f + 0x275);
    c.wb(f + 0x27a, v);
    if how == 3 { return go_back(c, f) }
    interrupt(c, f, how, 4, 6);
    script_attack(c, f);
    interrupted(c, f);
}
fn interrupt(c: &mut Ctx, f: u32, how: u8, kind: u8, not_back_to: u8) {
    let now = c.rb(f + SCRIPT);
    if now == 0 && how != 2 { cpu_timers_save(c, f) } else { cpu_timers_set(c, f) }
    if how == 2 { return }
    if now != not_back_to { c.wb(f + 0x218, now) }
    c.wb(f + SCRIPT, kind);
}
fn interrupted(c: &mut Ctx, f: u32) {
    zero(c, f, [0x270, 0x271, 0x272, ATTACK, JUMP, 0x22b, LOW, SCRIPT_STEP, COMMAND_STEP, BLOCK]);
    idle(c, f);
    c.wb(f + AGAIN, 1);
}
fn go_back(c: &mut Ctx, f: u32) {
    script_back(c, f);
    c.wb(f + AGAIN, 1);
}
/// From an answer or reaction back to the script before, from its start.
fn script_back(c: &mut Ctx, f: u32) {
    let v = c.rb(f + 0x218);
    c.wb(f + SCRIPT, v);
    cpu_timers_set(c, f);
    zero(c, f, [SCRIPT_STEP, COMMAND_STEP, 0x210, 0x161, ATTACK, BLOCK, JUMP]);
    idle(c, f);
    scripts_begin(c, f);
}

fn cpu_timers_save(c: &mut Ctx, f: u32) {
    for i in 0..16 {
        let v = c.rb(f + 0x170 + i);
        c.wb(f + 0x260 + i, v);
    }
}

/// What the opponent does that calls for a reaction; number `i` of those, if it is to be seen and noticed.
pub fn cpu_reacts_after(c: &mut Ctx, f: u32) -> bool {
    let i = c.rb(f + 0x16e);
    if c.rb(f + 0x170 + i as u32) == 0 || c.rb(f + 0x241 + i as u32) != 0 { return false }
    if !notices(c, f, i) { return false }
    if c.rb(f + 0x19b) != 0 || c.rb(f + 0x16f) != 0 { return false }
    let how = if c.rb(f + SCRIPT) == 6 {
        if i == c.rb(f + 0x27d) { return false }
        2
    } else {
        1
    };
    c.wb(f + 0x16f, 1);
    react(c, f, how, i);
    true
}
/// Tosses a coin by character and level. If it says no, it is not asked again for some frames.
fn notices(c: &mut Ctx, f: u32, i: u8) -> bool {
    let n = who(c, f) as u16;
    let at = off(0x24_55f4, (n << 11).wrapping_add(sx(i) << 7));
    let level = c.rw(f + LEVEL);
    let bits = c.rl(off(at, level << 2));
    let yes = bits >> rnd32(c) & 1 != 0;
    if !yes {
        let r = rnd32(c);
        let v = c.code_b(0x7_d92a + r);
        c.wb(f + 0x241 + i as u32, v);
    }
    yes
}

/// The place where the character looks for the opponent: x, y, half width, half height.
fn cpu_sense_box(c: &mut Ctx, f: u32) {
    let n = who(c, f);
    for i in 0..4 {
        let v = c.rb(0x7_efb8 + 4 * n + i);
        c.wb(f + 0x251 + i, v);
    }
}
fn cpu_senses(c: &mut Ctx, f: u32) {
    move_timers(c, f);
    c.wb(f + 0x199, 0);
    // 4: the opponent is or will be dizzy.
    let it = other(c, f);
    let dizzy = c.rb(it + 0x124) != 0 || c.rb(it + 0x1f0) != 0 || c.rb(it + 0x123) != 0;
    if !(dizzy && sees(c, f, 4)) && opponent_in_box(c, f) { sees(c, f, 3); }
}
fn sees(c: &mut Ctx, f: u32, i: u8) -> bool {
    if c.rb(f + 0x170 + i as u32) == 0 || c.rb(f + 0x241 + i as u32) != 0 || !notices(c, f, i) { return false }
    let v = c.rb(f + 0x199) | 1;
    c.wb(f + 0x199, v);
    c.wb(f + 0x19a, i);
    true
}
fn opponent_in_box(c: &mut Ctx, f: u32) -> bool {
    let [x, y, w, h] = [0x251, 0x252, 0x253, 0x254].map(|a| sx(c.rb(f + a)));
    let it = other(c, f);
    let mut edge = c.rw(it + WIDTH);
    if c.rb(it + FLIP) == 0 { edge = edge.wrapping_neg() }
    let dx = x.wrapping_add(c.rw(f + X)).wrapping_sub(edge.wrapping_add(c.rw(it + X))).wrapping_add(w);
    let dy = y.wrapping_add(c.rw(f + Y)).wrapping_sub(c.rw(it + Y)).wrapping_add(h);
    dx <= w.wrapping_mul(2) && dy <= h.wrapping_mul(2)
}

/// 278: an attack (number in 274) is near, and the computer means to do something about it.
fn attack_watch(c: &mut Ctx, f: u32) {
    let seen = if c.rb(f + 0x273) != 0 { attack_near(c, f) } else { None };
    let Some(attack) = seen else {
        c.wb(f + 0x277, 0);
        return c.wb(f + 0x278, 0);
    };
    let t = c.rb(f + 0x277);
    if t != 0 {
        c.wb(f + 0x277, t - 1);
        return c.wb(f + 0x278, 0);
    }
    if c.rb(f + 0x278) == 0 && c.rb(f + 0x273) == 2 {
        let yes = if c.rb(G + 0x349) != 0 && c.rb(f + 0x293) != 0 { 0x2020_0040u32 >> rnd32(c) & 1 != 0 } else { cpu_chance(c, f, 0x24_4334) };
        if !yes {
            let r = rnd32(c);
            let v = c.code_b(0x7_db7c + r);
            return c.wb(f + 0x277, v);
        }
    }
    c.wb(f + 0x278, 1);
    c.wb(f + 0x274, attack);
}
fn attack_near(c: &mut Ctx, f: u32) -> Option<u8> {
    let it = other(c, f);
    let mut shot = c.rw(it + 0x1d4);
    if shot == 0 { shot = c.rw(it + 0x2ae) }
    if shot != 0 {
        let shot = near(shot);
        if c.rb(shot + STATE) == 2 && c.rw(shot + HEALTH) & 0x8000 == 0 {
            let frame = c.rl(shot + ANIM);
            let mut n = c.rb(frame + 0x17);
            if n == 0xfe { n = c.rb(shot + 0x23) }
            if in_reach(c, f, shot, n) {
                c.wb(f + 0x275, n);
                return Some(n);
            }
        }
    }
    if c.rb(it + 0x1b2) == 0 && c.rb(it + 0x18b) == 0 { return None }
    let frame = c.rl(it + ANIM);
    let n = c.rb(frame + 0x17);
    if n & 0x80 != 0 || !in_reach(c, f, it, n) { return None }
    c.set_a(6, wide(f));
    c.set_a(0, wide(it));
    c.set_d(6, n as u32);
    c.call(0x7_dc0a);
    if c.c.sr & m68k::Z != 0 { return None }
    let n = c.d(6) as u8;
    c.wb(f + 0x275, n);
    Some(n)
}

/// 270: with the opponent near and the script for far away, time to do something else. 271, 272: until it is asked again.
fn free_time(c: &mut Ctx, f: u32) {
    let it = other(c, f);
    let reach = c.rw(f + WIDTH).wrapping_add(0x40);
    let d = c.rw(f + X).wrapping_sub(c.rw(it + X)).wrapping_add(reach);
    if c.rb(f + SCRIPT) != 0 || d > reach.wrapping_mul(2) { return zero(c, f, [0x270, 0x271, 0x272]) }
    let t = c.rb(f + 0x272);
    if t != 0 { return c.wb(f + 0x272, t - 1) }
    if c.rb(f + 0x270) != 0 { return }
    let t = c.rb(f + 0x271);
    if t == 0 {
        let v = c.rb(f + 0x1d9);
        return c.wb(f + 0x271, v);
    }
    c.wb(f + 0x271, t - 1);
    if t != 1 { return }
    let yes = cpu_chance(c, f, 0x24_3b14);
    c.wb(f + 0x270, yes as u8);
    if !yes { c.wb(f + 0x272, 0x1e) }
}

/// What to do with the script when a move has ended: its first byte (20E for the far one, and so on) says.
pub fn script_after_move(c: &mut Ctx, f: u32) {
    zero(c, f, [0x270, 0x271, 0x272, ATTACK, JUMP, 0x22b, BLOCK, 0x255, 0x161]);
    idle(c, f);
    let kind = c.rb(f + SCRIPT);
    let at = c.code_w(0x7_bd82 + kind as u32);
    let v = c.rb(off(f, at));
    let goes_on = match v & 0xf { 0 => true, 2 => false, _ => cpu_chance(c, f, 0x24_4b54) };
    if goes_on && kind < 4 && c.rw(f + 0x140) != c.rw(f + 0x1d6) { c.wb(f + 0x21d, 0) }
    zero(c, f, [SCRIPT_STEP, COMMAND_STEP]);
    if goes_on { return }
    if kind == 6 || kind == 4 && (c.rb(f + 0x1ac) == 0 || c.rb(f + 0x198) == 0) { return script_back(c, f) }
    if kind == 4 { return }
    match v >> 4 {
        0 if kind == 0 => c.ww(f + 0x138, 1),
        0 => {
            cpu_timers_set(c, f);
            c.ww(f + 0x13a, 1);
        }
        2 => script_to_near(c, f, kind),
        4 => script_to_far(c, f, kind),
        _ => if cpu_chance(c, f, 0x24_2ad4) { script_to_near(c, f, kind) } else { script_to_far(c, f, kind) },
    }
}
fn script_to_near(c: &mut Ctx, f: u32, kind: u8) {
    if kind == 0 {
        c.wb(f + SCRIPT, 2);
        cpu_timers_save(c, f);
    }
    scripts_pick(c, f);
}
fn script_to_far(c: &mut Ctx, f: u32, kind: u8) {
    if kind == 0 { return c.ww(f + 0x138, 1) }
    zero(c, f, [0x270, 0x271, 0x272]);
    cpu_timers_set(c, f);
    c.wb(f + SCRIPT, 0);
    if c.rb(f + 0x21d) == 0 { c.ww(f + 0x138, 1) }
    c.wb(f + 0x21d, 0);
    free_time(c, f);
}

/// The character's scripts, two sets with one entry per level (1D6, by health): far away, and near with 32 to pick from.
fn scripts_begin(c: &mut Ctx, f: u32) {
    let v = c.rw(f + 0x1d6);
    c.ww(f + 0x140, v);
    let n = who(c, f);
    let table = c.rl(0x24_ebf8 + 4 * n);
    for i in [0, 2] {
        let at = c.rw(table + i);
        c.wl(f + 0x1e0 + 2 * i, off(table, at));
    }
    scripts_pick(c, f);
}
fn scripts_pick(c: &mut Ctx, f: u32) {
    c.wb(f + 0x216, 0);
    let level = c.rw(f + 0x1d6) << 1;
    let [far, near] = [0x1e0, 0x1e4].map(|a| {
        let table = c.rl(f + a);
        let at = c.rw(off(table, level));
        off(table, at)
    });
    c.wl(f + 0x130, far);
    let v = c.rb(far);
    c.wb(f + 0x20e, v);
    c.ww(f + 0x138, 1);
    let pick = near + if c.rb(f + 0x1ee) != 0 { 0x20 } else { 0 };
    let r = rnd32(c);
    let n = c.rb(pick + r);
    c.wb(f + 0x23e, n);
    let at = c.rw(off(near + 0x40, sx(n) << 1));
    let script = off(near, at);
    c.wl(f + 0x134, script);
    let v = c.rb(script);
    c.wb(f + 0x20f, v);
    c.ww(f + 0x13a, 1);
}
/// Scripts begin with the byte for `script_after_move`; a second one with bit 0 set is an option.
fn script_start(c: &mut Ctx, f: u32, script: u32, [at, first, position, option]: [u32; 4]) {
    c.wl(f + at, script);
    let v = c.rb(script);
    c.wb(f + first, v);
    let more = c.rb(script + 1) & 1;
    c.ww(f + position, 1 + more as u16);
    c.wb(f + option, more);
}
/// The script for reaction 27D.
fn script_react(c: &mut Ctx, f: u32) {
    c.wb(f + 0x216, 0);
    let n = who(c, f);
    let table = c.rl(0x24_ebb4 + 4 * n);
    let what = c.rb(f + 0x27d) as u32;
    let at = c.rw(table + 2 * what);
    let list = off(table, at);
    let r = rnd32(c);
    let n = c.rb(list + r);
    c.wb(f + 0x27e, n);
    let at = c.rw(list + 0x20 + 2 * n as u32);
    script_start(c, f, off(list + 0x20, at), [0x1e8, 0x27c, 0x1ec, 0x27f]);
}
/// The script that answers attack 27A. Some versions of the game have harder ones, or ones for low health.
fn script_attack(c: &mut Ctx, f: u32) {
    c.wb(f + 0x216, 0);
    let n = who(c, f);
    let table = c.rl(0x24_eb70 + 4 * n);
    let attack = c.rb(f + 0x27a) as u32;
    let mut list = c.rl(table + 4 * attack);
    let mut scripts = 0x80;
    if matches!(c.rw(G + 0x2ce), 6 | 8) {
        list += 0x40;
        scripts = 0x40;
    }
    if c.rb(0x7_d7e0 + attack) != 0 {
        let r = random(c) as u32 & 0xf;
        let v = c.code_b(0x7_e556 + r) as u16;
        if v >= c.rw(f + HEALTH) {
            list += 0x20;
            scripts -= 0x20;
        }
    }
    let r = rnd32(c);
    let n = c.rb(list + r);
    c.wb(f + 0x240, n);
    let scripts = list + scripts;
    let at = c.rw(off(scripts, n.wrapping_mul(2) as u16));
    script_start(c, f, off(scripts, at), [0x22c, 0x21c, 0x230, 0x198]);
}

fn script_byte(c: &mut Ctx, f: u32) -> u8 {
    let (script, at, v) = cpu_script(c, f);
    let b = c.rb(off(script, v));
    c.ww(at, v.wrapping_add(1));
    b
}

/// Reads the next command. 210: the script ended (FF) or another one took its place (1).
fn script_read(c: &mut Ctx, f: u32) {
    zero(c, f, [0x210, 0x217, 0x1a1]);
    let level = c.rw(f + 0x1d6);
    if level != c.rw(f + 0x140) {
        c.ww(f + 0x140, level);
        zero(c, f, [0x21d, 0x216]);
        scripts_pick(c, f);
    }
    loop {
        let b = script_byte(c, f);
        if b & 0x80 != 0 { return script_control(c, f, b & 0x7f) }
        c.wb(f + COMMAND, b);
        let args = match b { 0 => 3, 2 | 6 | 0xe => 1, 4 | 0xc => 2, _ => 4 };
        for i in 0..args {
            let v = script_byte(c, f);
            c.wb(f + ARG + i, v);
        }
        let v = c.rb(f + ARG);
        if b == 0xe && v & 0xf0 == 0xc0 {
            let v = script_byte(c, f);
            c.wb(f + ARG + 1, v);
        }
        if b != 0xa { return }
        if v & 0xf0 == 0x50 {
            // A super move, if the meter is full; else this command is passed over.
            c.set_a(6, wide(f));
            c.set_d(0, v as u32 & 0xf);
            c.call(0x7_e150);
            if c.c.sr & m68k::Z == 0 {
                c.wb(f + 0x2b6, 1);
                if c.rb(f + METER) == 0x30 { return }
                c.wb(f + 0x2b6, 0);
                continue;
            }
        }
        return c.wb(f + 0x2b6, 0);
    }
}
/// Commands that decide how the script goes on. Those that mark its end, end an answer or a reaction; the
/// rest are the original's, which goes on reading by itself.
fn script_control(c: &mut Ctx, f: u32, n: u8) {
    let entry = 0x7_e6ce + 2 * n as u32;
    let (at, end) = (c.code_w(entry), c.code_w(entry + 2) != 0);
    let kind = c.rb(f + SCRIPT);
    if end && matches!(kind, 4 | 6) {
        if kind == 6 {
            c.wb(f + 0x16f, 0);
            c.wb(f + 0x19b, 1);
        }
        return c.wb(f + 0x210, 0xff);
    }
    c.set_a(6, wide(f));
    c.set_d(0, 0);
    c.call(off(0x7_e6ce, at));
}

/// The script's part in a frame.
fn script_step(c: &mut Ctx, f: u32) {
    let kind = c.rb(f + SCRIPT);
    if c.rb(f + SCRIPT_STEP) == 0 {
        next(c, f + SCRIPT_STEP);
        if kind < 4 { c.wb(f + 0x161, 0) }
        // An answer to these two attacks ends with them.
        if kind == 4 && matches!(c.rb(f + 0x27a), 4 | 0x10) && c.rb(f + 0x278) == 0 { return script_over(c, f) }
        script_read(c, f);
        let v = c.rb(f + 0x210);
        if kind >= 4 && v & 0x80 != 0 { return script_over(c, f) }
        if kind < 4 && v != 0 {
            c.wb(f + 0x210, 0);
            next(c, f + SCRIPT_STEP);
        }
    }
    match c.rb(f + COMMAND) {
        0 => wait(c, f),
        2 => walk_to(c, f),
        4 => approach(c, f),
        6 => {
            let v = c.rb(f + ARG) == 0;
            c.wb(f + LOW, v as u8);
            script_next(c, f)
        }
        8 => jump(c, f),
        0xa => attack(c, f),
        0xc => special(c, f),
        _ => guard(c, f),
    }
}
fn script_over(c: &mut Ctx, f: u32) {
    script_back(c, f);
    script_step(c, f);
}
/// On to the next command, still in this frame.
fn script_next(c: &mut Ctx, f: u32) {
    zero(c, f, [SCRIPT_STEP, COMMAND_STEP, ATTACK, BLOCK, JUMP]);
    idle(c, f);
    script_step(c, f);
}
/// The end of a command's turn: on if it is done, or over to the near script when there is time for that.
fn command_ends(c: &mut Ctx, f: u32, done: bool) {
    if done { return script_next(c, f) }
    if c.rb(f + SCRIPT) != 0 || c.rb(f + 0x270) == 0 { return }
    cpu_timers_save(c, f);
    c.wb(f + SCRIPT, 2);
    c.ww(f + 0x13a, 1);
    script_next(c, f);
}
/// The first time a command is run.
fn command_first(c: &mut Ctx, f: u32) -> bool {
    let first = c.rb(f + COMMAND_STEP) == 0;
    if first { c.wb(f + COMMAND_STEP, 2) }
    first
}
/// Counts 220 down: true at 0.
fn waited(c: &mut Ctx, f: u32) -> bool {
    let t = c.rb(f + 0x220).wrapping_sub(1);
    c.wb(f + 0x220, t);
    t == 0
}
fn opponent_falls(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + 0x197) & 0x80 != 0
}

/// Waits until...
fn wait(c: &mut Ctx, f: u32) {
    let what = c.rb(f + ARG);
    let it = other(c, f);
    if command_first(c, f) {
        zero(c, f, [JUMP, ATTACK, BLOCK]);
        idle(c, f);
        let (a, b) = (c.rb(f + ARG + 1), c.rb(f + ARG + 2));
        match what {
            0 => {
                let v = c.rb(off(f + 0x1d8, sx(a)));
                c.wb(f + 0x220, v);
            }
            4 => {
                c.ww(f + 0x234, a as u16 + 0x28);
                if c.rb(it + AIR) == 0 { return script_next(c, f) }
            }
            6 | 0xa => {
                set_low(c, f + 0x232, a);
                if what == 0xa { set_low(c, f + 0x234, b) }
                let r = rnd32(c);
                let v = c.code_b(0x7_cd00 + r);
                c.wb(f + 0x220, v);
            }
            0xc => c.wb(f + 0x220, a),
            0xe => set_low(c, f + 0x232, a),
            _ => {}
        }
    }
    let done = match what {
        // some time has gone by
        0 | 0xc => waited(c, f),
        // what it threw is gone
        2 => c.rw(f + 0x1d4) == 0 && c.rw(f + 0x2ae) == 0,
        // the opponent has landed, or falls below a height
        4 => c.rb(it + AIR) == 0 || opponent_falls(c, f) && c.rw(f + 0x234) >= c.rw(it + Y),
        // the opponent is near, or time is over
        6 => c.rw(f + GAP) < c.rw(f + 0x232) || waited(c, f),
        // the opponent can be hit
        8 => {
            let frame = c.rl(it + ANIM);
            [8, 9, 0xa].iter().any(|i| c.rb(frame + i) != 0)
        }
        // the opponent falls, near and low, or time is over
        0xa => waited(c, f) || c.rw(f + GAP) < c.rw(f + 0x232) && opponent_falls(c, f) && c.rw(f + 0x234) >= c.rw(it + Y),
        // what the opponent threw is near or gone
        _ => {
            let mut shot = c.rw(it + 0x1d4);
            if shot == 0 { shot = c.rw(it + 0x2ae) }
            shot == 0 || {
                let d = c.rw(near(shot) + X).wrapping_sub(c.rw(f + X)) as i16;
                d.unsigned_abs() < c.rw(f + 0x232)
            }
        }
    };
    command_ends(c, f, done);
}

/// Can it get no further the way it wants to?
fn stuck(c: &mut Ctx, f: u32) -> bool {
    if c.rw(PUSHED) != 0 { return true }
    let mut wall = c.rb(f + AT_WALL);
    if wall == 0 { wall = c.rb(f + 0x5b) }
    wall != 0 && wall - 1 == c.rb(f + GO)
}
fn at_goal(c: &mut Ctx, f: u32) -> bool {
    c.rw(f + X).wrapping_sub(c.rw(f + GOAL)).wrapping_add(4) <= 8
}

/// Walks some way forwards (80) or back; 40: one of 32 distances.
fn walk_to(c: &mut Ctx, f: u32) {
    if command_first(c, f) {
        zero(c, f, [LOW, JUMP]);
        let v = c.rb(f + ARG);
        let right = (v & 0x80 != 0) != (c.rb(f + FLIP) != 0);
        // The original turns only the lowest bit.
        c.wb(f + GO, right as u8);
        let n = v as u32 & 0xf;
        let at = if v & 0x40 != 0 { 0x7_df50 + 0x20 * n + rnd32(c) } else { 0x7_cf6a + n };
        let mut by = sx(c.rb(at));
        if !right { by = by.wrapping_neg() }
        let x = c.rw(f + X).wrapping_add(by);
        c.ww(f + GOAL, x);
    }
    let done = at_goal(c, f) || stuck(c, f);
    command_ends(c, f, done);
}

/// Sets the goal 226 pixels from the opponent's edge; is it to the right?
fn goal_by_opponent(c: &mut Ctx, f: u32) -> bool {
    if c.rb(G + 0xde0) != 0 { face_each_other(c) }
    let it = other(c, f);
    let mut d = c.rw(it + WIDTH).wrapping_add(c.rw(f + 0x226));
    if c.rb(it + FACE_RIGHT) == 0 { d = d.wrapping_neg() }
    let goal = c.rw(it + X).wrapping_add(d);
    c.ww(f + GOAL, goal);
    goal >= c.rw(f + X)
}
/// Walks to a distance from the opponent.
fn approach(c: &mut Ctx, f: u32) {
    if command_first(c, f) {
        zero(c, f, [LOW, JUMP]);
        let (how, by) = (c.rb(f + ARG), c.rb(f + ARG + 1));
        let (mut v, mut back) = (by as u16, how & 0x80 != 0);
        if by != 0 {
            // No nearer than that.
            if how & 1 != 0 { c.wb(f + COMMAND_STEP, 4) }
        } else {
            let mut n = how;
            if how & 0x40 != 0 {
                let r = rnd32(c);
                n = c.rb(0x7_e050 + 0x20 * (how as u32 & 0x3f) + r);
                back |= n & 0x80 != 0;
            }
            v = c.rw(0x7_d0ba + 2 * (n as u32 & 0x7f));
        }
        if back { v = v.wrapping_neg() }
        c.ww(f + 0x226, v);
    }
    let right = goal_by_opponent(c, f);
    c.wb(f + GO, right as u8);
    let done = if c.rb(f + COMMAND_STEP) == 2 {
        at_goal(c, f)
    } else if c.rb(f + FLIP) != 0 {
        !right
    } else {
        right
    };
    let done = done || stuck(c, f);
    command_ends(c, f, done);
}

/// Which side of the stage it is on, for moves that care.
fn note_side(c: &mut Ctx, f: u32) {
    let v = c.rw(f + X) <= 0x280;
    c.wb(f + 0x1af, v as u8);
}

/// Jumps, and may attack on the way: 22B.
fn jump(c: &mut Ctx, f: u32) {
    match c.rb(f + COMMAND_STEP) {
        0 => {
            c.wb(f + COMMAND_STEP, 2);
            c.wb(f + JUMP, 1);
            zero(c, f, [LOW, 0x148, 0x14d, 0x146, 0x22b]);
            let [how, attack, near, low] = [0, 1, 2, 3].map(|i| c.rb(f + ARG + i));
            c.wb(f + 0x227, how & 0xf);
            c.wb(f + 0x22a, attack);
            set_low(c, f + 0x228, near);
            set_low(c, f + 0x238, low);
            note_side(c, f);
            if how & 0xf0 == 0 || attack & 0x10 != 0 && !cpu_chance(c, f, 0x24_32f4) { return }
            if attack & 0x80 != 0 { c.wb(f + 0x146, 1) }
            c.wb(f + 0x22b, 1);
            c.wb(f + 0x188, 4);
            c.wb(f + 0x187, attack & 0xf);
            if how & 0x80 != 0 { c.wb(f + 0x14d, 1) }
            c.wb(f + 0x186, if how & 0x20 != 0 { 2 } else { 0 });
        }
        2 => if c.rb(f + AIR) != 0 { next(c, f + COMMAND_STEP) },
        _ => if c.rb(f + AIR) | c.rb(f + 0x255) == 0 { script_next(c, f) },
    }
}

/// Does a special move have to wait, because what it would throw is still there?
fn special_waits(c: &mut Ctx, f: u32, n: u8) -> bool {
    if c.rb(f + OLD) != 0 { return n == 0 && (c.rw(f + 0x1d4) != 0 || c.rw(f + 0x2ae) != 0) }
    let me = c.rb(f + CHARACTER) as u32;
    c.code_w(0x40c2 + 2 * me) as u32 >> (n >> 1 & 0x1f) & 1 != 0 && c.rw(f + 0x1d4) != 0
}

/// The part that attacks with fists and feet share. While one shows, the next may be put in its place (288).
fn attack_begin(c: &mut Ctx, f: u32) {
    c.wb(f + COMMAND_STEP, 2);
    c.wb(f + 0x2b2, 0);
    c.wb(f + ATTACK, 1);
    note_side(c, f);
    if c.rb(f + SCRIPT) != 4 && c.rb(f + 0x288) == 0 && c.rb(f + 0x216) != 0 {
        let it = other(c, f);
        let frame = c.rl(it + ANIM);
        let v = c.rb(frame + 0x12) != 0;
        c.wb(f + LOW, v as u8);
    }
    zero(c, f, [0x146, 0x14a, 0x148]);
}
fn attack_goes_on(c: &mut Ctx, f: u32) {
    if c.rb(f + ATTACK) == 0 {
        zero(c, f, [0x287, 0x288]);
        return script_next(c, f);
    }
    if c.rb(f + 0x288) == 0 || c.rb(f + 0x287) == 0 || stopped(c) { return }
    c.wb(f + 0x288, 0);
    let t = c.rb(f + 0x47).wrapping_sub(4);
    c.wb(f + 0x47, if t & 0x80 != 0 { 0 } else { t });
    let n = c.rb(f + 0x28b) & 0xf;
    if special_waits(c, f, n) { return }
    for i in 0..5 {
        let v = c.rb(f + 0x28a + i);
        c.wb(f + COMMAND + i, v);
    }
    c.wb(f + STEP, 0);
    c.wb(f + STEP2, 0);
    attack_start(c, f);
}
fn attack(c: &mut Ctx, f: u32) {
    if c.rb(f + COMMAND_STEP) == 0 { attack_start(c, f) } else { attack_goes_on(c, f) }
}
fn attack_start(c: &mut Ctx, f: u32) {
    loop {
        attack_begin(c, f);
        c.wb(f + 0x186, 0);
        let [v, a, b, d] = [0, 1, 2, 3].map(|i| c.rb(f + ARG + i));
        match v {
            0x80.. => {
                c.wb(f + 0x146, 1);
                if v & 0x40 != 0 { c.wb(f + 0x2b2, a) }
                c.wb(f + 0x187, if v & 0x40 != 0 { v & 0xf } else { v & 0x7f });
            }
            0..0x40 => c.wb(f + 0x187, v),
            0x40..0x50 => {
                c.wb(f + 0x187, v & 0xf);
                c.wb(f + 0x221, a.wrapping_sub(1));
                c.wb(f + 0x14a, 1);
            }
            // A special move.
            _ => {
                c.wb(f + 0x186, v & 0xf);
                c.wb(f + 0x187, a);
                c.wb(f + 0x149, b);
                c.wb(f + 0x168, d);
                c.wb(f + 0x148, 2);
                if special_waits(c, f, v & 0xf) {
                    c.wb(f + ARG, a);
                    c.wb(f + ARG + 2, 0);
                    continue;
                }
            }
        }
        return;
    }
}
/// Kicks.
fn special(c: &mut Ctx, f: u32) {
    if c.rb(f + COMMAND_STEP) != 0 { return attack_goes_on(c, f) }
    attack_begin(c, f);
    c.wb(f + 0x2b6, 0);
    c.wb(f + 0x186, 2);
    let (v, a) = (c.rb(f + ARG), c.rb(f + ARG + 1));
    if v & 0x80 != 0 { c.wb(f + 0x146, 1) }
    if v & 0xc0 == 0xc0 {
        c.wb(f + 0x187, v & 0xf);
        c.wb(f + 0x2b2, a);
    } else if v & 0x40 == 0 {
        c.wb(f + 0x187, v & 0x7f);
    } else {
        c.wb(f + 0x187, v & 0xf);
        c.wb(f + 0x221, a);
        c.wb(f + 0x14a, 1);
    }
}

/// Blocks, for a while picked at random (21E).
fn guard(c: &mut Ctx, f: u32) {
    let step = c.rb(f + COMMAND_STEP);
    if step == 0 {
        c.wb(f + COMMAND_STEP, 2);
        c.wb(f + BLOCK, 1);
        c.wb(f + 0x21f, 0);
        let v = c.rb(f + ARG);
        let (how, time) = match v {
            0xc1 | 0xc2 => (v & 0x7f, c.rb(f + ARG + 1)),
            3 => (0, 2),
            0x83 => (2, 2),
            _ => {
                c.wb(f + 0x21f, v & 0x80);
                let r = rnd32(c);
                (v & 0x7f, c.rb(if v & 0x80 != 0 { 0x7_d52a } else { 0x7_d50a } + r))
            }
        };
        c.wb(f + 0x27b, how);
        c.wb(f + 0x21e, time);
    }
    if step < 4 {
        c.set_a(6, wide(f));
        c.call(0x7_d558);
        if c.c.sr & m68k::Z == 0 { return }
    }
    c.wb(f + BLOCK, 0);
    if step == 0 { c.wb(f + COMMAND_STEP, 4) } else { script_next(c, f) }
}
