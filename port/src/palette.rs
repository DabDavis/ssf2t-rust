//! Palettes in graphics RAM.
use super::*;

entries! {
    0x001344 => fade_row(D0 | D5 | D6) |c| {
        let (row, done, by, bit) = (c.a(0), c.a(1), c.dw(2), c.d(7) & 31);
        fade_row(c, row, done, by, bit);
        c.set_a(0, row + 0x20);
    };
    0x031c08 => portrait_palette(D0 | D2 | A1 | A2 | BYTE_D2 | BYTE_D3) |c| {
        let to = if c.d(1) as u8 != 0 { 0x90_0800 } else { 0x90_0a00 };
        let (colour, who) = (c.d(2) as u8, c.d(3) as u8);
        portrait_palette(c, to, 0x3_1c48, colour, who);
    };
    0x036cc8 => winner_palette(D0 | D2 | A1 | A2 | BYTE_D2 | BYTE_D3) |c| {
        let (colour, who) = (c.d(2) as u8, c.d(3) as u8);
        portrait_palette(c, 0x90_0020, 0x3_6cfe, colour, who);
    };
    0x00b92a => palette_row(D0 | D3) |c| {
        let (to, from) = (c.a(0), c.a(1));
        colours(c, to, from, 16);
        c.set_a(0, to + 0x20);
        c.set_a(1, from + 0x20);
    };
    0x0cd664 => map_blocks(D0 | D1 | A2) |c| {
        let (to, list, n) = (c.a(0), c.a(1), c.dw(0) as u32 + 1);
        map_blocks(c, to, list, n);
        c.set_a(0, to + 0x10 * n);
        c.set_a(1, list + 2 * n);
    };
}

/// One step of a fade: adds `by` (a brightness step, up or down) to a row of 16 colours. A row
/// at the end of its way is left alone and its bit in `done` set (dark) or cleared (bright).
fn fade_row(c: &mut Ctx, row: u32, done: u32, by: u16, bit: u32) {
    let up = by & 0x8000 == 0;
    let first = c.rw(row);
    if if up { first.wrapping_add(by) } else { first } & 0xf000 != 0 {
        for i in 0..16 {
            let v = c.rw(row + 2 * i).wrapping_add(by);
            c.ww(row + 2 * i, v);
        }
    } else {
        let v = c.rl(done);
        c.wl(done, if up { v & !(1 << bit) } else { v | 1 << bit });
    }
}

/// Writes `n` blocks of 4 x 4 map cells side by side; the list has their numbers in the table at 300000.
pub fn map_blocks(c: &mut Ctx, to: u32, list: u32, n: u32) {
    for i in 0..n {
        let from = 0x30_0000 + ((c.rw(list + 2 * i) as u32) << 6);
        for row in 0..4 {
            for col in 0..4 {
                let v = c.rl(from + 16 * row + 4 * col);
                c.wl(to + 0x10 * i + 0x80 * row + 4 * col, v);
            }
        }
    }
}

/// The 8 rows of a character's portrait in one of 10 colours (more: the hidden character's), from
/// the tables at `from`. The rows keep the brightness they have.
fn portrait_palette(c: &mut Ctx, to: u32, from: u32, colour: u8, who: u8) {
    let from = from + if colour < 10 { 0x80 * colour as u32 + 0x500 * who as u32 } else { 0x5000 };
    colours(c, to, from, 0x80);
}
/// Copies colours, but for the brightness.
fn colours(c: &mut Ctx, to: u32, from: u32, n: u32) {
    for i in 0..n {
        let v = c.rw(to + 2 * i) & 0xf000 | c.rw(from + 2 * i);
        c.ww(to + 2 * i, v);
    }
}
