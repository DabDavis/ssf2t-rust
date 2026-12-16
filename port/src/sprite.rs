//! From objects to the hardware's object list: pictures are made of tiles, and the list is
//! written from its end down, what is in front first.
use super::{input::{debug_meter, obj_bank_swap}, hud::hud_upload, object::{obj_list_end, screen_xy, tile_layout}, vars::{obj::*, *}, *};

const JUNK: u32 = D0 | D1 | D2 | D3 | D4 | D5 | D6 | A1 | A2 | A3 | A4 | A6;

entries! {
    0x0c66ca => draw_frame(JUNK | D7 | A0) |c| draw_frame(c, Scene::All, false, true);
    0x0c66f6 => draw_frame_no_fighters(JUNK | D7 | A0) |c| draw_frame(c, Scene::NoFighters, false, true);
    0x0c6722 => redraw_frame_no_fighters(JUNK | D7 | A0) |c| { redraw_start(c); draw_frame(c, Scene::NoFighters, true, false) };
    0x0c680e => redraw_frame(JUNK | D7 | A0) |c| draw_frame(c, Scene::All, true, false);
    0x0c682a => redraw_frame_turbo(JUNK | D7 | A0) |c| { redraw_start(c); draw_frame(c, Scene::All, true, false) };
    0x0c6916 => draw_frame_few(JUNK | D7 | A0) |c| draw_frame(c, Scene::Few, false, true);
    0x0c6942 => redraw_frame_few(JUNK | D7 | A0) |c| { redraw_start(c); draw_frame(c, Scene::Few, true, false) };
    0x0c69c2 => draw_frame_text(JUNK | D7 | A0) |c| draw_frame(c, Scene::Text, false, false);
    0x0c6a52 => draw_all(JUNK) |c| with(c, |c, o| draw_scene(c, o, Scene::All));
    0x0c6a7c => draw_no_fighters(JUNK) |c| with(c, |c, o| draw_scene(c, o, Scene::NoFighters));
    0x0c6aa8 => draw_few(JUNK) |c| with(c, |c, o| draw_scene(c, o, Scene::Few));
    0x0c6ac2 => draw_fighters(JUNK) |c| with(c, draw_fighters);
    0x0c6b24 => draw_fighter(JUNK) |c| with(c, |c, o| { let f = c.a(1); draw_fighter(c, o, f) });
    0x0c6b3c => draw_15a2(JUNK) |c| with(c, |c, o| { draw_if_shown(c, o, G + 0x15a2); draw_if_shown(c, o, G + 0x16a2) });
    0x0c6b66 => draw_list_4(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[0]));
    0x0c6b8e => draw_list_4_2(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[1]));
    0x0c6bb6 => draw_shadow_1(JUNK) |c| with(c, |c, o| draw_if_shown(c, o, SHADOW1));
    0x0c6bcc => draw_shadow_2(JUNK) |c| with(c, |c, o| draw_if_shown(c, o, SHADOW2));
    0x0c6be0 => draw_list_8_0(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[5]));
    0x0c6c08 => draw_list_8_2(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[6]));
    0x0c6c30 => draw_list_8_4(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[7]));
    0x0c6c58 => draw_list_8_6(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[8]));
    0x0c6c80 => draw_list_8_8(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[9]));
    0x0c6ca8 => draw_list_8_a(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[10]));
    0x0c6cd0 => draw_list_8_c(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[11]));
    0x0c6cf8 => draw_list_8_e(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[12]));
    0x0c6d20 => draw_list_6_0(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[2]));
    0x0c6d48 => draw_list_6_2(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[3]));
    0x0c6d70 => draw_list_6_4(JUNK) |c| with(c, |c, o| draw_list(c, o, &LISTS[4]));
    0x0c6d98 => draw_overlay(JUNK & !A1) |c| with(c, |c, o| { let f = c.a(1); draw_overlay(c, o, f) });
    0x0c6e6a => draw_object(JUNK & !A1) |c| with(c, |c, o| { let a = c.a(1); draw_object(c, o, a) });
    0x0c7b00 => part_palette(0) |c| { let (o, v) = (c.a(1), c.dw(4)); let v = part_palette(c, o, v); c.set_dw(4, v) };
    0x0c7cee => draw_text(JUNK) |c| with(c, draw_text);
}

