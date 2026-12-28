use crate::config::og;
use crate::data::*;
use crate::layout::{separators, Rect};
use crate::rng::Rng;
use crate::screen::Screen;
use crate::system::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind { Apg, Atop, Bat, Bmon, Cmatrix, Code, Errno, Figlet, Hexdump, Htop,
            Jp2a, Logs, Man, Map, Mplayer, Pv, Speedometer, SshArt, Stat, Tree }

impl Kind {
    #[allow(dead_code)]
    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Apg => "apg", Kind::Atop => "atop", Kind::Bat => "bat",
            Kind::Bmon => "bmon", Kind::Cmatrix => "cmatrix", Kind::Code => "code",
            Kind::Errno => "errno", Kind::Figlet => "figlet", Kind::Hexdump => "hexdump",
            Kind::Htop => "htop", Kind::Jp2a => "jp2a", Kind::Logs => "logs",
            Kind::Man => "man", Kind::Map => "map", Kind::Mplayer => "mplayer",
            Kind::Pv => "pv", Kind::Speedometer => "speedometer",
            Kind::SshArt => "sshart", Kind::Stat => "stat", Kind::Tree => "tree",
        }
    }
    pub(crate) const ALL: [Kind; 20] = [Kind::Apg, Kind::Atop, Kind::Bat, Kind::Bmon, Kind::Cmatrix,
        Kind::Code, Kind::Errno, Kind::Figlet, Kind::Hexdump, Kind::Htop, Kind::Jp2a,
        Kind::Logs, Kind::Man, Kind::Map, Kind::Mplayer, Kind::Pv, Kind::Speedometer,
        Kind::SshArt, Kind::Stat, Kind::Tree];
}

pub(crate) struct Widget {
    pub(crate) rect: Rect,
    pub(crate) kind: Kind,
    pub(crate) lines: Vec<String>,
    pub(crate) drops: Vec<(usize, i32, usize)>, // matrix: x, head y, len
    pub(crate) hist: Vec<f32>,                  // graph
    pub(crate) prev_net: (u64, u64),            // rx, tx bytes
    pub(crate) prev_cpu: Vec<(u64, u64)>,       // per-core total,idle
    pub(crate) tick: u64,
}

