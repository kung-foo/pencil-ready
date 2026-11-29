//! Triangle drawing lab: renders the options gallery, measures the
//! worksheet cell, renders the full worksheet for each level on each
//! paper, and benchmarks a page of triangles against a page of one-step
//! algebra problems (a text-only component of similar density) in every
//! output format.
//!
//! Usage:
//!   cargo run --release --example triangle_lab -p pencil-ready-core
//!
//! Output: out/triangle-lab.{pdf,png},
//! out/triangle-angles-{L1,L2,L3,short-page}-{a4,us-letter}.pdf,
//! out/line-angles-L{1,2}-{a4,us-letter}.pdf

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use pencil_ready_core::{
    Fonts, Locale, OutputFormat, Paper, WorksheetParams, WorksheetType, compile_typst, generate, measure_typst,
};

const ITERS: usize = 30;

/// Tiny LCG so the bench varies input per iteration without pulling in
/// the generator rng.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, lo: u64, hi: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        lo + (self.0 >> 33) % (hi - lo + 1)
    }
}

fn page(import: &str, cells: Vec<String>) -> String {
    format!(
        "{import}\n#set page(paper: \"a4\", margin: 1.5cm)\n#grid(columns: 3, gutter: 1em, {})\n",
        cells.join(", ")
    )
}

const NATIVE: &str =
    "#import \"/lib/problems/geometry/triangle-angles.typ\": triangle-figure as tri";
const ALGEBRA: &str =
    "#import \"/lib/problems/algebra/one-step.typ\": algebra-one-step-problem as alg";

fn triangles(import: &str, n: usize, opts: &str, seed: u64) -> String {
    let mut r = Lcg(seed);
    let cells = (0..n)
        .map(|_| {
            let a = r.next(20, 120);
            let b = r.next(15, 165 - a);
            let c = 180 - a - b;
            format!(
                "tri((({a}, {b}, {c}), {}, {}, false), opts: {opts})",
                r.next(0, 2),
                r.next(0, 2)
            )
        })
        .collect();
    page(import, cells)
}

fn algebra(n: usize, seed: u64) -> String {
    let mut r = Lcg(seed);
    let cells = (0..n)
        .map(|_| {
            let p = r.next(2, 20);
            let x = r.next(2, 20);
            format!("alg((0, {p}, {x}, {}))", p + x)
        })
        .collect();
    page(ALGEBRA, cells)
}