/// The lists of visible objects, by kind (4, 6, 8) and `LIST`: where the length and the pointer
/// to the end are, and the copies of both that a frame drawn again starts from.
struct List {
    count: u32,
    count_kept: u32,
    end: u32,
    end_kept: u32,
}
const fn list(count: u32, count_kept: u32, end: u32, end_kept: u32) -> List {
    List { count: G + count, count_kept: G + count_kept, end: G + end, end_kept: G + end_kept }
}
const LISTS: [List; 13] = [
    list(0x1546, 0x1555, 0x156a, 0x156e),
    list(0x1547, 0x1556, 0x156c, 0x1570),
    list(0x1549, 0x155f, 0x1574, 0x157a),
    list(0x154a, 0x1560, 0x1576, 0x157c),
    list(0x154b, 0x1561, 0x1578, 0x157e),
    list(0x154d, 0x1557, 0x1582, 0x1592),
    list(0x154e, 0x1558, 0x1584, 0x1594),
    list(0x154f, 0x1559, 0x1586, 0x1596),
    list(0x1550, 0x155a, 0x1588, 0x1598),
    list(0x1551, 0x155b, 0x158a, 0x159a),
    list(0x1552, 0x155c, 0x158c, 0x159c),
    list(0x1553, 0x155d, 0x158e, 0x159e),
    list(0x1554, 0x155e, 0x1590, 0x15a0),
];

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    All,
    NoFighters,
    Few,
    Text,
}

/// The place for the next entry of the hardware's list, and how many are free.
struct Out {
    at: u32,
    free: u16,
}

impl Out {
    /// False when the list is full.
    fn put(&mut self, c: &mut Ctx, x: u16, y: u16, tile: u16, attr: u16) -> bool {
        for (i, v) in [x, y, tile, attr].into_iter().enumerate() { c.ww(self.at + 2 * i as u32, v) }
        self.at = self.at.wrapping_sub(8);
        self.free = self.free.wrapping_sub(1);
        self.free != 0
    }
}

/// For the entries: the original keeps `Out` in a0 and d7.
fn with(c: &mut Ctx, f: impl FnOnce(&mut Ctx, &mut Out)) {
    let mut o = Out { at: c.a(0), free: c.dw(7) };
    f(c, &mut o);
    c.set_a(0, o.at);
    c.set_dw(7, o.free);
}

/// With turbo, a frame that came too late for its vertical blank is shown before the next is drawn.
fn redraw_start(c: &mut Ctx) {
    c.wb(REDRAW, 0);
    if c.rb(SPEED_SKIP) != 0 && c.rw(OBJ_BANK_OUT) == c.rw(OBJ_BANK) { show_bank(c) }
}

/// Switches the object bank at once.
fn show_bank(c: &mut Ctx) {
    let bank = c.rw(OBJ_BANK);
    c.ww(0x80_40e0, bank);
    c.ww(OBJ_BANK_OUT, bank);
    c.wb(OBJ_BANK_READY, 0);
    hud_upload(c);
}

/// Writes the object list. `again`: the same objects as last time.
fn draw_frame(c: &mut Ctx, scene: Scene, again: bool, meter: bool) {
    c.wb(DRAWING, 0xff);
    c.wb(DRAW_IN_TIME, 1);
    if meter { debug_meter(c, 5); }
    if again {
        for l in if scene == Scene::Few { &LISTS[5..9] } else { &LISTS[..] } {
            let n = c.rb(l.count_kept);
            c.wb(l.count, n);
            let end = c.rw(l.end_kept);
            c.ww(l.end, end);
        }
    }
    let mut o = Out { at: HUD_LIST - 8, free: 0x1f4 };
    c.ww(TILES_LEFT, 0x2c0);
    draw_scene(c, &mut o, scene);
    obj_list_end(c, o.at, o.free);
    if c.rb(SPEED_SKIP) != 0 {
        let bank = c.rw(OBJ_BANK);
        c.ww(OBJ_BANK_OUT, bank);
        if c.rb(DRAW_IN_TIME) == 0 {
            obj_bank_swap(c);
            return show_bank(c);
        }
    }
    c.wb(DRAW_IN_TIME, 0);
    obj_bank_swap(c);
}

