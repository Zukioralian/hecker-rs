use crate::config::themed;
use std::io::Write;

// ---------- cell buffer with diff rendering ----------
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Cell { pub(crate) ch: char, pub(crate) fg: u8, pub(crate) bg: u8 }
pub(crate) const BLANK: Cell = Cell { ch: ' ', fg: 250, bg: 0 };

pub(crate) struct Screen {
    pub(crate) w: usize, pub(crate) h: usize,
    pub(crate) cur: Vec<Cell>, pub(crate) prev: Vec<Cell>,
}
impl Screen {
    pub(crate) fn new(w: usize, h: usize) -> Self {
        Screen { w, h, cur: vec![BLANK; w * h], prev: vec![Cell { ch: '\0', fg: 0, bg: 1 }; w * h] }
    }
    pub(crate) fn clear(&mut self) { self.cur.iter_mut().for_each(|c| *c = BLANK); }
    pub(crate) fn put(&mut self, x: usize, y: usize, ch: char, fg: u8) {
        if x < self.w && y < self.h { self.cur[y * self.w + x] = Cell { ch, fg, bg: 0 }; }
    }
    pub(crate) fn put_bg(&mut self, x: usize, y: usize, ch: char, fg: u8, bg: u8) {
        if x < self.w && y < self.h { self.cur[y * self.w + x] = Cell { ch, fg, bg }; }
    }
    pub(crate) fn text(&mut self, mut x: usize, y: usize, s: &str, fg: u8, max_x: usize) {
        for ch in s.chars() {
            if x >= max_x { break; }
            self.put(x, y, ch, fg);
            x += 1;
        }
    }
    pub(crate) fn flush(&mut self, out: &mut impl Write) {
        let mut buf = String::with_capacity(self.w * self.h / 2);
        let mut pen: Option<(u8, u8)> = None;
        let mut cursor: Option<(usize, usize)> = None;
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                if self.cur[i] == self.prev[i] { continue; }
                if cursor != Some((x, y)) {
                    buf.push_str(&format!("\x1b[{};{}H", y + 1, x + 1));
                }
                if pen != Some((self.cur[i].fg, self.cur[i].bg)) {
                    buf.push_str(&format!("\x1b[38;5;{};48;5;{}m",
                        themed(self.cur[i].fg), self.cur[i].bg));
                    pen = Some((self.cur[i].fg, self.cur[i].bg));
                }
                buf.push(self.cur[i].ch);
                cursor = Some((x + 1, y));
            }
        }
        let _ = out.write_all(buf.as_bytes());
        let _ = out.flush();
        self.prev.copy_from_slice(&self.cur);
    }
}

