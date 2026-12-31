//! hecker-rs: hollywood in one binary.
//! No tmux, no external programs. Panels and widgets are drawn here.
//! Zero dependencies: ANSI escapes + `stty` for raw mode and size.

mod config;
mod data;
mod layout;
mod rng;
mod screen;
mod system;
mod widgets;

use config::{load_config, theme_id, OG, THEME};
use layout::{split, Rect};
use rng::Rng;
use screen::Screen;
use std::io::{Read, Write};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use widgets::{Kind, Widget};

fn draw_status(s: &mut Screen) {
    // tmux default status bar: green bg, black text
    if s.h == 0 { return; }
    let y = s.h - 1;
    for x in 0..s.w { s.put_bg(x, y, ' ', 16, 34); }
    let left = "[hollywood] 0:hollywood*";
    for (i, ch) in left.chars().enumerate() { s.put_bg(i, y, ch, 16, 34); }
    let host = std::fs::read_to_string("/etc/hostname").unwrap_or_default();
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let right = format!("\"{} \" {:02}:{:02} ", host.trim(), secs / 3600 % 24, secs / 60 % 60);
    let start = s.w.saturating_sub(right.chars().count());
    for (i, ch) in right.chars().enumerate() { s.put_bg(start + i, y, ch, 16, 34); }
}

// ---------- terminal ----------
fn term_size() -> (usize, usize) {
    if let (Ok(w), Ok(h)) = (std::env::var("COLUMNS"), std::env::var("LINES")) {
        if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) { return (w, h); }
    }
    if let Ok(out) = Command::new("stty").arg("size").stdin(std::process::Stdio::inherit()).output() {
        let s = String::from_utf8_lossy(&out.stdout);
        let mut it = s.split_whitespace();
        if let (Some(h), Some(w)) = (it.next(), it.next()) {
            if let (Ok(h), Ok(w)) = (h.parse(), w.parse()) { return (w, h); }
        }
    }
    (80, 24)
}
fn stty(args: &[&str]) { let _ = Command::new("stty").args(args).status(); }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (cfg_splits, cfg_delay, cfg_theme) = load_config();
    let nproc = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut splits = cfg_splits.unwrap_or_else(|| (nproc * 2).min(20));
    let mut delay = cfg_delay.unwrap_or(10); // seconds between rearranges
    let mut seed: Option<u64> = None;
    let mut only: Vec<Kind> = Vec::new();
    if let Some(th) = cfg_theme { THEME.store(th, Ordering::Relaxed); }
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-s" => { i += 1; splits = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(splits).min(20); }
            "-d" => { i += 1; delay = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(delay); }
            "--theme" => { i += 1; if let Some(th) = args.get(i).and_then(|v| theme_id(v)) {
                THEME.store(th, Ordering::Relaxed); } }
            "--og" => { OG.store(true, Ordering::Relaxed); }
            "--seed" => { i += 1; seed = args.get(i).and_then(|v| v.parse().ok()); }
            "--widget" => { i += 1;
                if let Some(list) = args.get(i) {
                    only = list.split(',').filter_map(|n| Kind::ALL.iter()
                        .find(|k| k.name() == n.trim()).copied()).collect();
                } }
            "-V" | "--version" => {
                println!("hecker-rs {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "-h" | "--help" => {
                println!("hecker-rs [-s splits] [-d seconds] [--theme default|green|amber|rose|mono]\n  [--seed N] [--widget cmatrix,htop,map] [--og original look, bugs included]\n  widgets: apg atop bat bmon cmatrix code errno figlet hexdump htop jp2a logs man map mplayer pv speedometer sshart stat tree\n  q quit, r rearrange, space pause\n  config: ~/.config/hecker-rs/config.toml (splits, delay, theme)");
                return;
            }
            _ => {}
        }
        i += 1;
    }

    let mut rng = seed.map(|s| Rng(s ^ 228)).unwrap_or_else(Rng::new);
    let (mut w, mut h) = term_size();
    let mut screen = Screen::new(w, h);
    let layout = |rng: &mut Rng, w: usize, h: usize| -> Vec<Widget> {
        // original: widgets shuffled, each at most once, splits capped at 20
        let mut kinds_vec: Vec<Kind> = if only.is_empty() { Kind::ALL.to_vec() } else { only.clone() };
        for i in (1..kinds_vec.len()).rev() { let j = rng.below(i + 1); kinds_vec.swap(i, j); }
        let kinds = kinds_vec;
        let mut rects = Vec::new();
        split(rng, Rect { x: 0, y: 0, w, h: h.saturating_sub(1) }, splits.clamp(1, 20), &mut rects);
        rects.into_iter().zip(kinds).map(|(r, k)| Widget::new(rng, r, k)).collect()
    };
    let mut widgets = layout(&mut rng, w, h);

    stty(&["raw", "-echo"]);
    let mut out = std::io::stdout().lock();
    let _ = write!(out, "\x1b[?1049h\x1b[?25l");
    let _ = out.flush();

    // non-blocking stdin via a thread
    let (tx, rx) = std::sync::mpsc::channel::<u8>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        let mut b = [0u8; 1];
        while stdin.read(&mut b).unwrap_or(0) == 1 {
            if tx.send(b[0]).is_err() { break; }
        }
    });

    let mut paused = false;
    let mut last_layout = Instant::now();
    let frame = Duration::from_millis(100);
    'main: loop {
        let t0 = Instant::now();
        while let Ok(k) = rx.try_recv() {
            match k {
                b'q' | 3 => break 'main,
                b'r' => { widgets = layout(&mut rng, w, h); last_layout = Instant::now(); }
                b' ' => paused = !paused,
                _ => {}
            }
        }
        let (nw, nh) = term_size();
        if (nw, nh) != (w, h) {
            w = nw; h = nh;
            screen = Screen::new(w, h);
            widgets = layout(&mut rng, w, h);
            last_layout = Instant::now();
        }
        if !paused {
            if last_layout.elapsed().as_secs() >= delay {
                widgets = layout(&mut rng, w, h);
                last_layout = Instant::now();
            }
            for wd in &mut widgets { wd.step(&mut rng); }
            screen.clear();
            for wd in &widgets { wd.draw(&mut screen, &mut rng); }
            draw_status(&mut screen);
            screen.flush(&mut out);
        }
        let spent = t0.elapsed();
        if spent < frame { std::thread::sleep(frame - spent); }
    }

    let _ = write!(out, "\x1b[?25h\x1b[?1049l");
    let _ = out.flush();
    stty(&["sane"]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::themed;
    #[test]
    fn layout_tiles_screen() {
        for seed in 0..50u64 {
            let mut rng = Rng(seed + 1);
            let mut rects = Vec::new();
            split(&mut rng, Rect { x: 0, y: 0, w: 140, h: 42 }, 12, &mut rects);
            assert_eq!(rects.len(), 12);
            let area: usize = rects.iter().map(|r| r.w * r.h).sum();
            assert_eq!(area, 140 * 42, "seed {seed}");
            for r in &rects {
                assert!(r.x + r.w <= 140 && r.y + r.h <= 42);
            }
        }
    }
    #[test]
    fn rng_deterministic() {
        let (mut a, mut b) = (Rng(228), Rng(228));
        for _ in 0..100 { assert_eq!(a.next(), b.next()); }
    }
    #[test]
    fn theme_remap() {
        THEME.store(1, Ordering::Relaxed);
        assert_eq!(themed(196), 46);
        assert_eq!(themed(255), 255);
        THEME.store(0, Ordering::Relaxed);
        assert_eq!(themed(196), 196);
    }
}