fn draw_scene(c: &mut Ctx, o: &mut Out, scene: Scene) {
    if scene == Scene::Text { return draw_text(c, o) }
    c.ww(Y_MASK, 0x3ff);
    draw_list(c, o, &LISTS[6]);
    draw_list(c, o, &LISTS[5]);
    if scene != Scene::Few {
        draw_list(c, o, &LISTS[0]);
        if scene == Scene::All {
            draw_fighters(c, o);
            draw_if_shown(c, o, G + 0x15a2);
            draw_if_shown(c, o, G + 0x16a2);
        }
        draw_list(c, o, &LISTS[3]);
    }
    draw_list(c, o, &LISTS[7]);
    if scene != Scene::Few { draw_list(c, o, &LISTS[2]) }
    draw_list(c, o, &LISTS[8]);
    match scene {
        Scene::Few => draw_text(c, o),
        Scene::NoFighters => {
            c.ww(Y_MASK, 0xff);
            draw_list(c, o, &LISTS[9]);
        }
        _ => {}
    }
}

/// The fighters, the one in front first, each with their shadow's and own lists around them.
fn draw_fighters(c: &mut Ctx, o: &mut Out) {
    let one = (P1, SHADOW1, &LISTS[9]);
    let two = (P2, SHADOW2, &LISTS[10]);
    let p2_front = c.rb(FRONT) != 0;
    let order = if p2_front { [two, one] } else { [one, two] };
    for (f, shadow, list) in order {
        draw_if_shown(c, o, shadow);
        draw_list(c, o, list);
        draw_overlay(c, o, f);
        draw_fighter(c, o, f);
    }
    for i in if p2_front { [12, 11] } else { [11, 12] } { draw_list(c, o, &LISTS[i]) }
}

fn draw_fighter(c: &mut Ctx, o: &mut Out, f: u32) {
    if c.rb(f) == 0 || c.rb(f + SHOWN) == 0 { return }
    let v = c.rb(f + 0x181);
    c.wb(f + SHAKES, v);
    draw_object(c, o, f);
}

fn draw_if_shown(c: &mut Ctx, o: &mut Out, a: u32) {
    if c.rb(a) != 0 && c.rb(a + SHOWN) != 0 { draw_object(c, o, a) }
}

/// Draws a list and empties it.
fn draw_list(c: &mut Ctx, o: &mut Out, l: &List) {
    let mut n = c.rb(l.count);
    c.wb(l.count_kept, n);
    let mut at = c.rw(l.end);
    c.ww(l.end_kept, at);
    if n == 0 { return }
    while n != 0 {
        let a = near(c.rw(near(at)));
        at = at.wrapping_add(2);
        draw_object(c, o, a);
        n -= 1;
    }
    c.wb(l.count, 0);
    c.ww(l.end, at);
}

/// A picture on its way to the list.
struct Picture {
    /// Tiles follow each other here: a tile number (and attributes, if `each`), or a command.
    tiles: u32,
    /// Where each tile goes: x, y pairs.
    layout: u32,
    /// How many more tiles there are after the next.
    more: u16,
    /// Each tile has attributes of its own.
    each: bool,
    attr: u16,
    /// The middle of the picture, from its corner.
    middle: (u16, u16),
    y_bits: u16,
}

/// Takes `n` from the frame's allowance of tiles.
fn take_tiles(c: &mut Ctx, n: u16) -> bool {
    let left = c.rw(TILES_LEFT);
    if left < n { return false }
    c.ww(TILES_LEFT, left - n);
    true
}

/// Colours of an object that has its palette number in `SPECIAL_PALETTE`.
fn own_palette(c: &mut Ctx, a: u32, attr: u16) -> u16 {
    attr & 0xffe0 | c.rw(a + PALETTE)
}

fn player_palette(c: &mut Ctx, a: u32) -> u16 {
    if c.rb(a + PLAYER2) != 0 { 0x10 } else { 1 }
}

