use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

pub(crate) static OG: AtomicBool = AtomicBool::new(false); // --og: original look, bugs included
pub(crate) fn og() -> bool { OG.load(Ordering::Relaxed) }
pub(crate) static THEME: AtomicU8 = AtomicU8::new(0); // 0 default 1 green 2 amber 3 rose 4 mono
pub(crate) fn themed(fg: u8) -> u8 {
    match THEME.load(Ordering::Relaxed) {
        1 => match fg { 255 => 255, 250 => 71, 240 | 238 => 22, _ => 46 },
        2 => match fg { 255 => 255, 250 => 180, 240 | 238 => 94, _ => 214 },
        3 => match fg { 255 => 255, 250 => 218, 240 | 238 => 181, 46 => 114, 51 | 81 => 147, _ => 211 },
        4 => match fg { 255 => 255, 250 => 250, 240 | 238 => 238, _ => 245 },
        _ => fg,
    }
}
pub(crate) fn load_config() -> (Option<usize>, Option<u64>, Option<u8>) {
    let home = std::env::var("HOME").unwrap_or_default();
    let path = format!("{home}/.config/omni-hollywood/config.toml");
    let Ok(s) = std::fs::read_to_string(path) else { return (None, None, None) };
    let (mut splits, mut delay, mut theme) = (None, None, None);
    for line in s.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim().trim_matches('"'));
        match k {
            "splits" => splits = v.parse().ok(),
            "delay" => delay = v.parse().ok(),
            "theme" => theme = theme_id(v),
            _ => {}
        }
    }
    (splits, delay, theme)
}
pub(crate) fn theme_id(name: &str) -> Option<u8> {
    match name { "default" => Some(0), "green" => Some(1), "amber" => Some(2),
                 "rose" => Some(3), "mono" => Some(4), _ => None }
}
