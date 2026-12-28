use crate::rng::Rng;

pub(crate) fn read_cpu() -> Vec<(u64, u64)> {
    let Ok(s) = std::fs::read_to_string("/proc/stat") else { return Vec::new() };
    s.lines().filter(|l| l.starts_with("cpu") && l.as_bytes().get(3).map(|c| c.is_ascii_digit()).unwrap_or(false))
        .map(|l| {
            let v: Vec<u64> = l.split_whitespace().skip(1)
                .filter_map(|x| x.parse().ok()).collect();
            (v.iter().sum(), v.get(3).copied().unwrap_or(0) + v.get(4).copied().unwrap_or(0))
        }).collect()
}
pub(crate) fn read_mem() -> (u64, u64, u64, u64) {
    let Ok(s) = std::fs::read_to_string("/proc/meminfo") else { return (0, 0, 0, 0) };
    let get = |k: &str| s.lines().find(|l| l.starts_with(k))
        .and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse().ok()).unwrap_or(0);
    (get("MemTotal"), get("MemAvailable"), get("SwapTotal"), get("SwapFree"))
}
pub(crate) fn tree_lines(rng: &mut Rng, max: usize) -> Vec<String> {
    // original: tree on random subdirs of /sys and /dev
    let mut dirs: Vec<String> = Vec::new();
    for base in ["/sys", "/dev"] {
        if let Ok(rd) = std::fs::read_dir(base) {
            for e in rd.flatten() {
                if e.path().is_dir() { dirs.push(e.path().to_string_lossy().to_string()); }
            }
        }
    }
    if dirs.is_empty() { return vec!["/sys".into()]; }
    let root = dirs[rng.below(dirs.len())].clone();
    let mut out = vec![root.clone()];
    pub(crate) fn walk(dir: &str, prefix: &str, depth: usize, out: &mut Vec<String>, max: usize) {
        if depth == 0 || out.len() >= max { return; }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        let n = entries.len();
        for (i, e) in entries.into_iter().enumerate() {
            if out.len() >= max { return; }
            let last = i + 1 == n;
            out.push(format!("{}{} {}", prefix, if last { "└──" } else { "├──" },
                e.file_name().to_string_lossy()));
            if e.path().is_dir() {
                walk(&e.path().to_string_lossy(),
                     &format!("{}{}   ", prefix, if last { " " } else { "│" }),
                     depth - 1, out, max);
            }
        }
    }
    walk(&root, "", 3, &mut out, max);
    out.push(String::new());
    out
}
pub(crate) fn stat_lines(rng: &mut Rng, max: usize) -> Vec<String> {
    // original: stat on random files from /sys and /dev
    let mut paths: Vec<String> = Vec::new();
    for base in ["/sys", "/dev"] {
        if let Ok(rd) = std::fs::read_dir(base) {
            for e in rd.flatten() { paths.push(e.path().to_string_lossy().to_string()); }
        }
    }
    if paths.is_empty() { return vec!["stat: no files".into()]; }
    let path = paths[rng.below(paths.len())].clone();
    let mut out = vec![format!("  File: {path}")];
    if let Ok(md) = std::fs::metadata(&path) {
        use std::os::unix::fs::MetadataExt;
        out.push(format!("  Size: {:<12} Blocks: {:<8} IO Block: {}", md.len(), md.blocks(), md.blksize()));
        out.push(format!("Device: {:x}h/{}d  Inode: {:<10} Links: {}", md.dev(), md.dev(), md.ino(), md.nlink()));
        out.push(format!("Access: ({:04o})  Uid: ({:5})   Gid: ({:5})", md.mode() & 0o7777, md.uid(), md.gid()));
        out.push(format!("Modify: {}", md.mtime()));
        out.push(format!("Change: {}", md.ctime()));
    }
    out.truncate(max.max(1));
    out
}
pub(crate) fn read_net() -> (u64, u64) {
    let mut rx = 0u64; let mut tx = 0u64;
    if let Ok(s) = std::fs::read_to_string("/proc/net/dev") {
        for line in s.lines().skip(2) {
            let mut parts = line.split(':');
            let iface = parts.next().unwrap_or("").trim();
            if iface == "lo" { continue; }
            let f: Vec<&str> = parts.next().unwrap_or("").split_whitespace().collect();
            if f.len() >= 9 {
                rx += f[0].parse::<u64>().unwrap_or(0);
                tx += f[8].parse::<u64>().unwrap_or(0);
            }
        }
    }
    (rx, tx)
}
pub(crate) fn read_procs(max: usize) -> Vec<String> {
    let mut rows: Vec<(u64, String)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.chars().all(|c| c.is_ascii_digit()) { continue; }
            if let Ok(stat) = std::fs::read_to_string(format!("/proc/{name}/stat")) {
                let comm = stat.split('(').nth(1).and_then(|s| s.split(')').next()).unwrap_or("?");
                let rest: Vec<&str> = stat.rsplit(')').next().unwrap_or("").split_whitespace().collect();
                let utime: u64 = rest.get(11).and_then(|v| v.parse().ok()).unwrap_or(0);
                let stime: u64 = rest.get(12).and_then(|v| v.parse().ok()).unwrap_or(0);
                rows.push((utime + stime, format!("{:>6} {:<16} {:>6}", name, comm, utime + stime)));
            }
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out = vec!["   PID COMMAND           TIME".to_string()];
    out.extend(rows.into_iter().take(max.saturating_sub(1)).map(|r| r.1));
    out
}