/// Draws an object with the picture of its animation's frame. Pictures begin with the number of
/// tiles (bit 15: with attributes of their own), attributes, layout, 3FFF if a bit is to be
/// set in y, and the middle.
fn draw_object(c: &mut Ctx, o: &mut Out, a: u32) {
    let (x, y) = screen_xy(c, a);
    let frame = c.rl(a + ANIM);
    let pic = c.rl(frame + 4);
    let n = c.rw(pic);
    if n == 0 || !take_tiles(c, n & 0x7fff) || o.free == 0 { return }
    let each = n & 0x8000 != 0;
    let mut attr = c.rw(pic + 2);
    let mut more = (n & 0x7fff).wrapping_sub(1);
    if each {
        attr &= 0xe0;
    } else if attr & 0xff00 != 0 {
        more = 0; // one block of tiles
    }
    let number = c.rw(pic + 4);
    let layout = tile_layout(c, number);
    let mut at = pic + 6;
    let y_bits = if c.rw(at) == 0x3fff {
        at += 2;
        0x2000
    } else {
        0
    };
    let mut middle = (c.rw(at), c.rw(at + 2));
    let flips = c.rb(frame + 0x13) as u16 & 3;
    if flips != 0 {
        attr ^= flips << 5;
        middle.1 = middle.1.wrapping_add(c.rb(frame + 0x14) as u16);
    }
    middle.0 = middle.0.wrapping_sub(c.rw(a + SHIFT_X));
    let fighter = c.rb(a + KIND) == 0;
    if each {
        if !fighter && c.rb(a + SPECIAL) as i8 > 0 { attr = own_palette(c, a, attr) }
    } else if fighter {
        let palette = match attr & 0x1f {
            v @ (9 | 0xf) => v,
            0x11 => 6,
            _ => player_palette(c, a),
        };
        attr = attr & 0xffe0 | palette;
    }
    draw_picture(c, o, a, (x, y), Picture { tiles: at + 4, layout, more, each, attr, middle, y_bits });
}

/// A second picture over a fighter, with its own place and the fighter's colours.
fn draw_overlay(c: &mut Ctx, o: &mut Out, f: u32) {
    for flag in [0, SHOWN, 0x1a2, 0x14c] { if c.rb(f + flag) == 0 { return } }
    let mut middle = (c.rw(f + 0x1a4).wrapping_neg(), c.rw(f + 0x1a6).wrapping_neg());
    let pic = c.rl(f + 0x1a8);
    let place = screen_xy(c, f);
    let frame = c.rl(f + ANIM);
    let n = c.rw(pic);
    if n & 0x7fff == 0 || !take_tiles(c, n & 0x7fff) || o.free == 0 { return }
    let mut attr = c.rw(pic + 2) & 0xffe0 | player_palette(c, f);
    let more = if attr & 0xff00 != 0 { 0 } else { (n & 0x7fff) - 1 };
    let number = c.rw(pic + 4);
    let layout = tile_layout(c, number);
    let flips = c.rb(frame + 0x13) as u16 & 3;
    if flips != 0 {
        attr ^= flips << 5;
        // draw_object takes the byte before this one.
        middle.1 = middle.1.wrapping_add(c.rb(frame + 0x15) as u16);
    }
    middle.0 = middle.0.wrapping_sub(c.rw(f + SHIFT_X));
    let under = c.rl(frame + 4);
    attr ^= (c.rw(under + 2) & 3) << 5;
    let each = n & 0x8000 != 0;
    if each { attr &= 0xffe0 }
    draw_picture(c, o, f, place, Picture { tiles: pic + 0xa, layout, more, each, attr, middle, y_bits: 0 });
}

/// Width and height in pixels of the block of tiles that an attribute word asks for.
fn block_size(attr: u16) -> (u16, u16) {
    ((attr >> 4 & 0xf0) + 0x10, (attr >> 8 & 0xf0) + 0x10)
}

