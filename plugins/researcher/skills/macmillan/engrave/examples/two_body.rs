//! The bound-orbit figure of `papers/two-body-orbit/paper.tex`, redrawn to the
//! measured Clifford specification.
//!
//! The original is hand-written TikZ in the paper source:
//!
//! ```text
//! \begin{tikzpicture}[scale=2.4]
//!   \draw[thick] (0.217,0) ellipse [x radius=0.783, y radius=0.752];
//!   \fill (0,0) circle (0.028);
//!   \node[anchor=south west] at (0.04,0.04) {\small central body (focus)};
//!   \fill (1.0,0) circle (0.016);
//!   \node[anchor=west] at (1.04,0) {\small test mass (apoapsis)};
//! \end{tikzpicture}
//! ```
//!
//! Geometry is preserved exactly: apoapsis at `r = 1`, semi-major axis
//! `a = 0.783`, eccentricity `e = 0.278`, focus at the origin. What changes is
//! the drawing convention, which comes from measurements of Clifford rather
//! than from `thick` and `\small`.
//!
//! Two departures from the original are deliberate and are the point of the
//! exercise:
//!
//! - The original sets both annotations as running prose. Clifford letters his
//!   points with single italic letters and carries the words in the caption,
//!   so the focus and the test mass become `o` and `a`.
//! - The apsidal line is added as an auxiliary dashed line. Clifford draws the
//!   construction that a statement refers to; the apoapsis distance is the
//!   quantity the caption cites, and in his idiom it would be shown.
//!
//! Run with:
//!
//! ```text
//! cargo run --release -p engrave --example two_body
//! ```

use engrave::{Anchor, Figure, Item, Spec, Stroke};

fn main() {
    // Geometry from the paper, unchanged.
    let a = 0.783_f64; // semi-major axis
    let b = 0.752_f64; // semi-minor axis
    let cx = 0.217_f64; // ellipse centre; focus sits at the origin
    let apo = 1.0_f64; // apoapsis, on the major axis

    // Clifford's figures run a median 0.34 of the measure, interquartile range
    // 0.27 to 0.45. This one carries lettering at both ends of the major axis,
    // so it is placed at the upper end of that range rather than the median.
    let measure_pt = 249.6; // Clifford's own measure, measured over 148 pages
    let width_pt = 0.45 * measure_pt;

    let pad = 0.14;
    let view = (cx - a - pad, -b - pad, cx + a + pad, b + pad);
    let mut fig = Figure::new(width_pt, view);

    // The orbit itself: primary construction, so solid.
    fig.push(Item::Ellipse { cx, cy: 0.0, rx: a, ry: b, stroke: Stroke::Construction });

    // The apsidal line from focus to apoapsis: auxiliary, so dashed.
    fig.push(Item::Polyline {
        pts: vec![(0.0, 0.0), (apo, 0.0)],
        stroke: Stroke::Auxiliary,
    });

    // Focus and test mass. The paper draws the focus at twice the radius of
    // the test mass (0.028 against 0.016); that ratio is kept.
    fig.push(Item::Dot { cx: 0.0, cy: 0.0, scale: 1.0 });
    fig.push(Item::Dot { cx: apo, cy: 0.0, scale: 0.57 });

    // Lettering in Clifford's idiom: single italic letters, words in the caption.
    fig.push(Item::Label {
        x: 0.0,
        y: 0.0,
        text: "o".into(),
        anchor: Anchor::SouthWest,
    });
    fig.push(Item::Label {
        x: apo,
        y: 0.0,
        text: "a".into(),
        anchor: Anchor::SouthEast,
    });

    let spec = Spec::clifford_1878();
    print!("{}", fig.to_tikz(&spec));

    eprintln!("--- derived from the measured specification ---");
    eprintln!("body            {:.2} pt", spec.body_pt);
    eprintln!("stroke          {:.3} pt", spec.stroke_pt());
    let (d, g) = spec.dash_pt();
    eprintln!("dash / gap      {:.2} / {:.2} pt   duty {:.3}", d, g, d / (d + g));
    eprintln!("label           {:.1} pt", spec.label_pt());
    eprintln!("figure width    {:.1} pt = {:.3} of the measure", width_pt, width_pt / measure_pt);
}
