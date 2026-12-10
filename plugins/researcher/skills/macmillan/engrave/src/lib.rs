//! Line figures in the manner of Clifford's *Elements of Dynamic* (Macmillan,
//! 1878), emitted as PGF/TikZ for inclusion in a LaTeX document.
//!
//! Every constant in this crate is a ratio taken from measurements of the 1878
//! printing, recorded with provenance in `macmillan-1870s.md (the macmillan skill)`.
//! Nothing here is a stylistic choice by the author of this crate; where a
//! quantity was not measured, it is named as unmeasured rather than invented.
//!
//! # Why ratios rather than absolute points
//!
//! The scans on disk are cropped inside the leaf, so the trim size of the 1878
//! book is not recoverable and no absolute margin is known. What is measurable
//! is the text block, the body size, and every figure quantity relative to
//! them. The ratios therefore survive not knowing the trim, and a caller
//! supplies only the body size of the document being set.
//!
//! # The line vocabulary
//!
//! Three weights and nothing else, all measured: an ordinary solid stroke for
//! the construction, a dashed stroke for projections and auxiliary lines, and
//! a heavier solid stroke for emphasis (book p.135 draws the two representative
//! lines of a pair of spins at about 1.7 times the ordinary weight). No
//! arrowheads, no fill except small marker dots, no hatching or stipple
//! anywhere in the volume.
//!
//! # Colour
//!
//! The Clifford facsimile carries no colour, so the inks come from Byrne's
//! *Elements of Euclid* (Pickering 1847, printed by Whittingham): four
//! woodblock inks measured as transmittances over that book's paper and
//! applied to this setting's. They are flat opaque spot colours -- vermilion
//! and chrome yellow are opaque pigments -- and the printer never overprinted
//! them, so neither does this crate: a fill is one ink, and a signed field is
//! red where positive, blue where negative, paper where it is nothing. There
//! is no continuous scale in this vocabulary.
//!
//! # The hand-cut line
//!
//! The strokes of the original were cut, not plotted, and the difference is
//! measurable: the ink centroid of a straight stroke wanders from the fitted
//! line by about 0.075 of the stroke width rms, correlated over about 2.2
//! stroke widths, ten times what the scan's own pixel noise produces on a
//! synthetic straight line. Every path emitted here carries that wander,
//! generated deterministically from the figure's own coordinates so a figure
//! is the same on every build.

/// Quantities derived from the body size of the surrounding text.
///
/// Field ratios are measured; see each constant's documentation for the
/// measurement and its uncertainty.
#[derive(Debug, Clone, Copy)]
pub struct Spec {
    /// Body size of the document's text, in points. Clifford's own body
    /// measured 4.49 pt x-height, implying 9.35-10.20 pt depending on the
    /// x-height/em ratio assumed, so Long Primer (10 pt).
    pub body_pt: f64,
    /// Whether paths carry the measured hand-cut wander. On by default; off
    /// gives the geometrically exact path, which is what the tests compare
    /// against and what a caller wants for a diagram that must be read
    /// against a ruler.
    pub hand_cut: bool,
}

/// Stroke width as a fraction of body size.
///
/// Measured over sixteen pages with figure regions isolated by bounding box:
/// figure line median 0.803 pt against body stem median 0.803 pt, a ratio of
/// 0.944 with standard deviation 0.201. At the scan's 401 dpi a line is 4 to 6
/// pixels, so only about three distinct widths are resolvable and most of that
/// spread is quantisation. **Figure line and body stem are the same weight to
/// within what the scan can resolve**, so the ratio used here is 1.0 and the
/// absolute follows from Clifford's 0.803 pt stem at a 10 pt body.
const STROKE_PER_BODY: f64 = 0.0803;

/// Emphasis stroke as a multiple of the ordinary stroke.
///
/// Measured on book p.135 (scan 147): the two representative lines `ab`, `cd`
/// at 7 to 8 px against 4 to 5 px for the ordinary strokes on the same
/// figure, at 401 dpi. The ratio is integer-quantised at that resolution and
/// lies between 1.4 and 2.0; 1.7 is the centre of the admissible range.
const EMPHASIS_PER_STROKE: f64 = 1.7;

/// Dash length as a fraction of body size.
///
/// Measured on page 49 of the scan (book page 37), the best-sampled figure in
/// the volume: 176 dashes, median 3.41 pt, interquartile range 17-21 px.
/// Restricted to figure regions across sixteen pages only 39 dashes were
/// found, median 6.28 pt with a much wider spread.
///
/// **Open:** whether dash length scales with figure size is unresolved. Only
/// two figures in the sixteen-page sample carried enough dashes to test it,
/// and n = 2 is not a test. The value here is the well-sampled single-figure
/// measurement; a wider survey would settle it.
const DASH_PER_BODY: f64 = 0.341;