/// Among the tile numbers: 0 skips a place, FFnn skips nn places, F200 x y moves the next tile,
/// and F000 size tile n is a block of tiles, after which n places are skipped.
fn draw_picture(c: &mut Ctx, o: &mut Out, a: u32, (x, y): (u16, u16), mut p: Picture) {
    let mut x_bits = c.rw(a + PRIORITY);
    if x_bits == 0 { x_bits = c.rw(OBJ_PRIORITY) }
    let special = c.rb(a + SPECIAL) as i8;
    if !p.each && special > 0 { p.attr = own_palette(c, a, p.attr) }
    p.attr ^= (c.rb(a + FLIP) as u16 & 3) << 5;
    let (flip_x, flip_y) = (p.attr & 0x20 != 0, p.attr & 0x40 != 0);
    let x = if flip_x { x.wrapping_add(p.middle.0) } else { x.wrapping_sub(p.middle.0) };
    let y = if flip_y { y.wrapping_sub(p.middle.1) } else { y.wrapping_add(p.middle.1) };
    if special < 0 && !flip_x && !flip_y { return draw_turned(c, o, a, (x, y), p, x_bits) }
    let y_mask = c.rw(Y_MASK);
    let size = if p.each { (0x10, 0x10) } else { block_size(p.attr) };
    let mut by = (0u16, 0u16);
    loop {
        let mut tile = c.rw(p.tiles);
        match tile {
            0 => {
                p.tiles += if p.each { 4 } else { 2 };
                p.layout = p.layout.wrapping_add(4);
                continue;
            }
            0xf200 => {
                by = (c.rw(p.tiles + 2), c.rw(p.tiles + 4));
                p.tiles += 6;
                continue;
            }
            0xff00.. => {
                p.tiles += 2;
                p.layout = p.layout.wrapping_add((tile as u32 & 0xff) * 4);
                continue;
            }
            _ => {}
        }
        let block = tile == 0xf000;
        let (attr, size) = if block {
            let v = c.rw(p.tiles + 2);
            let attr = p.attr & 0xff | v;
            p.tiles += 4;
            tile = c.rw(p.tiles);
            p.more = p.more.wrapping_sub(c.rb(0xc_7bee + (v >> 8) as u32) as u16);
            (attr, block_size(attr))
        } else {
            (p.attr, size)
        };
        p.tiles += 2;
        let (tx, ty) = (c.rw(p.layout), c.rw(p.layout + 2));
        p.layout = p.layout.wrapping_add(4);
        let (tx, ty) = (tx.wrapping_add(by.0), ty.wrapping_add(by.1));
        by = (0, 0);
        let tx = x.wrapping_add(if flip_x { 0u16.wrapping_sub(tx).wrapping_sub(size.0) } else { tx });
        let ty = y.wrapping_add(if flip_y { 0u16.wrapping_sub(ty).wrapping_sub(size.1) } else { ty });
        let attr = if p.each {
            let own = c.rw(p.tiles);
            p.tiles += 2;
            tile_attr(c, a, &mut p.attr, attr, own, block)
        } else {
            attr
        };
        if block {
            let skip = (c.rw(p.tiles) << 2) as i16;
            p.tiles += 2;
            p.layout = p.layout.wrapping_add(skip as u32);
        }
        if !o.put(c, tx & 0x3ff | x_bits, ty & y_mask | p.y_bits, tile, attr) { return }
        p.more = p.more.wrapping_sub(1);
        if p.more == 0xffff { return }
    }
}

/// A tile's own attributes `own` with those of the picture. An object of type 8F has its palette in all of them.
fn tile_attr(c: &mut Ctx, a: u32, all: &mut u16, mut attr: u16, mut own: u16, block: bool) -> u16 {
    if c.rb(a + KIND) == 0 { own = part_palette(c, a, own) }
    if c.rb(a + TYPE) == 0x8f {
        attr &= 0xffe0;
        if !block { *all = attr }
        own = own_palette(c, a, own);
    }
    own ^ attr
}

/// The palette for a tile that has its own: most are the player's, but some characters have parts in fixed colours.
fn part_palette(c: &mut Ctx, f: u32, attr: u16) -> u16 {
    let (rest, v) = (attr & 0xffe0, attr & 0x1f);
    let player2 = c.rb(f + PLAYER2) != 0;
    let who = c.rb(f + CHARACTER);
    rest | match who {
        3 | 6 if v == 0xe => if player2 { 0x11 } else { 2 },
        8 => if player2 { v } else { v.wrapping_sub(0xf) },
        4 if v == 0xf || v == 0xe => v,
        0xe if v & 0xf == 0xf => v,
        _ => player_palette(c, f),
    }
}

