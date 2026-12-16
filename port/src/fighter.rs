//! The fighters.
use super::{input::{debug_meter, random}, object::*, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

/// Asks about a field of fighter a6: Z if it is 0.
macro_rules! ask {
    ($a:expr) => { |c| { let v = c.rb($a(c.a(6))); c.set_z(v == 0) } };
}

entries! {
    0x004052 => meter_add(0) |c| { let (f, v) = (c.a(6), c.d(0) as u8); meter_add(c, f, v) };
    0x004250 => cpu_chances(D0 | D1 | D2 | D6 | A0 | A1) |c| { let f = c.a(6); cpu_chances(c, f) };
    0x00448a => button_pressed(D1 | D5 | ZF) |c| {
        let f = c.a(6);
        let v = button_pressed(c, f);
        if v { c.set_d(0, 1) } else { c.set_dw(0, 0) }
        c.set_z(!v);
    };
    0x0044d0 => pressed(ZF) |c| { let v = newly(c, INPUT, INPUT_LAST) & c.dw(1); c.set_dw(0, v); c.set_z(v == 0) };
    0x0044de => released(ZF) |c| { let v = newly(c, INPUT_LAST, INPUT) & c.dw(1); c.set_dw(0, v); c.set_z(v == 0) };
    0x00524e => fighter_anim(D1 | D6 | A0 | A4) |c| { let (f, n, i) = (c.a(6), c.dw(1), c.d(0) as u8); fighter_anim(c, f, 0x10_0088, n, i) };
    0x005256 => fighter_anim_first(D1 | D6 | A0 | A4) |c| { let (f, n) = (c.a(6), c.dw(1)); fighter_anim(c, f, 0x10_0110, n, 0) };
    0x077f02 => fighters_frame(JUNK) fighters_frame;
    0x078030 => fighter_frame(JUNK) |c| { let f = c.a(6); fighter_frame(c, f) };
    0x07805a => overlay_set(D0 | A0 | A1) |c| { let f = c.a(6); overlay_set(c, f) };
    0x07819c => cpu_level(D0 | D1 | D2 | D6 | A0 | A1) |c| { let f = c.a(6); cpu_level(c, f) };
    0x0781fc => stand_timers(D0 | D1 | A0) |c| { stand_timer(c, P1); stand_timer(c, P2) };
    0x078480 => move_flags_clear(0) |c| { let f = c.a(6); c.wb(f + 0x1b2, 0); move_flags_clear(c, f) };
    0x078484 => move_flags_clear_2(0) |c| { let f = c.a(6); move_flags_clear(c, f) };
    0x07afba => shot_near(D0 | A0 | ZF) |c| { let f = c.a(6); let v = shot_near(c, f); c.set_d(0, v as u32); c.set_z(!v) };
    0x07af3a => blocks(D1 | A0 | ZF) |c| { let f = c.a(6); let v = blocks(c, f); c.set_d(0, v); c.set_z(v == 0) };
    0x07affe => faces_right(D0 | ZF) |c| { let f = c.a(6); let v = faces_right(c, f); c.set_z(v) };
    0x07b008 => holds_up(D0 | ZF) |c| { let f = c.a(6); let v = c.rb(f + 0x1ad) == 0 && c.rw(f + INPUT) & 8 != 0; c.set_z(!v) };
    0x07b01c => in_air(ZF) |c| {
        let f = c.a(6);
        let v = c.rw(f + Y) > 0x28;
        if !v { c.ww(f + Y, 0x28) }
        c.set_d(0, v as u32);
        c.set_z(!v);
    };
    0x07b032 => fight_stopped(ZF) ask!(|_| G + 0xdd2);
    0x07b332 => holds_down(D0 | ZF) |c| { let f = c.a(6); let v = c.rw(f + INPUT) & 4 != 0; c.set_z(!v) };
    0x07c8ac => cpu_asks_215(ZF) ask!(|f| f + 0x215);
    0x07c8ba => cpu_faces_right(D0 | ZF) |c| { let f = c.a(6); let v = faces_right(c, f); c.set_z(v) };
    0x07c8c4 => cpu_asks_213(ZF) ask!(|f| f + 0x213);
    0x07c8ca => cpu_stopped(ZF) ask!(|_| G + 0xdd2);
    0x07c916 => cpu_asks_212(ZF) ask!(|f| f + 0x212);
    0x07c952 => cpu_asks_147(ZF) ask!(|f| f + 0x147);
    0x07d632 => cpu_timers_set(0) |c| { let f = c.a(6); cpu_timers_set(c, f) };
    0x07d962 => cpu_reacts(ZF) |c| { let f = c.a(6); let v = cpu_reacts(c, f); c.set_d(0, v as u32); c.set_z(v == 0) };
    0x07dc76 => cpu_attacks(ZF) |c| { let f = c.a(6); let v = cpu_attacks(c, f); c.set_d(0, v as u32); c.set_z(v == 0) };
    0x07dd94 => cpu_free(ZF) |c| { let f = c.a(6); let v = c.rb(f + 0x200) == 0 && c.rb(f + 0x270) != 0; c.set_d(0, v as u32); c.set_z(!v) };
    0x07de52 => cpu_chance(D0 | D1 | D2 | A0 | ZF) |c| { let (f, a) = (c.a(6), c.a(0)); let v = cpu_chance(c, f, a); c.set_z(!v) };
    0x07e566 => cpu_script(D1) |c| { let f = c.a(6); let (script, at, v) = cpu_script(c, f); c.set_a(0, script); c.set_a(1, at); c.set_d(0, v as u32) };
    0x07e592 => cpu_script_next(D1) |c| {
        let f = c.a(6);
        let (script, at, v) = cpu_script(c, f);
        let b = c.rb(off(script, v));
        c.ww(at, v.wrapping_add(1));
        c.set_a(0, script);
        c.set_a(1, at);
        c.set_d(0, b as u32);
    };
    0x07ed76 => cpu_script_byte(0) |c| {
        let (a, i) = (c.a(0), c.dw(2));
        let v = c.rb(off(a, i));
        c.set_dw(0, v as u16);
        c.set_dw(2, i.wrapping_add(1));
    };
    0x0bf656 => push_apart_keep(JUNK & !A6 & !D3) push_apart;
    0x0bf662 => push_apart(JUNK & !D3) push_apart;
}

/// The other fighter.
pub fn other(c: &mut Ctx, f: u32) -> u32 {
    near(c.rw(f + OTHER))
}

/// Super meter, 30 hex at most.
pub fn meter_add(c: &mut Ctx, f: u32, by: u8) {
    let v = c.rb(f + METER).wrapping_add(by);
    c.wb(f + METER, if v > 0x30 { 0x30 } else { v });
}

/// A number per character: 10 for what `OLD` makes of them.
fn table_number(c: &mut Ctx, f: u32) -> u8 {
    if c.rb(f + OLD) != 0 { 0x10 } else { c.rb(f + CHARACTER) }
}

/// Starts animation `n` (an offset into the character's table), variant `i`. `table` has the
/// addresses of small functions that stand before the characters' tables.
pub fn fighter_anim(c: &mut Ctx, f: u32, table: u32, n: u16, i: u8) {
    let human = c.rb(f + HUMAN) != 0;
    let mut who = table_number(c, f);
    if c.rb(f + OLD) != 0 {
        if !human { who = 0x21 }
    } else if human && c.rb(f + 0x3b6) != 0 {
        who = who.wrapping_add(0x11);
    }
    let function = c.rl(off(table, (who as i8 as u16) << 2));
    let list = function + match table { 0x10_0000 => 0x34, 0x10_0088 => 0x2a, _ => 4 };
    let at = c.code_w(off(list, n));
    let list = off(list, at);
    let a = nth(c, list, i);
    // Some attacks shout by this (`sound_voice`).
    if table == 0x10_0110 { c.set_d(0, 0) }
    c.set_dw(0, a.wrapping_sub(list) as u16);
    anim_set(c, f, a);
}

/// Bits on in field `now` that are off in `last`, of fighter a6.
fn newly(c: &mut Ctx, now: u32, last: u32) -> u16 {
    let f = c.a(6);
    c.rw(f + now) & !c.rw(f + last)
}

/// Notes which punch or kick was just pressed: 186 0 punch, 2 kick; 187 its strength 0, 2, 4. The weakest counts.
pub fn button_pressed(c: &mut Ctx, f: u32) -> bool {
    let v = c.rw(f + INPUT) & !c.rw(f + INPUT_LAST) & 0x770;
    if v == 0 { return false }
    let kick = v & 0x70 == 0;
    let strength = if kick { v >> 8 } else { v >> 4 }.trailing_zeros() as u8;
    c.wb(f + 0x186, if kick { 2 } else { 0 });
    c.wb(f + 0x187, 2 * strength);
    true
}

/// Eight numbers for what the computer does, by character and level, each a little more or less.
fn cpu_chances(c: &mut Ctx, f: u32) {
    const TABLE: u32 = 0x24_0092;
    let who = table_number(c, f);
    let at = c.rw(off(TABLE, sx(who).wrapping_mul(2)));
    let table = off(TABLE, at);
    let level = c.rw(f + LEVEL);
    for i in 0..8 {
        let r = random(c) as u32 & 0x1f;
        let v = c.rb(off(table + 0x20 * i, level)).wrapping_add(c.rb(table + 0x100 + 0x20 * i + r));
        c.wb(f + 0x1d8 + i, if v as i8 <= 0 { 1 } else { v });
    }
}

pub fn cpu_level(c: &mut Ctx, f: u32) {
    let v = c.rw(G + 0xc52);
    c.ww(f + LEVEL, v);
    if c.rb(G + 0x349) != 0 && (c.rb(G + 0xcbb) != 0) == (c.rb(f + PLAYER2) != 0) {
        c.ww(f + LEVEL, 8);
        c.set_a(6, wide(f));
        c.call(0x7_81da);
    }
    defence_level(c, f);
    c.set_d(1, 0);
    cpu_chances(c, f);
}

/// Both fighters' turn. Who goes first is random, but a fighter who has hold of the other
/// starts over, with the other one after them.
fn fighters_frame(c: &mut Ctx) {
    debug_meter(c, 0);
    for f in [P1, P2] {
        let v = c.rl(f + 0x1d0);
        c.wl(f + 0x1b8, v);
        for (from, to) in [(X, 0x1cc), (Y, 0x1d0)] {
            let v = c.rl(f + from);
            c.wl(f + to, v);
        }
    }
    // Which way the opponent goes: 1 up, FF down.
    for (f, it) in [(P2, P1), (P1, P2)] {
        let (now, last) = (c.rl(it + 0x1d0), c.rl(it + 0x1b8));
        c.wb(f + 0x197, if now == last { 0 } else if now > last { 1 } else { 0xff });
        c.set_d(1, if now < last { 0xffff_ffff } else { 1 });
    }
    stand_timer(c, P1);
    stand_timer(c, P2);
    count_down(c, P1 + 0x191);
    count_down(c, P2 + 0x191);
    if c.rb(HOLD) != 0 {
        let [a, b] = [0, 2].map(|i| near(c.rw(HOLD_ORDER + i)));
        fighter_frame(c, a);
        return fighter_frame(c, b);
    }
    let swap = random(c) & 1 == 0;
    // Like d3, the upper half of d1 may go into a sound command.
    c.set_d(1, 0x5555_5555);
    let (a, b) = if swap { (P2, P1) } else { (P1, P2) };
    c.wb(G + 0x33e, 1 + swap as u8);
    c.ww(ORDER, a as u16);
    c.ww(ORDER + 2, b as u16);
    for (f, it) in [(a, b), (b, a)] {
        fighter_frame(c, f);
        if c.rb(f + THROWING) != 0 {
            c.ww(HOLD_ORDER, f as u16);
            fighter_frame(c, f);
            c.ww(HOLD_ORDER + 2, it as u16);
            return fighter_frame(c, it);
        }
    }
    c.ww(PUSHED, 0);
    let t = c.rb(G + 0xde0);
    if t != 0 { return c.wb(G + 0xde0, t - 1) }
    front_fighter(c);
    face_each_other(c);
    fighters_moved(c);
    push_apart(c);
    let d = (c.rw(P2 + Y).wrapping_sub(c.rw(P1 + Y)) as i16).unsigned_abs();
    c.ww(P1 + GAP + 2, d);
    c.ww(P2 + GAP + 2, d);
    gap_to(c, P1, P2);
    gap_to(c, P2, P1);
}

fn fighter_frame(c: &mut Ctx, f: u32) {
    let human = c.rb(f + HUMAN) != 0;
    if !human { cpu_level(c, f) }
    c.set_a(6, wide(f));
    c.set_d(0, 0);
    c.call(if human { 0x7_8270 } else { 0x7_bb22 });
    stay_on_screen(c, f);
    overlay_set(c, f);
}

/// The second picture that the fighter's frame asks for, if there is one (`draw_overlay`).
fn overlay_set(c: &mut Ctx, f: u32) {
    c.wb(f + 0x1a2, 0);
    if c.rb(f) == 0 || c.rb(f + 0x14c) == 0 { return }
    let frame = c.rl(f + ANIM);
    let n = c.rb(frame + 0x15);
    if n == 0 || n == 0xff { return }
    c.wb(f + 0x1a2, 1);
    let at = c.rl(f + 0x1b4) + 8 * n as u32;
    for i in 0..4 {
        let v = c.rw(at + 2 * i);
        c.ww(f + 0x1a4 + 2 * i, v);
    }
}

/// Counts the time on the ground without moving; 192 is set when it is over.
fn stand_timer(c: &mut Ctx, f: u32) {
    let stick = c.rw(f + INPUT) & 0xf;
    let blocked = c.rb(f + 0x5b) | c.rb(f + AT_WALL) != 0;
    if c.rw(f + Y) != 0x28 || stick & 4 == 0 && stick != 0 && (stick & 8 != 0 || !blocked) {
        c.wb(f + 0x192, 0);
        return c.wb(f + 0x193, 0);
    }
    let t = c.rb(f + 0x193);
    if t != 0 {
        c.wb(f + 0x193, t - 1);
        if t != 1 { return }
        c.wb(f + 0x192, 1);
    }
    let r = random(c) as u32 & 0xf;
    let v = c.code_b(0x7_8256 + r);
    c.wb(f + 0x193, v);
}

pub fn move_flags_clear(c: &mut Ctx, f: u32) {
    for a in [0x18b, 0x29d, 0x4d, 0x62, 0x70, 0x56, 0x2a7, SUPER] { c.wb(f + a, 0) }
}

pub fn faces_right(c: &mut Ctx, f: u32) -> bool {
    c.rb(f + FACE_RIGHT) == c.rb(f + FLIP)
}

/// Is there something thrown by the opponent close enough to block: nearer than E0 hex pixels if it comes
/// towards `f`, 70 if it goes away.
fn shot_near(c: &mut Ctx, f: u32) -> bool {
    let it = other(c, f);
    let mut shot = c.rw(it + 0x1d4);
    if shot == 0 { shot = c.rw(it + 0x2ae) }
    if shot == 0 { return false }
    let shot = near(shot);
    let d = c.rw(shot + X).wrapping_sub(c.rw(f + X));
    let left = d & 0x8000 != 0;
    let comes = (c.rb(shot + FLIP) != 0) == left;
    (d as i16).unsigned_abs() <= if comes { 0xe0 } else { 0x70 }
}

/// Does the stick say block, with an attack near? 0: no.
pub fn blocks(c: &mut Ctx, f: u32) -> u32 {
    if !shot_near(c, f) {
        let it = other(c, f);
        if c.rb(it + 0x18b) == 0 || c.rw(f + GAP) > 0xe0 { return 0 }
    }
    // Debug switches: always block.
    if c.rb(DEBUG) != 0 && c.rb(G + 0x93) & 4 == 0 && c.rb(G + 0x93) & 0x40 != 0 && c.rb(f + 0x1ef) != 0 { return 1 }
    let stick = c.rw(f + INPUT);
    let it = other(c, f);
    if c.rb(it + 0x29d) != 0 {
        // Attacks that pass over: away from them, not from the fighter.
        c.set_a(0, wide(it));
        c.set_a(6, wide(f));
        c.set_d(1, stick as u32);
        c.call(0x7_caf0);
        if c.c.sr & m68k::Z == 0 { return stick as u32 }
    }
    (stick & if c.rb(f + FLIP) != 0 { 2 } else { 1 } != 0) as u32
}

/// Sixteen timers start again; those that are 0 from the start clear their counterparts.
pub fn cpu_timers_set(c: &mut Ctx, f: u32) {
    for i in 0..16 {
        let v = c.rb(f + 0x260 + i);
        c.wb(f + 0x170 + i, v);
        if v == 0 { c.wb(f + 0x241 + i, 0) }
    }
}

/// Is the computer to react to the opponent: 0 no.
pub fn cpu_reacts(c: &mut Ctx, f: u32) -> u8 {
    if c.rb(f + 0x19b) != 0 || c.rb(f + 0x16f) != 0 { return 0 }
    let seen = c.rb(f + 0x199) != 0;
    if c.rb(f + 0x200) != 6 {
        if seen { c.wb(f + 0x16f, 1) }
        return seen as u8;
    }
    if !seen { return if c.rb(f + 0x27f) != 0 { 0 } else { 3 } }
    if c.rb(f + 0x19a) == c.rb(f + 0x27d) { return 0 }
    c.wb(f + 0x16f, 1);
    2
}

/// Is the computer to answer an attack: 0 no.
pub fn cpu_attacks(c: &mut Ctx, f: u32) -> u8 {
    if c.rb(f + 0x16f) != 0 || c.rb(f + 0x194) != 0 || c.rb(f + 0x161) != 0 { return 0 }
    let seen = c.rb(f + 0x278) != 0;
    if c.rb(f + 0x200) != 4 {
        if seen { c.wb(f + 0x194, 1) }
        return seen as u8;
    }
    if !seen { return if c.rb(f + 0x198) != 0 { 0 } else { 3 } }
    if c.rb(f + 0x275) == c.rb(f + 0x27a) { return 0 }
    c.wb(f + 0x194, 1);
    2
}

/// Tosses a coin: each character has 32 bits per level in `table`, one of which is picked.
pub fn cpu_chance(c: &mut Ctx, f: u32, table: u32) -> bool {
    let who = c.rb(f + CHARACTER) as u32;
    let at = c.rw(table + 2 * who);
    let level = c.rw(f + LEVEL);
    let bits = c.rl(off(off(table, at), level << 2));
    bits >> (random(c) & 0x1f) & 1 != 0
}

/// The script the computer follows now (each kind of situation has one), where its position is kept, and the position.
pub fn cpu_script(c: &mut Ctx, f: u32) -> (u32, u32, u16) {
    let i = 2 * c.rb(f + 0x200) as u32;
    let (script, at) = (c.code_w(0x7_e582 + i), c.code_w(0x7_e584 + i));
    let script = c.rl(off(f, script));
    let at = off(f, at);
    (script, at, c.rw(at))
}

/// Moves fighters out of each other. 160 tells each of them if they were pushed to the right.
pub fn push_apart(c: &mut Ctx) {
    if c.rb(G + 0xcb3) == 0 && c.rb(G + 0x317) == 0 && c.rb(G + 0xc62) != 0 { return }
    c.ww(PUSHED, 0);
    if c.rb(P1) == 0 { return }
    let Some(deep) = push_depth(c) else { return };
    if deep != 0 { c.ww(PUSHED, 1) }
    // At most 8 to the left at once; the original forgot to limit the other way.
    let by = (deep as i16).max(-8);
    let (air1, air2) = (c.rb(P1 + AIR), c.rb(P2 + AIR));
    if air1 | air2 == 0 { return push_both(c, deep as i16) }
    let [wall1, wall2] = [P1, P2].map(|f| {
        let v = c.rb(f + AT_WALL);
        if v != 0 { v } else { c.rb(f + 0x5b) }
    });
    let away = by.saturating_abs();
    // Fighters at a wall stay there, and the other one makes room. `first`: player 1 does.
    let (first, by) = match (wall1, wall2) {
        (0, 0) => {
            if air1 & air2 != 0 && c.rw(P1 + SPEED_X) != 0 && c.rw(P2 + SPEED_X) != 0 { return push_both(c, deep as i16) }
            let half = by >> 1;
            add(c, P2, half);
            add(c, P1, -half);
            return pushed(c, half as i8 >= 0);
        }
        (0, w) => (true, if w == 1 { -away } else { away }),
        (w, 0) => (false, if w == 1 { away } else { -away }),
        (a, b) if a != b => return,
        // Both at the same wall: the higher one makes room.
        (w, _) => {
            let first = c.rw(P1 + Y) >= c.rw(P2 + Y);
            (first, if (w == 1) != first { away } else { -away })
        }
    };
    if first {
        add(c, P1, by.wrapping_neg());
        pushed(c, (deep as i8) < 0);
    } else {
        add(c, P2, by);
        pushed(c, by as i8 >= 0);
    }
}
fn add(c: &mut Ctx, f: u32, by: i16) {
    let v = c.rw(f + X).wrapping_add(by as u16);
    c.ww(f + X, v);
}
fn pushed(c: &mut Ctx, right: bool) {
    c.wb(P1 + 0x160, !right as u8);
    c.wb(P2 + 0x160, right as u8);
}

/// Half the way each; an odd pixel is for the one who moved more.
fn push_both(c: &mut Ctx, by: i16) {
    let (half, odd) = (by / 2, by % 2);
    let [v1, v2] = [P1, P2].map(|f| ((c.rl(f + MOVED_X) >> 8) as i16).unsigned_abs());
    // For a sound command that may follow (`push_depth`).
    let d3 = c.rl(P2 + MOVED_X) >> 8 & 0xffff_0000 | v2 as u32;
    c.set_d(3, d3);
    add(c, P1, -half);
    add(c, P2, half);
    if v1 > v2 { add(c, P1, -odd) }
    if v1 < v2 { add(c, P2, odd) }
    // Original: not looked at if both moved the same.
    pushed(c, v1 != v2 && half as i8 >= 0);
}
