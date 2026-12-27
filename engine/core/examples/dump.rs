// For the proofs: every glyph of a font as numbers (width, corners, area), to compare with CoreText.  dump FONT INDEX [WEIGHT]
use fontgraft_core::{font::Font, outline::{walk, Way}};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let f = match Font::open(std::sync::Arc::new(std::fs::read(&a[1]).unwrap()), a[2].parse().unwrap()) { Ok(f) => f, Err(e) => { eprintln!("{} {}", e.code, e.what); std::process::exit(3) } };
    let f = match a.get(3) { Some(w) => f.at_weight(w.parse().unwrap()).unwrap_or_else(|| std::process::exit(4)), None => f };
    let mut out = String::new();
    for g in 0..f.n {
        let Some((o, w)) = f.full(g) else { out += &format!("{g} damaged\n"); continue };
        let (mut b, mut area) = ([1e9f64, 1e9, -1e9, -1e9], 0f64);
        // A single point is no line; CoreText leaves it out.
        for l in o.lines().filter(|l| l.len() > 1) {
            let (mut x0, mut y0) = (0f64, 0f64);
            let mut start = (0f64, 0f64);
            let mut put = |x: f64, y: f64| { b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)] };
            walk(l, &mut |s| match s {
                Way::Start(x, y) => { (x0, y0) = (x as f64, y as f64); start = (x0, y0); put(x0, y0) }
                Way::Line(x, y) => { let (x, y) = (x as f64, y as f64); area += (x0 * y - x * y0) / 2.0; (x0, y0) = (x, y); put(x, y) }
                Way::Curve(a, c, x, y) => {
                    let (a, c, x, y) = (a as f64, c as f64, x as f64, y as f64);
                    area += (x0 * y - x * y0) / 2.0 + ((x0 * c - a * y0) + (a * y - x * c) - (x0 * y - x * y0)) / 3.0;
                    for (p, q, r, o) in [(x0, a, x, true), (y0, c, y, false)] {
                        let d = p - 2.0 * q + r;
                        if d != 0.0 { let t = (p - q) / d; if t > 0.0 && t < 1.0 { let v = (1.0 - t) * (1.0 - t) * p + 2.0 * (1.0 - t) * t * q + t * t * r; if o { put(v, y) } else { put(x, v) } } }
                    }
                    (x0, y0) = (x, y);
                    put(x, y)
                }
            });
            area += (x0 * start.1 - start.0 * y0) / 2.0;
        }
        if b[0] > b[2] { b = [0.0; 4]; }
        out += &format!("{g} {w} {:.1} {:.1} {:.1} {:.1} {:.0}\n", b[0], b[1], b[2], b[3], area.abs());
    }
    print!("{} {}\n{out}", f.upem, f.n);
}