/// Draws a picture turned and at another size; the tiles themselves stay upright.
fn draw_turned(c: &mut Ctx, o: &mut Out, a: u32, (x, y): (u16, u16), mut p: Picture, x_bits: u16) {
    let angle = c.rb(a + ANGLE) as u32;
    let m: [i16; 4] = std::array::from_fn(|i| c.rw(0xc_82a4 + 8 * angle + 2 * i as u32) as i16);
    loop {
        let tile = c.rw(p.tiles);
        p.tiles += 2;
        if tile == 0 {
            if p.each { p.tiles += 2 }
            p.layout = p.layout.wrapping_add(4);
            continue;
        }
        let zoom = c.rw(a + PALETTE) as i16 as i32;
        // The tile's middle.
        let [px, py] = [0, 2].map(|i| {
            let v = c.rw(p.layout + i);
            let more = (v.wrapping_add(8) as i16 as i32 * zoom) as i16 >> 4;
            (more as u16).wrapping_add(v).wrapping_add(8) as i16
        });
        p.layout = p.layout.wrapping_add(4);
        let part = |v: i16, m: i16| (v as i32 * m as i32 >> 8) as u16;
        let mut tx = x.wrapping_add(part(px, m[0])).wrapping_add(part(py, m[2])).wrapping_sub(8);
        let mut ty = y.wrapping_add(part(px, m[1])).wrapping_add(part(py, m[3])).wrapping_sub(8);
        let mut attr = p.attr;
        if p.each {
            attr ^= c.rw(p.tiles);
            p.tiles += 2;
        } else {
            if tx >= 0x200 { tx = 0 }
            if ty >= 0x200 { ty = 0 }
        }
        if !o.put(c, tx | x_bits, ty | p.y_bits, tile, attr) { return }
        p.more = p.more.wrapping_sub(1);
        if p.more == 0xffff { return }
    }
}

/// Move inputs in the text: x, y and tile of the four parts, their attributes, and the width.
type Arrow = ([(u16, u16, u16); 4], u16, u16);
const fn arrow(x: i16, y: i16, tiles: [u16; 4], attr: u16, width: u16) -> Arrow {
    let (x, y) = (x as u16, y as u16);
    let (x2, y2) = (x.wrapping_add(16), y.wrapping_add(16));
    ([(x, y, tiles[0]), (x, y2, tiles[1]), (x2, y, tiles[2]), (x2, y2, tiles[3])], attr, width)
}
const ARROWS: [Arrow; 8] = [
    arrow(0, -8, [0x9a8, 0x9b8, 0x9af, 0x9bf], 0xe, 0x1c),
    arrow(-4, -8, [0x908, 0x918, 0x928, 0x93f], 0xe, 0x18),
    arrow(-4, -12, [0xa30, 0xa40, 0xaee, 0xafe], 0xe, 0x1c),
    arrow(-4, -8, [0x918, 0x908, 0x93f, 0x928], 0x4e, 0x18),
    arrow(0, -8, [0x9b8, 0x9a8, 0x9bf, 0x9af], 0x4e, 0x1c),
    arrow(-2, -8, [0x93f, 0x928, 0x918, 0x908], 0x6e, 0x14),
    arrow(0, -12, [0xaee, 0xafe, 0xa30, 0xa40], 0x2e, 0x1c),
    arrow(0, -8, [0x928, 0x93f, 0x908, 0x918], 0x2e, 0x18),
];

/// Text made of objects: lines of x, y, characters. 80 up are tiles, below 7C small characters;
/// 7C begins a new line, 7E n is an arrow, 7F the end.
fn draw_text(c: &mut Ctx, o: &mut Out) {
    if c.rb(TEXT) == 0 { return }
    let mut at = c.rl(TEXT + ANIM);
    let mut next = |c: &mut Ctx| {
        at += 2;
        c.rw(at - 2)
    };
    let step = |c: &mut Ctx, by: u16| {
        let x = c.rw(TEXT + X).wrapping_add(by);
        c.ww(TEXT + X, x);
    };
    loop {
        let x = next(c).wrapping_add(0x40) | c.rw(OBJ_PRIORITY);
        c.ww(TEXT + X, x);
        let y = (next(c) ^ 0xff).wrapping_add(1);
        c.ww(TEXT + Y, y);
        loop {
            let v = next(c);
            if v == 0x7c { break }
            if v == 0x7f { return }
            if v == 0x7e {
                if !take_tiles(c, 4) { return }
                o.free = o.free.wrapping_sub(4);
                if o.free & 0x8000 != 0 { return o.free = 0 }
                let free = o.free;
                let (parts, attr, width) = ARROWS[next(c) as usize];
                let x = c.rw(TEXT + X);
                for (dx, dy, tile) in parts { o.put(c, x.wrapping_add(dx), y.wrapping_add(dy), tile, attr); }
                o.free = free;
                step(c, width);
                continue;
            }
            if !take_tiles(c, 1) || o.free == 0 { return }
            let (tile, width) = if v >= 0x80 { (v, 0xc) } else { (c.code_w(0xc_7d9a + v as u32), 0xa) };
            let x = c.rw(TEXT + X);
            o.put(c, x, y, tile, 0xd);
            step(c, width);
        }
    }
}