/// Dash gap as a fraction of body size.
///
/// Measured from dash period against dash length on page 49: period 4.22 pt on
/// vertical lines over 9 lines and 61 intervals, 4.40 pt on horizontal over 12
/// lines and 82 intervals, giving a gap of 0.8 to 1.0 pt and a duty cycle of
/// 0.78 to 0.81.
///
/// **The dash is long and the gap short** -- nearly four fifths ink, unlike the
/// even 0.5 duty of a modern dashed line. This is the most distinctive single
/// quantity measured.
///
/// Dash length is a bounding-box major extent over all 176 dashes including
/// diagonals, where a bounding box overestimates, so dash length is a slight
/// over-estimate and this gap a slight under-estimate. The vertical and
/// horizontal periods, measured separately, are unaffected.
const GAP_PER_BODY: f64 = 0.09;

/// Label size as a fraction of body size.
///
/// Measured on page 49: figure label glyph height median 3.23 pt against body
/// glyph height median 4.85 pt, over 81 and 412 components respectively.
const LABEL_PER_BODY: f64 = 0.67;

/// Marker-dot radius as a fraction of body size.
///
/// **Not measured.** Clifford marks points with italic letters rather than
/// dots on the pages examined; the dot is carried here because the figure
/// being ported uses one, and it is sized to read as a point at body size
/// without competing with the lettering. Flagged so a later session does not
/// mistake it for a measurement.
const DOT_PER_BODY: f64 = 0.055;

/// Wander of the hand-cut line, rms, as a fraction of the stroke width.
///
/// Measured on thirteen straight strokes of 29 to 70 pt across three figures
/// (book pp. 10, 37, 135) at 401 dpi: perpendicular ink centroid per pixel
/// along the stroke, least-squares line fitted over the longest run free of
/// crossings, residual low-passed at 3 px. Median 0.0600 pt, IQR 0.0433 to
/// 0.0803, against 0.0062 pt for a synthetic straight line through the same
/// pipeline. Divided by the 0.803 pt stroke: 0.075. Two of the thirteen ran
/// two to three times higher, a slow bend over a long stroke; that tail is
/// not modelled.
const WOBBLE_RMS_PER_STROKE: f64 = 0.075;

/// Correlation length of the wander, as a multiple of the stroke width.
///
/// Same measurement: lag at which the wobble's autocorrelation falls to 1/e,
/// median 1.80 pt, IQR 1.26 to 2.51, against 0.90 pt for the null (which is
/// the low-pass filter's own width). Divided by the 0.803 pt stroke: 2.2.
const WOBBLE_CORR_PER_STROKE: f64 = 2.2;

impl Spec {
    /// A specification for a document set at `body_pt`.
    pub fn new(body_pt: f64) -> Self {
        Self { body_pt, hand_cut: true }
    }

    /// Clifford's own setting: a 10 pt body (Long Primer).
    pub fn clifford_1878() -> Self {
        Self::new(10.0)
    }

    /// The same specification with geometrically exact paths.
    pub fn exact(self) -> Self {
        Self { hand_cut: false, ..self }
    }

    /// Ordinary stroke width in points.
    pub fn stroke_pt(&self) -> f64 {
        self.body_pt * STROKE_PER_BODY
    }

    /// Emphasis stroke width in points.
    pub fn emphasis_pt(&self) -> f64 {
        self.stroke_pt() * EMPHASIS_PER_STROKE
    }

    /// Dash length and gap in points.
    pub fn dash_pt(&self) -> (f64, f64) {
        (self.body_pt * DASH_PER_BODY, self.body_pt * GAP_PER_BODY)
    }

    /// Label type size in points.
    pub fn label_pt(&self) -> f64 {
        self.body_pt * LABEL_PER_BODY
    }

    /// Marker-dot radius in points. See [`DOT_PER_BODY`]: not measured.
    pub fn dot_pt(&self) -> f64 {
        self.body_pt * DOT_PER_BODY
    }

    /// Rms wander of a path in points, and its correlation length in points.
    pub fn wobble_pt(&self) -> (f64, f64) {
        (
            self.stroke_pt() * WOBBLE_RMS_PER_STROKE,
            self.stroke_pt() * WOBBLE_CORR_PER_STROKE,
        )
    }
}

