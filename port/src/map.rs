//! Pictures in the scroll layers' maps.
//! The entries that look up cells leave the row's offset in d2: some callers then set only its low byte.
use super::{object::{anim_set, far_from_layer3}, vars::{obj::*, *}, *};

entries! {
    0x0055bc => layer1_tiles(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| map_tiles(c, 2, false);
    0x0055ea => layer1_cells(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| map_tiles(c, 2, true);
    0x00561e => layer2_tiles(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| map_tiles(c, 0, false);
    0x00564c => layer2_cells(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| map_tiles(c, 0, true);
    0x005680 => layer3_tiles(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| map_tiles(c, 4, false);
    0x0056ae => layer3_cells(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| map_tiles(c, 4, true);
    0x005410 => layer1_cell_of(D0 | D1) |c| { let o = c.a(6); let y = c.rw(o + Y); let a = cell_of(c, o, 2); c.set_a(0, a); c.set_dw(2, (!y & 0xf8) >> 1) };
    0x005418 => layer1_cell(D0 | D1) |c| { let y = c.dw(1); let a = layer1_cell(c.dw(0), y); c.set_a(0, a); c.set_dw(2, (!y & 0xf8) >> 1) };
    0x00543c => layer2_cell_of(D0 | D1) |c| { let o = c.a(6); let y = c.rw(o + Y); let a = cell_of(c, o, 0); c.set_a(0, a); c.set_dw(2, (!y & 0xf0) >> 2) };
    0x005444 => layer2_cell(D0 | D1) |c| { let y = c.dw(1); let a = layer2_cell(c.dw(0), y); c.set_a(0, a); c.set_dw(2, (!y & 0xf0) >> 2) };
    0x005468 => layer3_cell_of(D0 | D1) |c| { let o = c.a(6); let y = c.rw(o + Y); let a = cell_of(c, o, 4); c.set_a(0, a); c.set_dw(2, (!y & 0xe0) >> 3) };
    0x0054ba => far_from_layer2(ZF) |c| { let o = c.a(6); let v = far_from_layer2(c, o); c.set_d(1, v as u32); c.set_z(!v) };
    0x00551e => map_anim_set(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| {
        let (o, a) = (c.a(6), c.a(0));
        anim_set(c, o, a);
        let v = map_picture(c, o);
        c.set_z(v);
    };
    0x005530 => map_anim_step(D0 | D1 | D2 | D3 | D4 | A0 | A1 | A2 | ZF) |c| { let o = c.a(6); let v = map_anim_step(c, o); c.set_z(v) };
}

/// Map cells for a world position, y upwards: the layers' tiles are 8, 16 and 32 pixels.
fn layer1_cell(x: u16, y: u16) -> u32 {
    let down = !y;
    0x90_c000 + (((x & 0x1f8) << 4) + ((down & 0x100) << 5) + ((down & 0xf8) >> 1)) as u32
}
fn layer2_cell(x: u16, y: u16) -> u32 {
    let down = !y;
    0x90_4000 + (((x & 0x3f0) << 2) + ((down & 0x300) << 4) + ((down & 0xf0) >> 2)) as u32
}
fn cell_of(c: &mut Ctx, o: u32, layer: u8) -> u32 {
    let (x, y) = (c.rw(o + X), c.rw(o + Y));
    match layer {
        0 => layer2_cell(x, y),
        2 => layer1_cell(x, y),
        _ => super::input::layer3_cell(x, y),
    }
}

fn far_from_layer2(c: &mut Ctx, o: u32) -> bool {
    let x = c.rw(o + X).wrapping_sub(c.rw(CAMERA2 + X)).wrapping_add(0x80);
    let y = c.rw(o + Y).wrapping_sub(c.rw(CAMERA2 + Y)).wrapping_add(0x80);
    x > 0x280 || y > 0x200
}
fn far_from_layer1(c: &mut Ctx, o: u32) -> bool {
    let x = c.rw(o + X).wrapping_sub(c.rw(CAMERA1 + X)).wrapping_add(0x40);
    // Not the camera's y: the original has the object's register here in place of the variables'.
    let y = c.rw(o + Y).wrapping_sub(c.rw(o.wrapping_sub(0x71a8))).wrapping_add(0x80);
    x > 0x200 || y > 0x200
}

/// Like `anim_step`, for animations in the map: frames of 8 bytes. True if a new one was drawn.
fn map_anim_step(c: &mut Ctx, o: u32) -> bool {
    let t = c.rw(o + FRAME_TIME).wrapping_sub(1);
    c.ww(o + FRAME_TIME, t);
    if t != 0 { return false }
    let a = c.rl(o + ANIM);
    let last = c.rw(a + 2) & 0x8000 != 0;
    let next = if last { c.rl(a + 8) } else { a + 8 };
    anim_set(c, o, next);
    map_picture(c, o)
}

/// Writes the picture of an object's frame into the map of its layer; false if that is too far
/// off the screen. Pictures are columns, rows, whether there are attributes, and tiles by
/// columns; a negative tile leaves the cell as it is.
fn map_picture(c: &mut Ctx, o: u32) -> bool {
    let frame = c.rl(o + ANIM);
    let mut from = c.rl(frame + 4);
    let (columns, rows, attrs) = (c.rw(from), c.rw(from + 2), c.rw(from + 4) != 0);
    from += 6;
    let layer = c.rb(o + LAYER);
    if c.rb(o + LIST) == 0 && far_from(c, o, layer) { return false }
    put_tiles(c, o, layer, from, (columns, rows), attrs);
    true
}

/// The same for a picture the caller has: in a1, with its size in d3 and d4.
fn map_tiles(c: &mut Ctx, layer: u8, attrs: bool) {
    let (o, from, size) = (c.a(6), c.a(1), (c.dw(3), c.dw(4)));
    let far = far_from(c, o, layer);
    if !far { put_tiles(c, o, layer, from, size, attrs) }
    c.set_z(!far);
}

fn far_from(c: &mut Ctx, o: u32, layer: u8) -> bool {
    match layer {
        0 => far_from_layer2(c, o),
        2 => far_from_layer1(c, o),
        _ => far_from_layer3(c, o),
    }
}

fn put_tiles(c: &mut Ctx, o: u32, layer: u8, mut from: u32, (columns, rows): (u16, u16), attrs: bool) {
    let (first_tile, column) = match layer {
        0 => (0x2000, 0x40),
        2 => (0, 0x80),
        _ => (0x5600, 0x20),
    };
    let cell = cell_of(c, o, layer);
    for x in 0..columns as u32 {
        for y in 0..rows as u32 {
            let tile = c.rw(from);
            if tile & 0x8000 == 0 {
                let to = cell + column * x + 4 * y;
                c.ww(to, tile.wrapping_add(first_tile));
                if attrs {
                    let attr = c.rw(from + 2);
                    c.ww(to + 2, attr);
                }
            }
            from += if attrs { 4 } else { 2 };
        }
    }
}
