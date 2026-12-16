# Super Street Fighter II Turbo in Rust

The game code of the arcade Super Street Fighter II Turbo (CPS2, `ssf2xjr1`), rewritten in Rust function by function. Each
rewrite is checked against the original. What has not been rewritten yet runs as the original 68000 code, so the game is
playable all along. The emulator under it and the reverse-engineering tools are in
[sft2-decomp](https://github.com/DabDavis/sft2-decomp).

**No ROM data is included, and none may be committed.** You need your own copies of `ssf2xjr1` (Japan 940223) and `ssf2t`
(World 940223, its parent).

## Setup
Make the data files in a checkout of sft2-decomp next to this one (see its README: `tools/dump.lua`, `tools/gfx.py`, `tools/snd.py`; `tools/flow.py` for
fuzzing), then `ln -s ../ssf2t/build build` (or wherever it is). `build/` is ignored by git.

Cargo fetches the emulator's crates from GitHub. To work on both at once, put this into `.cargo/config.toml`:

    [patch."https://github.com/DabDavis/sft2-decomp"]
    m68k = { path = "../ssf2t/rust/m68k" }
    ssf2t = { path = "../ssf2t/rust/ssf2t" }

## Playing (play)
`cargo build --release -p play`, then `target/release/play [ROM_PREFIX] [GFX] [SOUND]` (default build/ssf2xjr1, build/gfx.bin
and build/sound.bin).
A window drawn with wgpu, 4:3 with sharp pixels. It runs the rewrites, and the original code for the
rest; F4 switches to the original code alone and back. The music and sounds come from
an emulated sound board; without the sound file the game is silent. Settings are kept in ROM_PREFIX.eeprom.

- Player 1: arrows, A S D punches, Z X C kicks, 1 start, 5 coin. Player 2: I J K L, T Y U, B N M, 2 and 6.
- Game controllers: the first two play P1 and P2. X Y R1 punches, A B R2 kicks, Start, Select for a coin.
- F2 test switch, F4 rewrites on or off, F5 sound off, 9 service coin, P pause, Tab fast, F11 full screen, Esc quit.
- On a 60 Hz display one game frame is run per picture, so the game is 0.6% fast (the board runs at 59.64 Hz).

## The rewrite (port)
Each file starts with a table that ties a rewrite to the address of the original. Memory keeps the original's layout, so
rewrites and originals can be mixed freely.

| File | What |
|---|---|
| input.rs | inputs, random numbers, coins, EEPROM pins, commands to the sound CPU |
| object.rs | animation, movement, boxes, places on the screen |
| sprite.rs | pictures to the hardware's object list; all that is drawn except the layers and the HUD |
| hud.rs | health bars, super meters, win marks |
| palette.rs | fades, map blocks |
| pool.rs | the objects: where they come from, and calling the function of each |
| fighter.rs | the fighters' turn in a frame, pushing apart, blocking, the computer's choices |
| moves.rs | standing, walking, crouching, jumping, blocking, whether a hit came, knocked out, the end of a round |
| hits.rs | who hits whom, damage, blocking, the kind of reaction, projectiles, the rising difficulty |
| hurt.rs | hit and thrown: staggering, flying, lying, getting up, dizzy |
| cpu.rs | the computer's fighter: the same states, and the scripts it follows |
| frame.rs | once a frame, in the vertical blank: registers, inputs, coins, waking tasks; the raster line |
| camera.rs | the three layers' cameras, layer 1's map drawn as it scrolls, every stage's leaning floor |
| map.rs | pictures in the scroll layers |
| sound.rs | commands for the sound CPU |
| game.rs | all of it as one thing to run |
| vars.rs | where the game keeps things |

## Checking
`target/release/natcheck build/ssf2xjr1 SECONDS [SEED...] [only=NAME,NAME] [swap [noise=HEX] | fuzz]`: a bot plays, and each time the game enters a
rewritten function both versions run from the same state. Registers, memory and hardware accesses must agree. A seed with "v"
after it is a two-player run; with "m" the bot makes special moves, throws and supers, not just random presses.

- `swap`: the rewrites take the originals' place, with noise in the registers the original leaves rubbish in, and every
  picture is compared with an untouched run's, and so is what goes to the sound chip. `noise` limits the noise to some registers, to find the one that matters.
- `fuzz`: each call is also tried with some of the memory it reads changed, and with invented pictures and texts, to get into
  branches that play does not reach. Values the game never has (a layer number that sends the original's jump table into
  nowhere) still give some differences, so these are printed but do not count as failures. `tools/fn.py -c` in sft2-decomp
  lists what is still not reached.

Passed 2026-12-16: 277 rewrites, no difference in play but for rubbish in a word of sound commands that nothing uses; 47,704 pictures and 1,106,455 writes to the
sound chip the same with the rewrites in place (100 s each of seeds 3, 6, 41m, 42vm, 43m, 46vm, 5v, 12v). The bot saw 5 of the 16 stages; `fuzz` runs the cameras and floors of all. If a picture differs, the memory that does is listed, with
the frame since which it has.

`target/release/soak build/ssf2xjr1 SECONDS [SEED]` runs the game on the rewrites as `play` does, next to the original
alone. They drift apart, as a rewrite takes no time; this is to find crashes. `SHOTS=N` writes every Nth picture of both to build/.

Good to know: the original is careless with registers, and some of that counts. Its sound commands have words in them that are
whatever was in d1 and d3, some shouts are picked by what starting an animation left in d0, and callers often load only the low byte of a register that a function left small. Where that was
found, the rewrite leaves the same value, with a comment.

Tables read relative to the program counter are encrypted with the code; the same table read through an address
register is not.

Some winning poses (0B14B6) are picked by a bit of a register of which only the lower half was set; the upper is 0 in the
original, so the rewrites clear it first.

In two places (031C08, 036CC8: portrait palettes) the original uses a whole register of which its callers set only the low byte, and
counts on the drawing code to have left the rest zero. The rewrites take the byte.

## License
MIT, see LICENSE. The game is Capcom's; this project is not affiliated with Capcom.
