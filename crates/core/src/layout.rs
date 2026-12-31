//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// An island that somebody has put at a place of its own: `at` is where its middle should be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish<K> {
    pub kind: K,
    pub w: f32,
    pub at: f32,
}

/// Islands where the user has put them. Only those that would lie on each other step aside, and no further than they
/// have to. The one that is `held` stays under the pointer, and the others make room for it.
pub fn anywhere<K: Copy + PartialEq>(wishes: &[Wish<K>], held: Option<K>, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let mut all = wishes.to_vec();
    all.sort_by(|a, b| a.at.total_cmp(&b.at));
    // Without the widths of those before them they only have to be in order: who is not shares the middle of the two.
    let (mut before, mut groups) = (0.0f64, Vec::<(f64, f64, usize)>::new());
    for w in &all {
        let mut g = (w.at as f64 - w.w as f64 / 2.0 - before, if held == Some(w.kind) { 1e6 } else { 1.0 }, 1);
        while let Some(last) = groups.pop_if(|l| l.0 > g.0) {
            g = ((last.0 * last.1 + g.0 * g.1) / (last.1 + g.1), last.1 + g.1, last.2 + g.2);
        }
        groups.push(g);
        before += (w.w + gap) as f64;
    }
    let far = (width - margin - (before as f32 - gap)).max(margin);
    let starts = groups.iter().flat_map(|g| std::iter::repeat_n((g.0 as f32).clamp(margin, far).round(), g.2));
    let mut before = 0.0;
    let mut out = Vec::with_capacity(all.len());
    for (w, x) in all.iter().zip(starts) {
        out.push(Placed { kind: w.kind, x: x + before, w: w.w });
        before += w.w + gap;
    }
    out
}

/// Like `grow`, for islands with places of their own: it opens over its middle, and only who is in the way moves.
pub fn grow_over<K: Copy + PartialEq>(all: &[Placed<K>], who: K, w: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = all.iter().position(|p| p.kind == who) else { return all.to_vec() };
    let old = all[at];
    let new = Placed { x: (old.x + (old.w - w) / 2.0).round().clamp(margin, (width - margin - w).max(margin)), w, ..old };
    let mut out = vec![new];
    let mut edge = new.x;
    for p in all[..at].iter().rev() {
        let x = p.x.min(edge - gap - p.w);
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
        edge = x;
    }
    let mut edge = new.x + new.w;
    for p in &all[at + 1..] {
        let x = p.x.max(edge + gap);
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        edge = x + p.w;
    }
    out
}

/// Where the middle of a dragged island goes: under the pointer, but close to the middle of the screen, to an edge or to
/// a neighbour it goes right there.
pub fn snap<K>(x: f32, w: f32, others: &[Placed<K>], width: f32, gap: f32, margin: f32) -> f32 {
    const NEAR: f32 = 7.0;
    let (first, last) = (margin + w / 2.0, (width - margin - w / 2.0).max(margin + w / 2.0));
    let beside = others.iter().flat_map(|p| [p.x - gap - w / 2.0, p.x + p.w + gap + w / 2.0]);
    let place = beside.chain([width / 2.0, first, last]).filter(|p| (p - x).abs() <= NEAR).min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()));
    place.unwrap_or(x).clamp(first, last)
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
    fn wish(kind: char, w: f32, at: f32) -> Wish<char> {
        Wish { kind, w, at }
    }
    fn middles(p: &[Placed<char>]) -> Vec<(char, f32)> {
        p.iter().map(|p| (p.kind, p.x + p.w / 2.0)).collect()
    }
    #[test]
    fn islands_stay_where_they_are_put() {
        let all = [wish('c', 100.0, 1500.0), wish('a', 100.0, 90.0), wish('b', 200.0, 700.0)];
        assert_eq!(middles(&anywhere(&all, None, 1920.0, 8.0, 8.0)), [('a', 90.0), ('b', 700.0), ('c', 1500.0)]);
        // One that becomes wider pushes only its neighbour, and both give way.
        let all = [wish('a', 100.0, 90.0), wish('b', 200.0, 700.0), wish('c', 100.0, 800.0)];
        let p = anywhere(&all, None, 1920.0, 8.0, 8.0);
        assert_eq!(p[0].x, 40.0);
        assert_eq!(p[1].x + p[1].w + 8.0, p[2].x);
        assert!(p[1].x < 600.0 && p[2].x > 750.0, "{p:?}");
    }
    #[test]
    fn others_make_room_for_the_one_that_is_held() {
        let all = [wish('a', 100.0, 500.0), wish('b', 200.0, 560.0)];
        let p = anywhere(&all, Some('b'), 1920.0, 8.0, 8.0);
        assert_eq!((p[1].kind, p[1].x), ('b', 460.0));
        assert_eq!(p[0].x + 108.0, 460.0);
        // Past the middle of the other one it is on the other side.
        let p = anywhere(&[all[0], wish('b', 200.0, 499.0)], Some('b'), 1920.0, 8.0, 8.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "ba");
    }
    #[test]
    fn whatever_is_wished_for_fits_and_never_overlaps() {
        let mut n = 7u32;
        let mut some = |of: u32| {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((n >> 8) % of) as f32
        };
        for _ in 0..3000 {
            let all: Vec<_> = "abcdef".chars().map(|k| wish(k, 40.0 + some(200), some(2600) - 300.0)).collect();
            let held = (some(2) == 0.0).then_some('c');
            let p = anywhere(&all, held, 1500.0, 8.0, 8.0);
            assert_eq!(p.len(), 6);
            assert!(p[0].x >= 8.0 && p[5].x + p[5].w <= 1492.5, "{p:?}");
            assert!(p.windows(2).all(|w| w[0].x + w[0].w + 7.99 <= w[1].x), "{p:?}");
            // What was let go stays there.
            let again: Vec<_> = p.iter().map(|p| wish(p.kind, p.w, p.x + p.w / 2.0)).collect();
            let q = anywhere(&again, None, 1500.0, 8.0, 8.0);
            assert!(p.iter().zip(&q).all(|(a, b)| a.kind == b.kind && (a.x - b.x).abs() <= 1.0), "{p:?} {q:?}");
        }
    }
    #[test]
    fn a_panel_moves_only_who_is_in_its_way() {
        let all = anywhere(&[wish('a', 100.0, 90.0), wish('p', 200.0, 700.0), wish('b', 100.0, 900.0), wish('c', 100.0, 1500.0)], None, 1920.0, 8.0, 8.0);
        let p = grow_over(&all, 'p', 460.0, 1920.0, 8.0, 8.0);
        assert_eq!(middles(&p), [('a', 90.0), ('p', 700.0), ('b', 988.0), ('c', 1500.0)]);
        let p = grow_over(&all, 'a', 400.0, 1920.0, 8.0, 8.0);
        assert_eq!((p[0].x, p[1]), (8.0, all[1]), "it stays on the screen");
    }
    #[test]
    fn places_nearby_attract() {
        let all = [Placed { kind: 'a', x: 300.0, w: 100.0 }];
        let at = |x: f32| snap(x, 50.0, &all, 1920.0, 8.0, 8.0);
        assert_eq!([at(956.0), at(438.0), at(262.0), at(3.0), at(5000.0), at(700.0)], [960.0, 433.0, 267.0, 33.0, 1887.0, 700.0]);
    }
}
