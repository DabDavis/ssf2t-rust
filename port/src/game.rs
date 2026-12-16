//! The game as one thing to run: the rewrites, and the original's code for the rest.
use crate::{all, vars::G, Ctx, Entry};
use m68k::{Cpu, Fault};
use ssf2t::board::Board;

pub struct Game {
    pub c: Cpu,
    pub b: Board,
    /// Run the rewrites; if not, only the original's code.
    pub rewrites: bool,
    /// Rewrites run so far, and instructions of the original.
    pub ran: (u64, u64),
    /// The entry for each even address + 1.
    at: Vec<u16>,
    entries: Vec<&'static Entry>,
}

impl Game {
    pub fn new(mut b: Board) -> Game {
        let mut c = Cpu::new();
        c.reset(&mut b);
        let entries: Vec<_> = all().collect();
        let mut at = vec![0; 0x20_0000];
        for (i, e) in entries.iter().enumerate() { at[e.at as usize / 2] = i as u16 + 1 }
        Game { c, b, rewrites: true, ran: (0, 0), at, entries }
    }

    /// One interrupt, instruction, or rewrite. A rewrite takes no time and cannot be interrupted.
    pub fn step(&mut self) -> Result<(), Fault> {
        self.b.step(&mut self.c)?;
        self.ran.1 += 1;
        while self.rewrites {
            let i = self.at.get(self.c.pc as usize / 2).copied().unwrap_or(0);
            // Before the game has set up a5, its functions are not called for the game.
            if i == 0 || self.c.a[5] & 0xff_ffff != G { break }
            let mut x = Ctx { c: &mut self.c, b: &mut self.b, lost: false };
            let sp = x.c.a[7];
            (self.entries[i as usize - 1].run)(&mut x);
            assert!(!x.lost, "{}: a function it called did not return", self.entries[i as usize - 1].name);
            let ret = x.rl(sp);
            self.c.pc = ret;
            self.c.a[7] = sp.wrapping_add(4);
            self.ran.0 += 1;
        }
        Ok(())
    }
}