/// The four inks of Byrne's *Euclid*, as they print on this setting's paper.
///
/// Measured 2026-09-11 on seven pages of the 600 ppi Internet Archive scan
/// as transmittance over the paper (ink RGB divided by paper RGB, per
/// channel, at the eroded interior of every clean flat fill), then applied to
/// the Clifford paper `#f9efc8`:
///
/// ```text
/// red     T (0.974, 0.315, 0.145)  n=17   -> #f34b1d
/// yellow  T (0.982, 0.694, 0.069)  n=12   -> #f5a60e
/// blue    T (0.092, 0.280, 0.433)  n=12   -> #174357
/// black   T (0.106, 0.105, 0.072)  n=2    -> #1a190e
/// ```
///
/// Fills are flat to about 3 per cent and their edges are two to three times
/// softer than the type's. Record: `macmillan-1870s.md (the macmillan skill)`,
/// section "colour".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Red,
    Yellow,
    Blue,
    Black,
}

impl Ink {
    /// The ink on this setting's paper, 8-bit RGB.
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Ink::Red => (243, 75, 29),
            Ink::Yellow => (245, 166, 14),
            Ink::Blue => (23, 67, 87),
            Ink::Black => (26, 25, 14),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Ink::Red => "cliffred",
            Ink::Yellow => "cliffyellow",
            Ink::Blue => "cliffblue",
            Ink::Black => "cliffblack",
        }
    }
}

/// A sampled field on a rectangular grid, for sign fills.
///
/// `values[i * ny + j]` is the sample at column `i` (along x) and row `j`
/// (along y); the grid spans `extent = (x0, y0, x1, y1)` in figure
/// coordinates with cell centres at the usual half-offsets.
#[derive(Debug, Clone)]
pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    pub values: Vec<f64>,
    pub extent: (f64, f64, f64, f64),
}

impl Grid {
    /// The cells where the field is positive and where it is negative, each
    /// as a list of axis-aligned rectangles in figure coordinates, merged
    /// along rows and then across identical runs so the count stays small.
    /// Cells with `|value| <= floor` belong to neither and print as paper.
    pub fn sign_regions(&self, floor: f64) -> (Vec<(f64, f64, f64, f64)>, Vec<(f64, f64, f64, f64)>) {
        let pos = self.runs(|v| v > floor);
        let neg = self.runs(|v| v < -floor);
        (pos, neg)
    }

    fn runs(&self, keep: impl Fn(f64) -> bool) -> Vec<(f64, f64, f64, f64)> {
        let (x0, y0, x1, y1) = self.extent;
        let dx = (x1 - x0) / self.nx as f64;
        let dy = (y1 - y0) / self.ny as f64;
        // horizontal runs per row: (i_start, i_end_exclusive)
        let mut rows: Vec<Vec<(usize, usize)>> = Vec::with_capacity(self.ny);
        for j in 0..self.ny {
            let mut r = Vec::new();
            let mut i = 0;
            while i < self.nx {
                if keep(self.values[i * self.ny + j]) {
                    let a = i;
                    while i < self.nx && keep(self.values[i * self.ny + j]) {
                        i += 1;
                    }
                    r.push((a, i));
                } else {
                    i += 1;
                }
            }
            rows.push(r);
        }
        // merge identical runs on consecutive rows into one rectangle
        let mut out = Vec::new();
        let mut open: Vec<((usize, usize), usize)> = Vec::new(); // (run, j_start)
        for j in 0..=self.ny {
            let cur: Vec<(usize, usize)> = if j < self.ny { rows[j].clone() } else { Vec::new() };
            let mut next_open = Vec::new();
            for (run, js) in open.drain(..) {
                if cur.contains(&run) {
                    next_open.push((run, js));
                } else {
                    out.push((x0 + run.0 as f64 * dx, y0 + js as f64 * dy, x0 + run.1 as f64 * dx, y0 + j as f64 * dy));
                }
            }
            for run in cur {
                if !next_open.iter().any(|(r, _)| *r == run) {
                    next_open.push((run, j));
                }
            }
            open = next_open;
        }
        out
    }
}

/// The three stroke weights Clifford uses, and there are no others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stroke {
    /// Solid, ordinary weight: the primary construction.
    Construction,
    /// Dashed: projections and auxiliary lines.
    Auxiliary,
    /// Solid, heavier: the lines the figure is about.
    Emphasis,
}

impl Stroke {
    fn style(self) -> &'static str {
        match self {
            Stroke::Construction => "construction",
            Stroke::Auxiliary => "auxiliary",
            Stroke::Emphasis => "emphasis",
        }
    }
}

/// Where a label sits relative to its anchor point.
#[derive(Debug, Clone, Copy)]
pub enum Anchor {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl Anchor {
    fn tikz(self) -> &'static str {
        match self {
            Anchor::North => "south",
            Anchor::South => "north",
            Anchor::East => "west",
            Anchor::West => "east",
            Anchor::NorthEast => "south west",
            Anchor::NorthWest => "south east",
            Anchor::SouthEast => "north west",
            Anchor::SouthWest => "north east",
        }
    }
}