fn bench(fonts: &Fonts, root: &PathBuf, label: &str, src: &dyn Fn(u64) -> String, format: OutputFormat) -> Result<()> {
    compile_typst(&src(0), format, root, fonts)?; // warm-up
    let mut times = Vec::with_capacity(ITERS);
    for i in 0..ITERS {
        let s = src(i as u64 + 1);
        typst::comemo::evict(10); // same as the server's per-request eviction
        let t = Instant::now();
        compile_typst(&s, format, root, fonts)?;
        times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!(
        "{label:<24} {:<4} median {:>6.1} ms   p90 {:>6.1} ms",
        format!("{format:?}").to_lowercase(),
        times[ITERS / 2],
        times[ITERS * 9 / 10]
    );
    Ok(())
}

fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("no repo root")
        .to_path_buf();
    let fonts = Fonts::load(&root)?;

    let gallery = std::fs::read_to_string(root.join("crates/core/examples/triangle_lab.typ"))?;
    std::fs::create_dir_all(root.join("out"))?;
    for (fmt, ext) in [(OutputFormat::Pdf, "pdf"), (OutputFormat::Png, "png")] {
        let bytes = compile_typst(&gallery, fmt, &root, &fonts)?;
        let path = root.join(format!("out/triangle-lab.{ext}"));
        std::fs::write(&path, bytes)?;
        println!("wrote {}", path.display());
    }
    println!();

    // Natural cell height per mode (content width of a separator cell).
    // `TRIANGLE_ANGLES_CELL_H` in lib.rs must be at least the tallest.
    for mode in ["blank", "worked", "answer-only"] {
        let src = format!(
            "#import \"/lib/problems/geometry/triangle-angles.typ\": geometry-triangle-angles-problem\n\
             #set page(width: auto, height: auto, margin: 0pt)\n\
             #block(width: 17.3cm, geometry-triangle-angles-problem((115, 40, 25, 2, 0, 0), mode: \"{mode}\"))\n"
        );
        let (w, h) = measure_typst(&src, &root, &fonts)?;
        println!("cell {mode:<12} {w:.2} × {h:.3} cm");
    }
    println!();

    // line-angles: every angle set the generator can give. The figure
    // asserts it fits its box, so this compiling is the check. Flipping
    // only mirrors the figure (same extents), and a degree label is
    // larger than the x, so x on the widest angle is the worst case.
    let sweep: Vec<String> = pencil_ready_core::line_angles_candidates(1)
        .into_iter()
        .chain(pencil_ready_core::line_angles_candidates(2))
        .map(|set| {
            let widest = (0..set.len()).max_by_key(|&i| set[i]).unwrap();
            let angles: Vec<String> = set.iter().map(|a| a.to_string()).collect();
            format!("line-figure(({},), {widest}, false)", angles.join(", "))
        })
        .collect();
    let src = format!(
        "#import \"/lib/problems/geometry/line-angles.typ\": line-figure\n\
         #set page(width: auto, height: auto)\n#{{ ({}).join() }}\n",
        sweep.join(", ")
    );
    compile_typst(&src, OutputFormat::Pdf, &root, &fonts)?;
    println!("line-angles: all {} figures fit their box", sweep.len());
    for (rays, paper) in [(1, Paper::A4), (1, Paper::Letter), (2, Paper::A4), (2, Paper::Letter)] {
        let params = WorksheetParams {
            worksheet: WorksheetType::LineAngles { rays },
            num_problems: 5,
            cols: 1,
            paper,
            debug: false,
            seed: Some(7),
            symbol: None,
            locale: Locale::Us,
            solve_first: true,
            grid: false,
            include_answers: true,
            student_name: None,
            instructions: None,
            share_url: None,
        };
        let ws = generate(&params, OutputFormat::Pdf, &root, &fonts)?;
        let name = format!("out/line-angles-L{rays}-{}.pdf", paper.typst_name());
        std::fs::write(root.join(&name), ws.bytes)?;
        println!("wrote {name}");
    }
    println!();

    // The three levels, as the frontend presets them, plus a 7-problem
    // sheet: a short second page and its answer key both lay out taller
    // rows, and the answer line must still sit at the bottom of each.
    for (name, step, right, n) in [("L1", 5, true, 5), ("L2", 5, false, 5), ("L3", 1, false, 5), ("short-page", 5, false, 7)] {
        for paper in [Paper::A4, Paper::Letter] {
            let params = WorksheetParams {
                worksheet: WorksheetType::TriangleAngles { step, right },
                num_problems: n,
                cols: 1,
                paper,
                debug: false,
                seed: Some(7),
                symbol: None,
                locale: Locale::Us,
                solve_first: true,
                grid: false,
                include_answers: true,
                student_name: None,
                instructions: None,
                share_url: None,
            };
            let ws = generate(&params, OutputFormat::Pdf, &root, &fonts)?;
            let name = format!("out/triangle-angles-{name}-{}.pdf", paper.typst_name());
            std::fs::write(root.join(&name), ws.bytes)?;
            println!("wrote {name}");
        }
    }
    println!();

    let auto = "(:)";
    let inside = "(label: \"inside\")";
    let cases: Vec<(&str, Box<dyn Fn(u64) -> String>)> = vec![
        ("algebra one-step ×12", Box::new(|s| algebra(12, s))),
        ("triangle · auto ×12", Box::new(|s| triangles(NATIVE, 12, auto, s))),
        ("triangle · inside ×12", Box::new(|s| triangles(NATIVE, 12, inside, s))),
        ("triangle · auto ×1", Box::new(|s| triangles(NATIVE, 1, auto, s))),
    ];
    println!("A4 page, {ITERS} iters, comemo::evict(10) per iter");
    for fmt in [OutputFormat::Pdf, OutputFormat::Svg, OutputFormat::Png] {
        for (label, src) in &cases {
            bench(&fonts, &root, label, src.as_ref(), fmt)?;
        }
    }
    Ok(())
}
