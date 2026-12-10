//! Clifford, *Elements of Dynamic*, book p. 10: the composition of four steps.
//!
//! Triangle `abc` with a fourth point `d`. `f, g, h` are the middle points of
//! `bc, ca, ab`; `f', g', h'` of `da, db, dc`. The lines `ff'`, `gg'`, `hh'`
//! bisect one another at `k`.
//!
//! Solid for the primary construction (the tetrahedron edges), dashed for the
//! bisecting lines. The heavier emphasis weight is not used here; p.10 has none.

use engrave::{Anchor, Figure, Item, Spec, Stroke};

fn mid(p: (f64, f64), q: (f64, f64)) -> (f64, f64) {
    ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0)
}

fn main() {
    let b = (0.00, 0.00);
    let c = (1.00, 0.00);
    let a = (0.55, 0.85);
    // Offset well off the centroid of abc, low and right, so the edges ad, bd,
    // cd read as coming toward the viewer and the figure shows as a pyramid.
    // Near the centroid it reads flat.
    let d = (0.70, 0.24);

    let f = mid(b, c);
    let g = mid(c, a);
    let h = mid(a, b);
    let fp = mid(d, a);
    let gp = mid(d, b);
    let hp = mid(d, c);
    let k = mid(f, fp);

    let pad = 0.10;
    let mut fig = Figure::new(0.42 * 249.6, (-pad, -pad, 1.0 + pad, 0.85 + pad));

    // Tetrahedron edges: primary construction, solid.
    for (p, q) in [(b, c), (c, a), (a, b), (a, d), (b, d), (c, d)] {
        fig.push(Item::Polyline { pts: vec![p, q], stroke: Stroke::Construction });
    }
    // The three bisecting lines: auxiliary, dashed.
    for (p, q) in [(f, fp), (g, gp), (h, hp)] {
        fig.push(Item::Polyline { pts: vec![p, q], stroke: Stroke::Auxiliary });
    }

    for (pt, txt, an) in [
        (a, "a", Anchor::North),
        (b, "b", Anchor::SouthWest),
        (c, "c", Anchor::SouthEast),
        (d, "d", Anchor::East),
        (f, "f", Anchor::South),
        (g, "g", Anchor::NorthEast),
        (h, "h", Anchor::NorthWest),
        (fp, "f'", Anchor::NorthEast),
        (gp, "g'", Anchor::West),
        (hp, "h'", Anchor::East),
        (k, "k", Anchor::NorthWest),
    ] {
        fig.push(Item::Label { x: pt.0, y: pt.1, text: txt.into(), anchor: an });
    }

    print!("{}", fig.to_tikz(&Spec::clifford_1878()));
}
