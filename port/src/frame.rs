//! What happens once a frame, in the vertical blank: registers out, inputs in, coins, tasks woken.
use super::{hud::hud_upload, input::{coin_history, debug_show, scroll_out, sound_out}, sound::{message_put, sound_put}, vars::*, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | D7 | A0 | A1 | A2 | A3 | A4 | A6;

entries! {
    0x001a6c => vertical_blank(JUNK) vertical_blank;
    0x001db2 => scroll_copies(D0 | D1) scroll_copies;
    0x002208 => raster_scroll(D0 | D1) raster_scroll;
    0x0022e2 => coins_frame(JUNK) coins_frame;
}

/// The scroll registers' copies: x and y of each layer, from the game's own with their y upwards.
const LAYERS: u32 = G + 0x5c;
/// Those of the frame before.
const LAYERS_LAST: u32 = G + 0x72;
/// A fight's cameras are running.
const IN_FIGHT: u32 = G + 0x343;
const FLIP_SCREEN: u32 = G + 0x2de;
/// The stage whose way of scrolling to use.
const SCROLL_STAGE: u32 = G + 0xcb0;
const CREDITS: u32 = G + 0x2e9;
/// Counts coins that are still to be heard.
const COINS_NEW: u32 = G + 0x2bb;
/// Coins the coin counter has still to count.
const COINS_OUT: u32 = G + 0x38f;

/// Registers from the game's copies.
fn out(c: &mut Ctx, list: &[(u32, u32)]) {
    for &(register, from) in list {
        let v = c.rw(G + from);
        c.ww(register, v);
    }
}

fn vertical_blank(c: &mut Ctx) {
    out(c, &[(0x80_4108, 0x2e), (0x80_4102, 0x28)]);
    // Two other maps can be shown in place of layers 2 and 3's; the copies are late by one frame then.
    let (other, was_other) = (c.rb(G + 0x352), c.rb(G + 0x353));
    if (other != 0) != (was_other != 0) {
        for (to, from) in [(0x60, 0x36), (0x64, 0x3a)] {
            let v = c.rw(G + from).wrapping_sub(0x40);
            c.ww(G + to, v);
        }
        for (to, top, from) in [(0x62, 0x300u16, 0x38), (0x66, 0x700, 0x3c)] {
            let v = top.wrapping_sub(c.rw(G + from));
            c.ww(G + to, v);
        }
    }
    if other != 0 {
        c.ww(0x80_4104, 0x9180);
        c.ww(0x80_4106, 0x91c0);
    } else {
        out(c, &[(0x80_4104, 0x2a), (0x80_4106, 0x2c)]);
    }
    out(c, &[(0x80_4120, 0x70), (0x40_0008, 0x58), (0x40_000a, 0x5a)]);
    let flip = c.rb(FLIP_SCREEN) ^ c.rb(G + 0x2eb);
    c.wb(G + 0x95, flip);
    let video = (flip as u16) << 8 | c.rw(G + 0x48);
    c.ww(0x80_4122, video);
    let v = c.rw(G + 0x52) | if video & 0x8000 != 0 { 0x8e } else { 0x7d };
    c.ww(0x40_0002, v);
    out(c, &[(0x80_4166, 0x4e), (0x40_0004, 0x54), (0x40_0006, 0x56)]);
    let coins = c.rb(COIN_OUT) as u16;
    let v = coins & 3 | coins << 2 & 0x30 | c.rw(EEPROM_PINS) | c.rw(EEPROM_PINS + 2);
    if c.rb(G + 0x354) == 0 { c.ww(0x80_4040, v) }
    inputs(c);
    scroll_copies(c);
    out(c, &[(0x80_4170, 0x50)]);
    if was_other != 0 { c.ww(0x80_410a, 0x9240) } else { out(c, &[(0x80_410a, 0x30)]) }
    c.wb(G + 0x353, other);

    debug_show(c, 0x41);
    sound_out(c);
    coins_frame(c);
    if c.rb(G + 0x38e) != 0 {
        let v = c.rw(0x66_4000);
        if v & 1 == 0 { c.ww(0x66_4000, v | 1) }
    }
    if c.rb(G + 0x38d) != 0 {
        c.wb(G + 0x38d, 0);
        hud_upload(c);
    }
    let t = if c.rb(G + 0x38e) != 0 && c.rb(G - 0x7f80) != 0 { c.rb(G + 0x39b).wrapping_add(1) } else { 0 };
    c.wb(G + 0x39b, t);
    if t == 0x3c {
        c.call(0x8d9a);
        c.wb(G + 0x39b, 0);
    }
    let coins = c.rb(COINS_NEW);
    if coins != 0 {
        c.wb(COINS_NEW, coins - 1);
        sound_put(c, [0x40, 0x1000, 0]);
        if c.rb(DEMO) != 0 && c.rb(DEBUG + 1) == 0 && c.rb(G + 0x2df) == 0 && c.rb(G + 0xc62) == 0 {
            message_put(c, 0x1000, 0x40);
        }
    }
    switches(c);
    let v = c.rb(FRAME - 1).wrapping_add(1);
    c.wb(FRAME - 1, v);
    c.wb(G - 0x7df2, 0xff);
    c.wb(G + 0x2ee, 0);
    for task in (0..16).map(|i| TASKS + 0x20 * i) {
        if c.rb(task) != 1 { continue }
        let t = c.rb(task + 1).wrapping_sub(1);
        c.wb(task + 1, t);
        if t == 0 { c.wb(task, 4) }
    }
}

/// Sticks, buttons, coins and start, active high here.
fn inputs(c: &mut Ctx) {
    let v = c.rl(G + 0x7e) >> 8;
    c.wl(G + 0x7e, v);
    let dips = c.rw(0x80_4030);
    c.ww(G + 0x350, dips);
    let v = !c.rw(0x80_4020);
    let coins = v >> 12 & 3 | v >> 4 & 0x30 | (v & 2) << 5 | v & 4;
    c.wb(G + 0x7e, coins as u8);
    if c.rb(G + 0x345) != 0 { c.wb(G + 0x346, (coins >> 6 & 1) as u8) }
    for (now, last) in [(P1_INPUT, P1_INPUT_LAST), (P2_INPUT, P2_INPUT_LAST)] {
        let was = c.rw(now);
        c.ww(last, was);
    }
    let sticks = !c.rw(0x80_4000);
    c.wb(P2_INPUT + 1, (sticks >> 8) as u8);
    c.wb(P1_INPUT + 1, sticks as u8);
    let kicks = !c.rw(0x80_4010);
    c.wb(P1_INPUT, (kicks & 7) as u8);
    // One of player 2's is on the other port.
    c.wb(P2_INPUT, (kicks >> 4 & 3 | v >> 12 & 4) as u8);
}

/// What the test switches ask for.
fn switches(c: &mut Ctx) {
    let v = c.rb(G + 0x94);
    c.wb(G + 0x2e2, v >> 3 & 1);
    c.wb(G + 0x31c, v >> 7);
    if c.rb(G + 0x31b) != 0 { c.wb(DEBUG, v >> 7) }
    let step = c.rb(DEBUG) != 0 && v & 2 != 0;
    c.wb(G + 0x2ef, step as u8);
}

/// Last frame's scroll copies into the registers, and this frame's into the copies.
fn scroll_copies(c: &mut Ctx) {
    let fight = c.rb(CAMERA2);
    c.wb(IN_FIGHT, fight);
    for i in 0..6 {
        let v = c.rw(LAYERS + 2 * i);
        c.ww(LAYERS_LAST + 2 * i, v);
    }
    for (to, from) in [(0xff8, 0xff6), (0xff6, 0xff4)] {
        let v = c.rw(G + from);
        c.ww(G + to, v);
    }
    if fight != 0 { stage_scroll(c) } else { out(c, &[(0x80_4114, 0x64), (0x80_410c, 0x5c), (0x80_4110, 0x60), (0x80_4112, 0x62), (0x80_410e, 0x5e), (0x80_4116, 0x66)]) }

    for i in 0..3 {
        let x = c.rw(G + 0x32 + 4 * i).wrapping_sub(0x40);
        c.ww(LAYERS + 4 * i, x);
    }
    let flip = c.rb(G + 0x95) & 0x80 != 0;
    for (register, copy, from) in [(0x80_4118, 0x68, 0x3e), (0x80_411c, 0x6c, 0x42)] {
        out(c, &[(register, copy)]);
        let x = c.rw(G + from);
        c.ww(G + copy, if flip { (x ^ 0x1e0).wrapping_add(0x20) } else { x });
    }
    for (copy, top, from) in [(0x5e, 0x100u16, 0x34), (0x62, 0x300, 0x38), (0x66, 0x700, 0x3c), (0x70, 0x300, 0x46)] {
        let y = top.wrapping_sub(c.rw(G + from));
        c.ww(G + copy, y);
    }
    for (register, copy, from) in [(0x80_411a, 0x6a, 0x40), (0x80_411e, 0x6e, 0x44)] {
        out(c, &[(register, copy)]);
        let y = c.rw(G + from);
        c.ww(G + copy, if flip { y ^ 0x100 } else { y });
    }
}

/// Four stages change a scroll register at a raster line. With the screen turned round, what is
/// above the line comes second, so the two halves change places.
fn stage_scroll(c: &mut Ctx) {
    let stage = c.rw(SCROLL_STAGE);
    if c.rb(FLIP_SCREEN) == 0 {
        if stage != 12 { return scroll_out(c) }
        out(c, &[(0x80_410c, 0x5c), (0x80_4114, 0x64), (0x80_410e, 0x5e)]);
        c.ww(0x80_4112, 0x300);
        c.ww(0x80_4110, 0x17c);
        return out(c, &[(0x80_4116, 0x66)]);
    }
    let (x, y) = match stage {
        10 => (c.rw(G + 0x64), c.rw(G + 0x66)),
        13 => (c.rw(G + 0x64), c.rw(G + 0x66).wrapping_add(0x10)),
        15 => (c.rw(G + 0x60).wrapping_add(c.rw(G + 0xff8)), c.rw(G + 0x62)),
        _ => {
            scroll_out(c);
            if stage == 12 { c.ww(0x80_4166, 0x9ce) }
            return;
        }
    };
    c.ww(0x80_410c, x);
    out(c, &[(0x80_4110, 0x60), (0x80_4114, 0x64)]);
    c.ww(0x80_410e, y);
    out(c, &[(0x80_4112, 0x62), (0x80_4116, 0x66)]);
}

/// The raster interrupt: the other half of `stage_scroll`.
fn raster_scroll(c: &mut Ctx) {
    if c.rb(IN_FIGHT) == 0 || c.rw(0x80_4152).wrapping_add(3) >= 4 { return }
    let flip = c.rb(FLIP_SCREEN) != 0;
    match (c.rw(SCROLL_STAGE), flip) {
        (10, false) => out(c, &[(0x80_410c, 0x7a), (0x80_410e, 0x7c)]),
        (12, false) => {
            out(c, &[(0x80_4110, 0x76), (0x80_4112, 0x78)]);
            c.ww(0x80_4166, 0x9ce);
        }
        (13, false) => {
            out(c, &[(0x80_410c, 0x7a)]);
            let y = c.rw(G + 0x7c).wrapping_add(0x10);
            c.ww(0x80_410e, y);
        }
        (15, false) => {
            let x = c.rw(G + 0x76).wrapping_add(c.rw(G + 0xff8));
            c.ww(0x80_410c, x);
            out(c, &[(0x80_410e, 0x78)]);
        }
        (12, true) => {
            c.ww(0x80_4110, 0x17c);
            c.ww(0x80_4112, 0x300);
            c.ww(0x80_4166, 0x6ce);
        }
        (10 | 13 | 15, true) => out(c, &[(0x80_410c, 0x72), (0x80_410e, 0x74)]),
        _ => {}
    }
}

/// The coin switches. Each slot has 8 bytes: a coin is in it, coins towards a credit, frames the
/// coin counter is still on, coins for a credit, credits for that, frames left, the switch's last samples.
fn coins_frame(c: &mut Ctx) {
    const SLOTS: u32 = G + 0x2aa;
    if c.rb(G + 0x3b1) != 0 || c.rb(DEBUG + 1) != 0 { return }
    coin_history(c, SLOTS);
    coin_counter(c, SLOTS);
    coin_slot(c, SLOTS, false);
    coin_slot(c, SLOTS + 8, true);
    if c.rb(G + 0x2ba) != 3 { return }
    // The service switch: a credit for nothing.
    if c.rb(G + 0x3bf) != 0 && c.rb(G + 0x38e) == 0 { count(c, G + 0x3b6, 0x84f8) }
    if c.rb(G + 0x38e) != 0 { c.call(0x8d56) }
    one_credit(c, CREDITS);
    if c.rb(G + 0x349) != 0 && c.rb(G + 0x34a) != 0 { one_credit(c, G + 0x34b) }
    coin_heard(c);
}

fn one_credit(c: &mut Ctx, credits: u32) {
    let v = c.rb(credits).wrapping_add(1).min(9);
    c.wb(credits, v);
}
fn coin_heard(c: &mut Ctx) {
    let v = c.rb(COINS_NEW).wrapping_add(1);
    c.wb(COINS_NEW, v);
}
/// The operator's statistics.
fn count(c: &mut Ctx, n: u32, save: u32) {
    let v = c.rl(n).wrapping_add(1);
    c.wl(n, v);
    c.call(save);
}

/// Moves the coin counter in the cabinet once for each coin.
fn coin_counter(c: &mut Ctx, slot: u32) {
    let t = c.rb(slot + 3);
    if t != 0 {
        c.wb(slot + 3, t - 1);
        if t == 0x10 {
            let v = c.rb(COIN_OUT) & 0xfe;
            c.wb(COIN_OUT, v);
        }
    } else {
        let n = c.rb(COINS_OUT);
        if n == 0 { return }
        c.wb(COINS_OUT, n - 1);
        let v = c.rb(COIN_OUT) | 1;
        c.wb(COIN_OUT, v);
        c.wb(slot + 3, 0x1e);
    }
}

/// A coin is one if the switch closes for two frames, and opens for two within 120.
fn coin_slot(c: &mut Ctx, slot: u32, second: bool) {
    c.set_a(6, wide(slot));
    let samples = c.rb(slot + 7);
    if c.rb(slot) == 0 {
        if samples == 3 {
            c.wb(slot, 1);
            c.wb(slot + 6, 0x78);
        }
        return;
    }
    if samples != 0xc {
        let t = c.rb(slot + 6).wrapping_sub(1);
        c.wb(slot + 6, t);
        if t == 0 { c.wb(slot, 0) }
        return;
    }
    let v = c.rw(G + 0x300).wrapping_add(1);
    c.ww(G + 0x300, v);
    coin_heard(c);
    let v = c.rb(COINS_OUT).wrapping_add(1);
    c.wb(COINS_OUT, v);
    let n = c.rb(slot + 2).wrapping_add(1);
    c.wb(slot + 2, n);
    if c.rb(G + 0x2e0) != 0 || n as i8 >= c.rb(slot + 4) as i8 {
        let own = second && c.rb(G + 0x349) != 0 && c.rb(G + 0x34a) != 0;
        let credits = if own { G + 0x34b } else { CREDITS };
        let (had, more) = (c.rb(credits), c.rb(slot + 5));
        let sum = bcd_add(had, more).unwrap_or(had);
        c.wb(credits, sum.min(0x18));
        c.wb(slot + 2, 0);
    }
    c.wb(slot, 0);
    if c.rb(G + 0x3bf) != 0 && c.rb(G + 0x38e) == 0 { count(c, G + 0x3b2, 0x84da) }
    if c.rb(G + 0x38e) != 0 { c.call(0x8cce) }
}

/// Two decimal digits; none if the sum has three.
fn bcd_add(a: u8, b: u8) -> Option<u8> {
    let low = (a & 0xf) + (b & 0xf);
    let sum = a as u16 + b as u16 + if low > 9 { 6 } else { 0 };
    if sum > 0x99 { None } else { Some(sum as u8) }
}
