//! The game as one thing to run: the rewrites, and the original's code for the rest.
use crate::Ctx;
use m68k::{Cpu, Fault};
use ssf2t::board::Board;

pub struct Game {
    pub c: Cpu,
    pub b: Board,
    /// Run the rewrites; if not, only the original's code.
    pub rewrites: bool,
    /// Rewrites run so far, and instructions of the original (without what either calls from within a rewrite).
    pub ran: (u64, u64),
}

impl Game {
    pub fn new(mut b: Board) -> Game {
        let mut c = Cpu::new();
        c.reset(&mut b);
        Game { c, b, rewrites: true, ran: (0, 0) }
    }

    /// One interrupt, instruction, or rewrite. A rewrite takes no time and cannot be interrupted.
    pub fn step(&mut self) -> Result<(), Fault> {
        self.b.step(&mut self.c)?;
        self.ran.1 += 1;
        if self.rewrites {
            let pc = self.c.pc;
            let mut x = Ctx { c: &mut self.c, b: &mut self.b, lost: false, deep: true };
            self.ran.0 += x.enter();
            assert!(!x.lost, "{pc:06X}: a function called from a rewrite did not return");
        }
        Ok(())
    }
}
