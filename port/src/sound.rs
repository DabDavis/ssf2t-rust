//! Commands for the sound CPU.
use super::{object::off, vars::{obj::*, *}, *};

entries! {
    0x007a72 => sound_queue(D5 | A4) |c| { let v = [c.d(1), c.d(2), c.d(3)]; sound_queue(c, v) };
    0x007a84 => sound_queue_always(D5 | A4) |c| { let v = [c.d(1), c.d(2), c.d(3)]; sound_put(c, v) };
    0x007b90 => sound_hit(0) |c| sound_at(c, 0x119_0051);
    0x007ca0 => sound_at(0) |c| { let n = c.d(1); sound_at(c, n) };
    0x007cba => sound_voice(0) |c| { let n = c.dw(0); sound_voice(c, n) };
    0x007d12 => sound_plain(0) |c| { let n = c.d(1) & 0xffff_0000 | c.dw(0) as u32; sound_queue(c, [n, 0, 0]) };
    0x002ca6 => message_put(D2 | A4) |c| { let (a, b) = (c.dw(0), c.dw(1)); message_put(c, a, b) };
}

/// Puts a command of 12 bytes into the queue, unless the game is to be silent (attract mode).
pub fn sound_queue(c: &mut Ctx, command: [u32; 3]) {
    if c.rb(G + 0x2dd) == 0 && c.rb(G + 0x317) == 0 && c.rb(DEMO) != 0 { return }
    sound_put(c, command);
}
pub fn sound_put(c: &mut Ctx, command: [u32; 3]) {
    let at = c.rw(SOUND_HEAD);
    for (i, v) in command.into_iter().enumerate() { c.wl(off(SOUND_QUEUE, at) + 4 * i as u32, v) }
    c.ww(SOUND_HEAD, at.wrapping_add(0x10) & 0xff0);
}

/// A sound for object a6, heard from where it is on the screen. Its number has one for each
/// player: the low word is player 1's. (The third word of the command is what the caller has in d3.)
pub fn sound_at(c: &mut Ctx, n: u32) {
    let o = c.a(6);
    let n = if c.rb(o + PLAYER2) != 0 { n.rotate_left(16) } else { n };
    let x = c.rw(o + X).wrapping_sub(c.rw(CAMERA2 + X));
    let side = c.code_b(0x329eu32.wrapping_add(x as i16 as u32));
    let d3 = c.d(3);
    sound_queue(c, [n, (side as u32) << 8, d3]);
}

/// One of four sounds that follow each other in number, for player 1 from 46 hex, for player 2 from 102.
fn sound_voice(c: &mut Ctx, n: u16) {
    let f = c.a(6);
    let n = (n & 3) + 0x46 + if c.rb(f + PLAYER2) != 0 { 0xbc } else { 0 };
    let side = if c.rb(f + FLIP) != 0 { 0x3_0010 } else { 0x4_2010 };
    sound_queue(c, [c.d(1) & 0xffff_0000 | n as u32, side, 0x120]);
}

/// A message for the task that writes texts.
pub fn message_put(c: &mut Ctx, a: u16, b: u16) {
    let at = c.rw(G + 0x1e);
    c.ww(off(G + 0xaa, at), a);
    c.ww(off(G + 0xac, at), b);
    c.ww(G + 0x1e, at.wrapping_add(4) & 0xfc);
}