/// One drawable element.
#[derive(Debug, Clone)]
pub enum Item {
    /// Straight runs through the given points, in figure coordinates.
    Polyline { pts: Vec<(f64, f64)>, stroke: Stroke },
    /// A smooth curve through the given points (Catmull-Rom), in figure
    /// coordinates. For a closed curve repeat the first point at the end.
    Curve { pts: Vec<(f64, f64)>, stroke: Stroke },
    /// Axis-aligned ellipse.
    Ellipse { cx: f64, cy: f64, rx: f64, ry: f64, stroke: Stroke },
    /// Filled marker dot. Radius is a multiple of [`Spec::dot_pt`].
    Dot { cx: f64, cy: f64, scale: f64 },
    /// Label set in the document's own italic, at [`Spec::label_pt`].
    Label { x: f64, y: f64, text: String, anchor: Anchor },
    /// Flat opaque fill in one ink: axis-aligned rectangles `(x0, y0, x1, y1)`
    /// in figure coordinates, emitted as one path. Rectangles are grown by
    /// a twentieth of a point so abutting cells leave no hairline.
    Fill { rects: Vec<(f64, f64, f64, f64)>, ink: Ink },
}

/// A figure in its own coordinate space, rendered at a stated width.
#[derive(Debug, Clone)]
pub struct Figure {
    /// Width on the page, in points. Clifford's figures run a median 0.34 of
    /// the measure, with an interquartile range of 0.27 to 0.45 and only five
    /// per cent at the full measure.
    pub width_pt: f64,
    /// Extent of the figure's own coordinate space: `(x0, y0, x1, y1)`.
    pub view: (f64, f64, f64, f64),
    pub items: Vec<Item>,
}

/// A path on the page, in points, before the hand-cut wander is applied.
struct Path {
    pts: Vec<(f64, f64)>,
    closed: bool,
}

impl Path {
    /// Resample at a fixed step along arc length, keeping every vertex so
    /// corners stay sharp.
    fn resample(&self, step: f64) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        let n = self.pts.len();
        let last = if self.closed { n } else { n - 1 };
        for i in 0..last {
            let a = self.pts[i];
            let b = self.pts[(i + 1) % n];
            let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            let k = (len / step).ceil().max(1.0) as usize;
            for j in 0..k {
                let t = j as f64 / k as f64;
                out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
            }
        }
        if !self.closed {
            out.push(self.pts[n - 1]);
        }
        out
    }

    /// Displace each sample perpendicular to the local direction by a
    /// correlated Gaussian series with the given rms and correlation length.
    fn hand_cut(&self, step: f64, rms: f64, corr: f64, seed: u64) -> Vec<(f64, f64)> {
        let pts = self.resample(step);
        let n = pts.len();
        if n < 3 || rms <= 0.0 {
            return pts;
        }
        let w = correlated_noise(n, corr / step, rms, seed, self.closed);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let (p, q) = if self.closed {
                (pts[(i + n - 1) % n], pts[(i + 1) % n])
            } else {
                (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)])
            };
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let len = (dx * dx + dy * dy).sqrt();
            let (nx, ny) = if len > 0.0 { (-dy / len, dx / len) } else { (0.0, 0.0) };
            out.push((pts[i].0 + nx * w[i], pts[i].1 + ny * w[i]));
        }
        out
    }
}

/// Gaussian-filtered white noise, normalised to `rms`.
///
/// White Gaussian noise filtered by a Gaussian of standard deviation `s` has
/// autocorrelation `exp(-lag^2 / 4 s^2)`, which falls to `1/e` at `lag = 2 s`,
/// so the filter width is half the measured correlation length. The series
/// is normalised to the target rms after filtering, so the emitted rms is the
/// measured value by construction and not in expectation.
fn correlated_noise(n: usize, corr_samples: f64, rms: f64, seed: u64, periodic: bool) -> Vec<f64> {
    let s = corr_samples / 2.0;
    let half = (4.0 * s).ceil() as usize;
    let mut rng = XorShift64Star::new(seed);
    let m = if periodic { n } else { n + 2 * half };
    let white: Vec<f64> = (0..m).map(|_| rng.gaussian()).collect();
    let kernel: Vec<f64> = (0..=2 * half)
        .map(|k| {
            let d = k as f64 - half as f64;
            (-d * d / (2.0 * s * s)).exp()
        })
        .collect();
    let mut out = vec![0.0; n];
    for i in 0..n {
        let mut acc = 0.0;
        for (k, kv) in kernel.iter().enumerate() {
            let idx = if periodic {
                (i + m + k - half) % m
            } else {
                i + k
            };
            acc += kv * white[idx];
        }
        out[i] = acc;
    }
    let mean = out.iter().sum::<f64>() / n as f64;
    let var = out.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n as f64;
    let sd = var.sqrt();
    if sd > 0.0 {
        for v in out.iter_mut() {
            *v = (*v - mean) * rms / sd;
        }
    }
    out
}