impl Widget {
    pub(crate) fn new(rng: &mut Rng, rect: Rect, kind: Kind) -> Self {
        let mut w = Widget {
            rect, kind, lines: Vec::new(), drops: Vec::new(),
            hist: vec![0.5; 256], tick: 0, prev_net: (0, 0),
            prev_cpu: Vec::new(),
        };
        w.reset(rng);
        w
    }
    pub(crate) fn reset(&mut self, _rng: &mut Rng) {
        self.lines.clear();
        self.drops.clear();
    }
    pub(crate) fn inner(&self) -> Rect {
        // pane content; right/bottom column is the tmux separator
        Rect {
            x: self.rect.x, y: self.rect.y,
            w: self.rect.w.saturating_sub(1), h: self.rect.h.saturating_sub(1),
        }
    }
    pub(crate) fn push_line(&mut self, s: String) {
        self.lines.push(s);
        let cap = self.inner().h.max(1);
        while self.lines.len() > cap { self.lines.remove(0); }
    }
    pub(crate) fn step(&mut self, rng: &mut Rng) {
        self.tick += 1;
        let r = self.inner();
        match self.kind {
            Kind::Cmatrix => {
                if r.w > 0 && self.drops.len() < r.w * 2 {
                    for _ in 0..2 {
                        if rng.chance(60) {
                            self.drops.push((rng.below(r.w),
                                -(rng.below(10) as i32), rng.range(4, 22)));
                        }
                    }
                }
                for d in &mut self.drops {
                    // longer drops fall faster, like cmatrix columns
                    if d.2 > 14 || self.tick % 2 == 0 { d.1 += 1; }
                }
                self.drops.retain(|d| d.1 - d.2 as i32 <= r.h as i32);
            }
            Kind::Hexdump => {
                if self.tick % 1 == 0 {
                    // embedded ELF header, then deterministic pseudo-bytes:
                    // no file reading, same look every run
                    const ELF: &[u8] = b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\x3e\x00\x01\x00\x00\x00";
                    let off = self.tick as usize * 16;
                    let base = (off % 0x10000) as u64;
                    let raw: Vec<u8> = (0..16).map(|i| {
                        let pos = off + i;
                        if pos < ELF.len() { ELF[pos] }
                        else {
                            let mut h = (pos as u64).wrapping_mul(0x9e3779b97f4a7c15);
                            h ^= h >> 29; (h >> 32) as u8
                        }
                    }).collect();
                    let hex: Vec<String> = raw.iter().map(|b| format!("{b:02x}")).collect();
                    let ascii: String = raw.iter().map(|&b|
                        if (32..127).contains(&b) { b as char } else { '.' }).collect();
                    self.push_line(format!("{base:08x}  {}  |{ascii}|", hex.join(" ")));
                }
            }
            Kind::Code => {
                let idx = self.tick as usize % CODE.len();
                self.push_line(CODE[idx].to_string());
            }
            Kind::Logs => {
                if self.tick % 2 == 0 {
                    let t = self.tick / 10;
                    self.push_line(format!("[{:02}:{:02}:{:02}] {}",
                        t / 3600 % 24, t / 60 % 60, t % 60,
                        LOGS[(self.tick / 2) as usize % LOGS.len()]));
                }
            }
            Kind::Bmon => {
                let (rx, tx) = read_net();
                let rate = if self.prev_net.0 == 0 { 0.0 }
                    else { ((rx - self.prev_net.0) + (tx - self.prev_net.1)) as f32 / 0.1 };
                self.prev_net = (rx, tx);
                // log scale: 1 KB/s..100 MB/s -> 0..1, plus a fake floor so it lives offline
                let fake = 0.25 + 0.2 * ((self.tick as f32 / 13.0).sin() * 0.5 + 0.5);
                let v = ((rate.max(1.0)).log10() / 8.0).clamp(0.03, 0.98).max(fake * 0.6);
                self.hist.push(v);
                if self.hist.len() > 512 { self.hist.remove(0); }
            }
            Kind::Apg => {
                if self.tick % 2 == 0 {
                    const CS: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789!@#$%";
                    let pw: String = (0..8).map(|_| CS[rng.below(CS.len())] as char).collect();
                    self.push_line(pw);
                }
            }
            Kind::Tree => {
                if self.lines.is_empty() {
                    self.lines = tree_lines(rng, 200);
                } else if self.tick % 30 == 0 {
                    self.lines = tree_lines(rng, 200);
                }
            }
            Kind::Errno => {
                if self.tick % 6 == 0 { self.push_line(ERRNO[rng.below(ERRNO.len())].to_string()); }
            }
            Kind::Atop | Kind::Htop => {
                if self.tick % 10 == 1 {
                    self.lines = read_procs(r.h);
                    self.prev_cpu = read_cpu();
                }
            }
            Kind::Stat => {
                if self.tick % 8 == 1 {
                    for l in stat_lines(rng, 8) { self.push_line(l); }
                }
            }
            Kind::Map | Kind::Figlet | Kind::Man | Kind::SshArt
            | Kind::Speedometer | Kind::Pv | Kind::Jp2a | Kind::Mplayer | Kind::Bat => {}
        }
    }
    pub(crate) fn draw(&self, s: &mut Screen, _rng: &mut Rng) {
        separators(s, self.rect);
        if og() {
            // original bugs: some widgets die in small panes or never start
            let h = (self.rect.x as u64 * 31 + self.rect.y as u64 * 17
                     + self.kind as u64 * 101) % 100;
            let r0 = self.inner();
            if r0.h <= 2 && h < 35 {
                if h < 18 {
                    s.text(r0.x, r0.y,
                        "Terminal size should be at least 60 columns by 24 lines",
                        250, r0.x + r0.w);
                }
                return; // dead pane, like the original
            }
            if h < 3 {
                return; // widget never started, empty pane
            }
        }
        let r = self.inner();
        if r.w == 0 || r.h == 0 { return; }
        match self.kind {
            Kind::Cmatrix => {
                let chars: Vec<char> = KATA.chars().collect();
                for &(x, head, len) in &self.drops {
                    for i in 0..len {
                        let y = head - i as i32;
                        if y < 0 || y as usize >= r.h { continue; }
                        let fg = if i == 0 { 255 } else if i < 3 { 46 } else { 34 };
                        let h = (x as u64).wrapping_mul(0x9e3779b97f4a7c15)
                            ^ (y as u64).wrapping_mul(0xbf58476d1ce4e5b9)
                            ^ (self.tick / 3);
                        s.put(r.x + x, r.y + y as usize,
                              chars[(h % chars.len() as u64) as usize], fg);
                    }
                }
            }
            Kind::Hexdump | Kind::Code | Kind::Logs | Kind::Apg | Kind::Errno | Kind::Atop | Kind::Stat => {
                let fg = match self.kind {
                    Kind::Hexdump => 46, Kind::Code => 114, Kind::Logs => 250,
                    Kind::Apg => 220, Kind::Errno => 203, Kind::Atop => 250, Kind::Stat => 220, _ => 147,
                };
                for (i, line) in self.lines.iter().enumerate() {
                    let fg = if og() {
                        match self.kind {
                            Kind::Errno => if i % 2 == 0 { 51 } else { 196 },
                            Kind::Code => [114u8, 81, 220, 213][i % 4],
                            Kind::Logs => [46u8, 51, 220, 250][i % 4],
                            _ => fg,
                        }
                    } else { fg };
                    s.text(r.x, r.y + i, line, fg, r.x + r.w);
                }
            }
            Kind::Htop => {
                // real htop look: per-core bars, Mem/Swp, tasks/load/uptime, F-keys
                let cpu = read_cpu();
                let cores = cpu.len().max(1);
                let bw = r.w.saturating_sub(14).max(4);
                for c in 0..cores.min(r.h.saturating_sub(3)) {
                    let v = if c < self.prev_cpu.len() && c < cpu.len() {
                        let (t1, i1) = self.prev_cpu[c];
                        let (t2, i2) = cpu[c];
                        if t2 > t1 { 1.0 - (i2 - i1) as f32 / (t2 - t1) as f32 } else { 0.0 }
                    } else { 0.0 };
                    s.text(r.x, r.y + c, &format!("{:>2}[", c), 51, r.x + r.w);
                    let filled = (bw as f32 * v.clamp(0.0, 1.0)) as usize;
                    for x in 0..bw {
                        s.put(r.x + 3 + x, r.y + c, if x < filled { '|' } else { ' ' },
                              if x < bw / 2 { 46 } else if x < 3 * bw / 4 { 220 } else { 196 });
                    }
                    s.text(r.x + 3 + bw, r.y + c, &format!("{:5.1}%]", v * 100.0), 250, r.x + r.w);
                }
                let (mt, ma, st, sf) = read_mem();
                let used = mt.saturating_sub(ma);
                let mut row = cores.min(r.h.saturating_sub(3));
                if row < r.h {
                    let frac = if mt > 0 { used as f32 / mt as f32 } else { 0.0 };
                    s.text(r.x, r.y + row, "Mem[", 46, r.x + r.w);
                    let filled = (bw as f32 * frac) as usize;
                    for x in 0..bw {
                        s.put(r.x + 4 + x, r.y + row, if x < filled { '|' } else { ' ' }, 46);
                    }
                    s.text(r.x + 4 + bw, r.y + row,
                        &format!("{:.2}G/{:.2}G]", used as f32 / 1048576.0, mt as f32 / 1048576.0),
                        250, r.x + r.w);
                    row += 1;
                }
                if row < r.h {
                    let sused = st.saturating_sub(sf);
                    s.text(r.x, r.y + row,
                        &format!("Swp[{}{:.1}M/{:.0}M]",
                            "|".repeat(if st > 0 { (bw as f32 * sused as f32 / st as f32) as usize } else { 0 }),
                            sused as f32 / 1024.0, st as f32 / 1024.0), 51, r.x + r.w);
                    row += 1;
                }
                if row < r.h {
                    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
                    let up = std::fs::read_to_string("/proc/uptime").unwrap_or_default();
                    let up_s: f64 = up.split_whitespace().next()
                        .and_then(|v| v.parse().ok()).unwrap_or(0.0);
                    s.text(r.x, r.y + row,
                        &format!("Load average: {}  Uptime: {:02}:{:02}:{:02}",
                            load.split_whitespace().take(3).collect::<Vec<_>>().join(" "),
                            (up_s as u64) / 3600, (up_s as u64) / 60 % 60, (up_s as u64) % 60),
                        51, r.x + r.w);
                    row += 1;
                }
                for line in self.lines.iter() {
                    if row >= r.h.saturating_sub(1) { break; }
                    s.text(r.x, r.y + row, line, 250, r.x + r.w);
                    row += 1;
                }
                if og() && r.h >= 3 {
                    for (x, ch) in " Main ".chars().enumerate() {
                        if x < r.w { s.put_bg(r.x + x, r.y + r.h - 2, ch, 16, 46); }
                    }
                    s.text(r.x + 7, r.y + r.h - 2, " I/O ", 51, r.x + r.w);
                }
                if r.h >= 2 {
                    s.text(r.x, r.y + r.h - 1,
                        "F1Help  F2Setup  F3Search F4Filter F5Tree  F6SortBy F7Nice - F8Nice + F9Kill F10Quit",
                        51, r.x + r.w);
                }
            }
            Kind::Tree => {
                let off = if self.lines.len() > r.h {
                    (self.tick / 2) as usize % (self.lines.len() - r.h + 1)
                } else { 0 };
                for i in 0..r.h.min(self.lines.len()) {
                    s.text(r.x, r.y + i, &self.lines[off + i], 250, r.x + r.w);
                }
            }
            Kind::Bmon => {
                let n = r.w.min(self.hist.len());
                let data = &self.hist[self.hist.len() - n..];
                for (i, &v) in data.iter().enumerate() {
                    let hgt = (v * (r.h.saturating_sub(2)) as f32) as usize;
                    for j in 0..hgt {
                        s.put(r.x + i, r.y + r.h - 1 - j, '▂', if j + 1 == hgt { 46 } else { 22 });
                    }
                }
                s.text(r.x, r.y + r.h.saturating_sub(1),
                    &"-".repeat(r.w), 240, r.x + r.w);
                let (rx, tx) = self.prev_net;
                s.text(r.x, r.y, &format!("rx {:.1} MiB  tx {:.1} MiB",
                    rx as f32 / 1_048_576.0, tx as f32 / 1_048_576.0), 255, r.x + r.w);
            }
            Kind::Mplayer => {
                let t = self.tick / 10;
                let rows = [
                    "MPlayer SVN-r38407 (C) 2000-2026 MPlayer Team".to_string(),
                    "Playing omni-shell-demo.mp4.".to_string(),
                    "VIDEO:  [H264]  1280x720  24bpp  30.000 fps".to_string(),
                    "AUDIO:  48000 Hz, 2 ch, s16le, 192.0 kbit".to_string(),
                    format!("A: {:6.1} V: {:6.1} A-V:  0.000 ct:  0.042", t as f32 % 600.0, t as f32 % 600.0),
                    format!("Cache fill: {:4.1}% ({} bytes)", 18.0 + (self.tick % 30) as f32, 4_194_304),
                ];
                for (i, row) in rows.iter().enumerate() {
                    if i >= r.h { break; }
                    s.text(r.x, r.y + i, row, 250, r.x + r.w);
                }
                // procedural ASCII video, like mplayer -vo caca
                const SHADES: &[char] = &[' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
                let t = (self.tick / 2) as f32 / 5.0;
                for yy in 6..r.h {
                    for xx in 0..r.w {
                        let v = ((xx as f32 / 9.0 + t).sin()
                               + (yy as f32 / 4.0 - t * 1.3).sin()
                               + ((xx + yy) as f32 / 12.0 + t * 0.7).sin()) / 3.0;
                        let idx = ((v * 0.5 + 0.5) * (SHADES.len() - 1) as f32) as usize;
                        if idx > 0 {
                            s.put(r.x + xx, r.y + yy, SHADES[idx],
                                  [21u8, 27, 33, 39, 45, 51][idx.min(5)]);
                        }
                    }
                }
            }
            Kind::Bat => {
                s.text(r.x, r.y, "─── src/main.rs ───", 240, r.x + r.w);
                for i in 0..r.h.saturating_sub(1) {
                    let idx = (self.tick / 6) as usize + i;
                    let line: &str = CODE[idx % CODE.len()];
                    s.text(r.x, r.y + 1 + i, &format!("{:3} │ ", idx % 900 + 1), 240, r.x + r.w);
                    s.text(r.x + 6, r.y + 1 + i, line, 114, r.x + r.w);
                }
            }
            Kind::Map => {
                // jp2a --colors --fill of a world map: colored blocks
                for (i, line) in MAP.iter().enumerate() {
                    if i >= r.h { break; }
                    for (j, ch) in line.chars().enumerate() {
                        if j >= r.w { break; }
                        if og() {
                            // jp2a --colors --fill: ocean is blue blocks too
                            if ch == ' ' || ch == '.' {
                                s.put_bg(r.x + j, r.y + i, 'x', 27,
                                         [17u8, 18, 19, 21][(i * 7 + j) % 4]);
                            } else {
                                s.put_bg(r.x + j, r.y + i, ch, 255,
                                         [28u8, 34, 70, 106][(i + j) % 4]);
                            }
                        } else if ch != ' ' && ch != '.' {
                            let bg = [21u8, 27, 33, 39][(i + j) % 4];
                            s.put_bg(r.x + j, r.y + i, ch, 255, bg);
                        } else if ch == '.' {
                            s.put(r.x + j, r.y + i, '.', 240);
                        }
                    }
                }
            }
            Kind::Figlet => {
                let word = FIGLET_WORDS[(self.tick / 40) as usize % FIGLET_WORDS.len()];
                let fg = [51u8, 201, 46, 220][(self.tick / 40) as usize % 4];
                for row in 0..5 {
                    if row + 1 >= r.h { break; }
                    let mut x = r.x + 1;
                    for c in word.chars() {
                        for px in glyph(c)[row].chars() {
                            if px == '#' && x < r.x + r.w {
                                s.put(x, r.y + 1 + row, '#', fg);
                                if x + 1 < r.x + r.w { s.put(x + 1, r.y + 1 + row, '#', fg); }
                            }
                            x += 2;
                        }
                        x += 1;
                    }
                }
            }
            Kind::Man => {
                let page = MAN[(self.tick / 80) as usize % MAN.len()];
                let off = (self.tick / 8) as usize % page.len();
                for i in 0..r.h {
                    s.text(r.x, r.y + i, page[(off + i) % page.len()], 250, r.x + r.w);
                }
            }
            Kind::SshArt => {
                // random walk key art, deterministic per tick window
                let mut local = Rng(0x5eed ^ (self.tick / 50));
                let (mut x, mut y) = (r.w / 2, r.h / 2);
                let mut grid = vec![0u8; r.w * r.h];
                for _ in 0..220 {
                    match local.below(4) {
                        0 => x = x.saturating_sub(1), 1 => x = (x + 1).min(r.w - 1),
                        2 => y = y.saturating_sub(1), _ => y = (y + 1).min(r.h - 1),
                    }
                    grid[y * r.w + x] = grid[y * r.w + x].saturating_add(1);
                }
                const CH: &[char] = &[' ', '.', ':', '+', '=', '*', 'B', 'O', 'X', '@', '%', '#'];
                for yy in 0..r.h { for xx in 0..r.w {
                    let v = grid[yy * r.w + xx] as usize;
                    if v > 0 { s.put(r.x + xx, r.y + yy, CH[v.min(CH.len() - 1)], 81); }
                }}
                s.put(r.x + r.w / 2, r.y + r.h / 2, 'S', 255);
            }
            Kind::Speedometer => {
                let v = 40.0 + 35.0 * ((self.tick as f32 / 9.0).sin() * 0.5 + 0.5);
                s.text(r.x, r.y, &format!("Speedometer  {v:6.1} MiB/s"), 255, r.x + r.w);
                // history graph with axis, like speedometer -t
                let gh = r.h.saturating_sub(3);
                for i in 0..r.w.min(120) {
                    let t = (self.tick as usize).saturating_sub(120 - i) as f32;
                    let hv = 40.0 + 35.0 * ((t / 9.0).sin() * 0.5 + 0.5);
                    let hgt = (hv / 80.0 * gh as f32) as usize;
                    for j in 0..hgt.min(gh) {
                        s.put(r.x + i, r.y + 1 + gh - 1 - j, '▂',
                              if j + 1 == hgt { 46 } else { 22 });
                    }
                }
                if r.h >= 2 {
                    s.text(r.x, r.y + r.h - 2, &"-".repeat(r.w), 240, r.x + r.w);
                    s.text(r.x, r.y + r.h - 1,
                        &format!("avg {:.1}  peak 79.4 MiB/s", v * 0.82), 250, r.x + r.w);
                }
            }
            Kind::Pv => {
                let total = 10_485_760u64; // original: dd 10MiB | pv -L 1M
                let done = (self.tick * 104_858) % total;
                let pct = done as f32 / total as f32;
                s.text(r.x, r.y, &format!("{:.2}MiB 0:00:{:02} [1.00MiB/s] [====>    ] {:3.0}%",
                    done as f32 / 1_048_576.0, self.tick / 10 % 60,
                    pct * 100.0), 250, r.x + r.w);
                let bw = r.w.saturating_sub(2);
                let filled = (bw as f32 * pct) as usize;
                for x in 0..bw {
                    s.put(r.x + x, r.y + 2, if x < filled { '=' } else { ' ' }, 46);
                }
                if filled < bw { s.put(r.x + filled, r.y + 2, '>', 255); }
            }
            Kind::Jp2a => {
                for (i, line) in ART.iter().enumerate() {
                    if i >= r.h { break; }
                    s.text(r.x, r.y + i, line, 213, r.x + r.w);
                }
            }
        }
    }
}


