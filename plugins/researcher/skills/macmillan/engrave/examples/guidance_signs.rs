//! Figure 1 of *The order structure of the two-particle guidance flow*
//! (`~/Desktop/bohm-chsh/papers/guidance-order-structure/`), redrawn in the
//! house style from the paper's own data.
//!
//! The original is a matplotlib heatmap: four panels of a signed field on the
//! configuration plane, a blue-white-orange diverging map over the signed
//! cube root of the magnitude, with the caption stating that "sign rather
//! than size is legible" is the point. In the vocabulary measured from Byrne
//! a sign is a spot ink: **red where the field is positive, blue where
//! negative, paper where its magnitude is at or below the caption's floor of
//! `1e-6`.** Magnitude is not drawn; the caption reports the ranges.
//!
//! Each panel: the sign fills, then the dashed axes through zero in the
//! measured dash, then the square frame in the ordinary stroke, tick labels
//! at `-2, 0, 2` and the panel letter in the figure italic. The four panels
//! sit two by two at the full measure, as the original sits at the REVTeX
//! column width.
//!
//! Data layout, from `fig1.py`: `d[i][j]` with `i` along `z_1` and `j` along
//! `z_2`, 200 x 200 over `[-6, 6]^2`, `imshow(v.T, origin="lower")`.
//!
//! Run from the paper directory, which holds the four CSV files:
//!
//! ```text
//! cargo run --release -q -p engrave --example guidance_signs \
//!     --manifest-path ~/Desktop/riemann/Cargo.toml > fig1-clifford.tex
//! ```

use engrave::{Anchor, Figure, Grid, Ink, Item, Spec, Stroke};
use std::fs;

const HALF: f64 = 6.0;
const FLOOR: f64 = 1e-6;

fn load(path: &str) -> Grid {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let rows: Vec<Vec<f64>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(|v| v.trim().parse::<f64>().expect("number")).collect())
        .collect();
    let nx = rows.len();
    let ny = rows[0].len();
    let mut values = vec![0.0; nx * ny];
    for (i, r) in rows.iter().enumerate() {
        assert_eq!(r.len(), ny, "{path}: ragged row {i}");
        for (j, v) in r.iter().enumerate() {
            values[i * ny + j] = *v;
        }
    }
    Grid { nx, ny, values, extent: (-HALF, -HALF, HALF, HALF) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(String::as_str).unwrap_or(".");
    let panels = [
        ("fig1-dv1dtau.csv", "(a)"),
        ("fig1-dv2dtau.csv", "(b)"),
        ("fig1-offdiag-lo.csv", "(c)"),
        ("fig1-offdiag-hi.csv", "(d)"),
    ];

    // Layout in figure units: each panel is 12 units square (the data's own
    // extent), with a gutter of 3 units for the tick labels between them and
    // a margin below and left for the outer labels.
    let side = 2.0 * HALF;
    let gutter = 3.0;
    let margin = 2.2;
    let total = 2.0 * side + gutter;
    let measure_pt = 249.6; // Clifford's measure, measured over 148 pages
    let view = (-margin, -margin, total, total + 1.6);
    let mut fig = Figure::new(measure_pt, view);

    for (k, (file, letter)) in panels.iter().enumerate() {
        let grid = load(&format!("{dir}/{file}"));
        let col = (k % 2) as f64;
        let row = 1.0 - (k / 2) as f64; // (a),(b) on the upper row
        let ox = col * (side + gutter);
        let oy = row * (side + gutter);
        let shift = |(x0, y0, x1, y1): (f64, f64, f64, f64)| {
            (x0 + HALF + ox, y0 + HALF + oy, x1 + HALF + ox, y1 + HALF + oy)
        };
        let (pos, neg) = grid.sign_regions(FLOOR);
        let n_pos = pos.len();
        let n_neg = neg.len();
        fig.push(Item::Fill { rects: pos.into_iter().map(shift).collect(), ink: Ink::Red });
        fig.push(Item::Fill { rects: neg.into_iter().map(shift).collect(), ink: Ink::Blue });

        // axes through zero, dashed
        fig.push(Item::Polyline {
            pts: vec![(ox, oy + HALF), (ox + side, oy + HALF)],
            stroke: Stroke::Auxiliary,
        });
        fig.push(Item::Polyline {
            pts: vec![(ox + HALF, oy), (ox + HALF, oy + side)],
            stroke: Stroke::Auxiliary,
        });
        // frame
        fig.push(Item::Polyline {
            pts: vec![(ox, oy), (ox + side, oy), (ox + side, oy + side), (ox, oy + side), (ox, oy)],
            stroke: Stroke::Construction,
        });
        // panel letter, above left
        fig.push(Item::Label {
            x: ox,
            y: oy + side + 0.25,
            text: letter.to_string(),
            anchor: Anchor::NorthEast,
        });
        // tick labels: along the bottom for the lower row, along the left
        // for the left column, as the original
        if row == 0.0 {
            for t in [-2.0, 0.0, 2.0] {
                fig.push(Item::Label {
                    x: ox + HALF + t,
                    y: oy - 0.25,
                    text: format!("{}", t as i64).replace('-', "\\textminus"),
                    anchor: Anchor::South,
                });
            }
            fig.push(Item::Label {
                x: ox + HALF,
                y: oy - 1.6,
                text: "$z_1$".into(),
                anchor: Anchor::South,
            });
        }
        if col == 0.0 {
            for t in [-2.0, 0.0, 2.0] {
                fig.push(Item::Label {
                    x: ox - 0.25,
                    y: oy + HALF + t,
                    text: format!("{}", t as i64).replace('-', "\\textminus"),
                    anchor: Anchor::West,
                });
            }
            fig.push(Item::Label {
                x: ox - 1.7,
                y: oy + HALF,
                text: "$z_2$".into(),
                anchor: Anchor::West,
            });
        }
        eprintln!("{file}: {n_pos} red rectangles, {n_neg} blue rectangles");
    }

    print!("{}", fig.to_tikz(&Spec::clifford_1878()));
}
