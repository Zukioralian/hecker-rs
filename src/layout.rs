use crate::rng::Rng;
use crate::screen::Screen;

// ---------- panels ----------
#[derive(Clone, Copy)]
pub(crate) struct Rect { pub(crate) x: usize, pub(crate) y: usize, pub(crate) w: usize, pub(crate) h: usize }

pub(crate) fn split(rng: &mut Rng, r: Rect, count: usize, out: &mut Vec<Rect>) {
    // original spin_up: repeatedly split a random pane, alternating -v/-h.
    // That is why original panes are wildly uneven, some 1-2 rows tall.
    out.push(r);
    let mut dir_v = true;
    while out.len() < count {
        let splittable: Vec<usize> = out.iter().enumerate()
            .filter(|(_, p)| p.w >= 10 || p.h >= 4).map(|(i, _)| i).collect();
        if splittable.is_empty() { break; }
        let idx = splittable[rng.below(splittable.len())];
        let pane = out[idx];
        dir_v = !dir_v;
        let vertical = if dir_v { pane.w >= 10 } else { pane.h < 4 && pane.w >= 10 };
        if vertical && pane.w >= 10 {
            let cut = rng.range(5, pane.w - 4);
            out[idx] = Rect { w: cut, ..pane };
            out.push(Rect { x: pane.x + cut, w: pane.w - cut, ..pane });
        } else if pane.h >= 4 {
            let cut = rng.range(2, pane.h - 1);
            out[idx] = Rect { h: cut, ..pane };
            out.push(Rect { y: pane.y + cut, h: pane.h - cut, ..pane });
        }
    }
}

pub(crate) fn separators(s: &mut Screen, r: Rect) {
    // tmux pane borders: single line between panes, no titles
    if r.x + r.w < s.w {
        for y in r.y..r.y + r.h { s.put(r.x + r.w - 1, y, '│', 240); }
    }
    if r.y + r.h < s.h {
        for x in r.x..r.x + r.w { s.put(x, r.y + r.h - 1, '─', 240); }
    }
    if r.x + r.w < s.w && r.y + r.h < s.h {
        s.put(r.x + r.w - 1, r.y + r.h - 1, '┼', 240);
    }
}