/// A small deterministic generator, so a figure's wander is fixed by its
/// coordinates and the same on every build. Not a statistical-quality
/// generator and not used for anything that needs one.
struct XorShift64Star(u64);

impl XorShift64Star {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Box-Muller.
    fn gaussian(&mut self) -> f64 {
        let u1 = self.uniform().max(f64::MIN_POSITIVE);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

/// FNV-1a over the bit patterns of a path's coordinates and its index.
fn seed_for(pts: &[(f64, f64)], index: usize) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut feed = |b: u64| {
        for byte in b.to_le_bytes() {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
    };
    feed(index as u64);
    for (x, y) in pts {
        feed(x.to_bits());
        feed(y.to_bits());
    }
    h
}

/// Catmull-Rom interpolation through `pts`, `per_seg` samples per segment.
fn catmull_rom(pts: &[(f64, f64)], per_seg: usize, closed: bool) -> Vec<(f64, f64)> {
    let n = pts.len();
    if n < 2 {
        return pts.to_vec();
    }
    let at = |i: isize| -> (f64, f64) {
        if closed {
            pts[((i % n as isize) + n as isize) as usize % n]
        } else {
            pts[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let segs = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(segs * per_seg + 1);
    for i in 0..segs as isize {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for j in 0..per_seg {
            let t = j as f64 / per_seg as f64;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * ((2.0 * b) + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
        }
    }
    if !closed {
        out.push(pts[n - 1]);
    }
    out
}

impl Figure {
    pub fn new(width_pt: f64, view: (f64, f64, f64, f64)) -> Self {
        Self { width_pt, view, items: Vec::new() }
    }

    pub fn push(&mut self, item: Item) -> &mut Self {
        self.items.push(item);
        self
    }

    /// Points per unit of the figure's coordinate space.
    fn scale(&self) -> f64 {
        let (x0, _, x1, _) = self.view;
        self.width_pt / (x1 - x0)
    }

    /// The page-space path of a stroked item, or `None` for dots and labels.
    fn path(&self, item: &Item) -> Option<Path> {
        let s = self.scale();
        let px = |x: f64| (x - self.view.0) * s;
        let py = |y: f64| (y - self.view.1) * s;
        match item {
            Item::Polyline { pts, .. } if pts.len() >= 2 => Some(Path {
                pts: pts.iter().map(|(x, y)| (px(*x), py(*y))).collect(),
                closed: false,
            }),
            Item::Curve { pts, .. } if pts.len() >= 2 => {
                let closed = pts.len() >= 3 && pts.first() == pts.last();
                let src: Vec<(f64, f64)> = if closed {
                    pts[..pts.len() - 1].iter().map(|(x, y)| (px(*x), py(*y))).collect()
                } else {
                    pts.iter().map(|(x, y)| (px(*x), py(*y))).collect()
                };
                Some(Path { pts: catmull_rom(&src, 16, closed), closed })
            }
            Item::Ellipse { cx, cy, rx, ry, .. } => {
                let (rx, ry) = (rx * s, ry * s);
                let circumference = std::f64::consts::PI
                    * (3.0 * (rx + ry) - ((3.0 * rx + ry) * (rx + 3.0 * ry)).sqrt());
                let k = ((circumference / 2.0).ceil() as usize).max(24);
                let pts = (0..k)
                    .map(|i| {
                        let t = 2.0 * std::f64::consts::PI * i as f64 / k as f64;
                        (px(*cx) + rx * t.cos(), py(*cy) + ry * t.sin())
                    })
                    .collect();
                Some(Path { pts, closed: true })
            }
            _ => None,
        }
    }

    /// Emit a `tikzpicture` body.
    ///
    /// Coordinates are written in points so the figure's size on the page is
    /// fixed by `width_pt` and does not depend on TikZ's default unit. Every
    /// stroked path is emitted as a dense polyline carrying the measured
    /// hand-cut wander; the sample step is a quarter of the correlation
    /// length, so the wander is resolved and the polyline is invisible.
    pub fn to_tikz(&self, spec: &Spec) -> String {
        let s = self.scale();
        let (dash, gap) = spec.dash_pt();
        let (rms, corr) = spec.wobble_pt();
        let step = corr / 4.0;
        let mut out = String::new();

        out.push_str("% Figure in the manner of Clifford, Elements of Dynamic, Macmillan 1878.\n");
        out.push_str("% Generated by the engrave crate. Constants measured; see\n");
        out.push_str("% macmillan-1870s.md (the macmillan skill) for provenance.\n");
        out.push_str("\\begin{tikzpicture}[\n");
        out.push_str(&format!("  line width={:.3}pt,\n", spec.stroke_pt()));
        out.push_str("  line cap=round, line join=round,\n");
        out.push_str(&format!(
            "  construction/.style={{}},\n  auxiliary/.style={{dash pattern=on {:.2}pt off {:.2}pt}},\n  emphasis/.style={{line width={:.3}pt}},\n",
            dash,
            gap,
            spec.emphasis_pt()
        ));
        out.push_str(&format!(
            "  label/.style={{font=\\fontsize{{{:.1}}}{{{:.1}}}\\selectfont\\itshape, inner sep=1.2pt}}\n",
            spec.label_pt(),
            spec.label_pt() * 1.2
        ));
        out.push_str("]\n");
        let mut inks: Vec<Ink> = Vec::new();
        for item in &self.items {
            if let Item::Fill { ink, .. } = item {
                if !inks.contains(ink) {
                    inks.push(*ink);
                }
            }
        }
        for ink in inks {
            let (r, g, b) = ink.rgb();
            out.push_str(&format!("  \\definecolor{{{}}}{{RGB}}{{{},{},{}}}\n", ink.name(), r, g, b));
        }

        let px = |x: f64| (x - self.view.0) * s;
        let py = |y: f64| (y - self.view.1) * s;

        for (index, item) in self.items.iter().enumerate() {
            match item {
                Item::Polyline { stroke, .. } | Item::Curve { stroke, .. } | Item::Ellipse { stroke, .. } => {
                    let Some(path) = self.path(item) else { continue };
                    let pts = if spec.hand_cut {
                        path.hand_cut(step, rms, corr, seed_for(&path.pts, index))
                    } else {
                        path.resample(step)
                    };
                    let coords: Vec<String> = pts
                        .iter()
                        .map(|(x, y)| format!("({:.3}pt,{:.3}pt)", x, y))
                        .collect();
                    out.push_str(&format!(
                        "  \\draw[{}] plot coordinates {{{}}}{};\n",
                        stroke.style(),
                        coords.join(" "),
                        if path.closed { " -- cycle" } else { "" }
                    ));
                }
                Item::Dot { cx, cy, scale } => {
                    out.push_str(&format!(
                        "  \\fill ({:.3}pt,{:.3}pt) circle [radius={:.3}pt];\n",
                        px(*cx),
                        py(*cy),
                        spec.dot_pt() * scale
                    ));
                }
                Item::Fill { rects, ink } => {
                    if rects.is_empty() {
                        continue;
                    }
                    let grow = 0.05;
                    let parts: Vec<String> = rects
                        .iter()
                        .map(|(x0, y0, x1, y1)| {
                            format!(
                                "({:.3}pt,{:.3}pt) rectangle ({:.3}pt,{:.3}pt)",
                                px(*x0) - grow,
                                py(*y0) - grow,
                                px(*x1) + grow,
                                py(*y1) + grow
                            )
                        })
                        .collect();
                    out.push_str(&format!("  \\fill[{}] {};\n", ink.name(), parts.join(" ")));
                }
                Item::Label { x, y, text, anchor } => {
                    out.push_str(&format!(
                        "  \\node[label, anchor={}] at ({:.3}pt,{:.3}pt) {{{}}};\n",
                        anchor.tikz(),
                        px(*x),
                        py(*y),
                        text
                    ));
                }
            }
        }

        out.push_str("\\end{tikzpicture}\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Equal to within one unit in the last place of the larger operand.
    ///
    /// Not a tolerance chosen for the quantity: the products are exact in
    /// decimal and inexact only because f64 is binary, so the bound is fixed
    /// by the type and carries no information about the measurement.
    fn ulp_eq(got: f64, want: f64) -> bool {
        (got - want).abs() <= f64::EPSILON * got.abs().max(want.abs())
    }

    /// Ratios are anchored to Clifford's measured absolutes at a 10 pt body.
    ///
    /// At `body_pt = 10.0` each ratio must reproduce the measured point value
    /// it was derived from, since the ratio was defined as that value divided
    /// by 10. Failure means a constant was edited away from its measurement.
    ///
    /// *Criterion corrected once, and the reason is recorded.* The first
    /// version asserted `assert_eq!(s.stroke_pt(), 0.803)` and fired, because
    /// `10.0 * 0.0803` is `0.8029999999999999`. That is the wrong observable --
    /// exact equality of a binary product against a decimal literal is
    /// unsatisfiable regardless of whether the constant is right.
    #[test]
    fn ratios_reproduce_the_measured_absolutes_at_ten_point() {
        let s = Spec::clifford_1878();
        assert_eq!(s.body_pt, 10.0);
        assert!(ulp_eq(s.stroke_pt(), 0.803), "stroke {}", s.stroke_pt());
        let (d, g) = s.dash_pt();
        assert!(ulp_eq(d, 3.41), "dash {d}");
        assert!(ulp_eq(g, 0.9), "gap {g}");
        assert!(ulp_eq(s.label_pt(), 6.7), "label {}", s.label_pt());
        // emphasis: 0.803 * 1.7 = 1.3651, inside the measured 1.26-1.44
        assert!(ulp_eq(s.emphasis_pt(), 0.803 * 1.7), "emphasis {}", s.emphasis_pt());
    }

    /// The duty cycle is the distinctive measured quantity: dash over period,
    /// measured at 0.78 to 0.81 on page 49. This checks the encoded constants
    /// land inside the measured interval rather than at some default.
    #[test]
    fn dash_duty_cycle_matches_the_measured_interval() {
        let s = Spec::clifford_1878();
        let (d, g) = s.dash_pt();
        let duty = d / (d + g);
        assert!(
            (0.78..=0.81).contains(&duty),
            "duty {duty} outside the measured 0.78-0.81"
        );
    }

    /// The emphasis weight lands inside the measured interval 1.26 to 1.44 pt
    /// at Clifford's body, and the wobble inside its measured IQR.
    #[test]
    fn hand_cut_constants_land_inside_their_measured_intervals() {
        let s = Spec::clifford_1878();
        assert!((1.26..=1.44).contains(&s.emphasis_pt()), "emphasis {}", s.emphasis_pt());
        let (rms, corr) = s.wobble_pt();
        assert!((0.0433..=0.0803).contains(&rms), "wobble rms {rms}");
        assert!((1.26..=2.51).contains(&corr), "wobble corr {corr}");
    }

    /// Scaling is linear in body size, so a figure set at a different body
    /// keeps every proportion. Exact-value criterion: doubling the body
    /// doubles each derived quantity exactly.
    #[test]
    fn every_quantity_scales_linearly_with_body_size() {
        let a = Spec::new(10.0);
        let b = Spec::new(20.0);
        assert_eq!(b.stroke_pt(), a.stroke_pt() * 2.0);
        assert_eq!(b.emphasis_pt(), a.emphasis_pt() * 2.0);
        assert_eq!(b.label_pt(), a.label_pt() * 2.0);
        assert_eq!(b.dash_pt().0, a.dash_pt().0 * 2.0);
        assert_eq!(b.dash_pt().1, a.dash_pt().1 * 2.0);
        assert_eq!(b.wobble_pt().0, a.wobble_pt().0 * 2.0);
        assert_eq!(b.wobble_pt().1, a.wobble_pt().1 * 2.0);
    }

    /// A figure's width on the page is what the caller asked for, independent
    /// of its internal coordinate space. Exact: the rightmost coordinate of a
    /// unit-square view rendered at width W must be W.
    #[test]
    fn figure_width_is_independent_of_coordinate_space() {
        for view in [(0.0, 0.0, 1.0, 1.0), (-5.0, -5.0, 5.0, 5.0), (0.0, 0.0, 100.0, 3.0)] {
            let f = Figure::new(120.0, view);
            let s = f.scale();
            assert_eq!((view.2 - view.0) * s, 120.0);
        }
    }

    /// All three stroke styles exist, and each must reach the output. A figure
    /// carrying one of each emits exactly one path of each style.
    #[test]
    fn every_stroke_style_reaches_the_output() {
        let mut f = Figure::new(100.0, (0.0, 0.0, 1.0, 1.0));
        for (i, stroke) in [Stroke::Construction, Stroke::Auxiliary, Stroke::Emphasis].iter().enumerate() {
            let y = i as f64 * 0.3;
            f.push(Item::Polyline { pts: vec![(0.0, y), (1.0, y)], stroke: *stroke });
        }
        let t = f.to_tikz(&Spec::clifford_1878());
        assert_eq!(t.matches("\\draw[construction]").count(), 1);
        assert_eq!(t.matches("\\draw[auxiliary]").count(), 1);
        assert_eq!(t.matches("\\draw[emphasis]").count(), 1);
        assert!(t.contains("dash pattern=on 3.41pt off 0.90pt"));
    }

    /// With the hand cut off, every emitted sample of a straight polyline lies
    /// exactly on the line (a horizontal line at y = 30 pt keeps y = 30 pt at
    /// every sample). Exact-value criterion.
    #[test]
    fn exact_paths_lie_on_the_line() {
        let mut f = Figure::new(100.0, (0.0, 0.0, 1.0, 1.0));
        f.push(Item::Polyline { pts: vec![(0.0, 0.3), (1.0, 0.3)], stroke: Stroke::Construction });
        let path = f.path(&f.items[0]).unwrap();
        for (_, y) in path.resample(0.5) {
            assert_eq!(y, 30.0);
        }
    }

    /// The generated wander has the measured rms by construction, since the
    /// series is normalised after filtering. Rms of the perpendicular
    /// displacement equals `rms` to within the rounding of a 2000-term sum,
    /// checked as a relative ulp criterion scaled by the term count.
    #[test]
    fn hand_cut_wander_has_the_measured_rms_by_construction() {
        let spec = Spec::clifford_1878();
        let (rms, corr) = spec.wobble_pt();
        let mut f = Figure::new(1000.0, (0.0, 0.0, 1.0, 1.0));
        f.push(Item::Polyline { pts: vec![(0.0, 0.5), (1.0, 0.5)], stroke: Stroke::Construction });
        let path = f.path(&f.items[0]).unwrap();
        let step = corr / 4.0;
        let cut = path.hand_cut(step, rms, corr, 7);
        let n = cut.len() as f64;
        let mean = cut.iter().map(|p| p.1 - 500.0).sum::<f64>() / n;
        let var = cut.iter().map(|p| (p.1 - 500.0 - mean).powi(2)).sum::<f64>() / n;
        let got = var.sqrt();
        assert!(
            (got - rms).abs() <= f64::EPSILON * n * rms,
            "rms {got} against {rms}"
        );
    }

    /// Each ink's RGB is the measured transmittance applied to the measured
    /// paper, rounded: red (249.4, 239.3, 200.3) x (0.974, 0.315, 0.145) =
    /// (242.9, 75.4, 29.0). Exact-value criterion on the rounded integers.
    #[test]
    fn inks_are_the_measured_transmittances_on_the_measured_paper() {
        let paper = [249.4_f64, 239.3, 200.3];
        let t = [
            (Ink::Red, [0.974, 0.315, 0.145]),
            (Ink::Yellow, [0.982, 0.694, 0.069]),
            (Ink::Blue, [0.092, 0.280, 0.433]),
            (Ink::Black, [0.106, 0.105, 0.072]),
        ];
        for (ink, tr) in t {
            let want = (
                (paper[0] * tr[0]).round() as u8,
                (paper[1] * tr[1]).round() as u8,
                (paper[2] * tr[2]).round() as u8,
            );
            assert_eq!(ink.rgb(), want, "{ink:?}");
        }
    }

    /// Sign regions of a 4 x 3 grid: left half positive, right half negative,
    /// one cell at the floor belonging to neither. The merged rectangles must
    /// cover exactly those cells, checked cell by cell against the grid.
    #[test]
    fn sign_regions_cover_exactly_the_signed_cells() {
        let nx = 4;
        let ny = 3;
        let mut values = vec![0.0; nx * ny];
        for i in 0..nx {
            for j in 0..ny {
                values[i * ny + j] = if i < 2 { 1.0 } else { -1.0 };
            }
        }
        values[1 * ny + 1] = 0.0; // paper cell inside the positive half
        let g = Grid { nx, ny, values: values.clone(), extent: (0.0, 0.0, 4.0, 3.0) };
        let (pos, neg) = g.sign_regions(1e-9);
        let covered = |rects: &Vec<(f64, f64, f64, f64)>, i: usize, j: usize| {
            let (cx, cy) = (i as f64 + 0.5, j as f64 + 0.5);
            rects.iter().filter(|(x0, y0, x1, y1)| cx > *x0 && cx < *x1 && cy > *y0 && cy < *y1).count()
        };
        for i in 0..nx {
            for j in 0..ny {
                let v = values[i * ny + j];
                assert_eq!(covered(&pos, i, j), usize::from(v > 0.0), "pos cell {i},{j}");
                assert_eq!(covered(&neg, i, j), usize::from(v < 0.0), "neg cell {i},{j}");
            }
        }
        // the negative half is one rectangle, not six cells
        assert_eq!(neg.len(), 1);
    }

    /// The wander is fixed by the figure's coordinates: two builds of the same
    /// figure are byte-identical, and a figure whose coordinates differ gets a
    /// different wander.
    #[test]
    fn hand_cut_is_deterministic_in_the_coordinates() {
        let build = |x1: f64| {
            let mut f = Figure::new(100.0, (0.0, 0.0, 1.0, 1.0));
            f.push(Item::Polyline { pts: vec![(0.0, 0.0), (x1, 1.0)], stroke: Stroke::Construction });
            f.to_tikz(&Spec::clifford_1878())
        };
        assert_eq!(build(1.0), build(1.0));
        assert_ne!(build(1.0), build(0.9));
    }
}
