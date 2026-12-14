//! Shared fixture list for the `measure_cells` and `summary_sheet`
//! example binaries. Lives in a subdirectory so Cargo doesn't treat it
//! as an example itself; both examples include it via
//! `#[path = "common/fixtures.rs"] mod fixtures;`.

pub struct Fixture {
    /// Stable slug used as the lookup key in cell-sizes.toml and as
    /// the per-fixture PNG filename.
    pub id: &'static str,
    /// Human-readable description.
    pub label: &'static str,
    /// typst expression calling a problem component. Evaluates to a
    /// layout element; the per-tool preamble imports the components.
    pub snippet: &'static str,
}

// Vertical and long-division take an explicit `width`; their internal
// grids use a 1fr column that collapses to 0 under `width: auto`, so
// we pass widths matching document.rs's current formula. Components
// without a `width` parameter size themselves naturally.
//
// Vertical widths:   max(2.2, max_digits * 0.55 + 0.6) cm
// Long-div widths:   max(3.0, max_digits * 0.6  + 1.2) cm
pub const FIXTURES: &[Fixture] = &[
    // --- addition (vertical-stack primitive) ---
    Fixture { id: "addition-basic-d2-op2-blank",  label: "addition 2-digit × 2-operand (blank)",  snippet: r#"addition-basic-problem((12, 34, 46),          opts: (operator: [#sym.plus], width: 2.2cm,  answer-rows: 1))"# },
    Fixture { id: "addition-basic-d3-op2-blank",  label: "addition 3-digit × 2-operand (blank)",  snippet: r#"addition-basic-problem((123, 456, 579),       opts: (operator: [#sym.plus], width: 2.25cm, answer-rows: 1))"# },
    Fixture { id: "addition-basic-d4-op2-blank",  label: "addition 4-digit × 2-operand (blank)",  snippet: r#"addition-basic-problem((1234, 5678, 6912),    opts: (operator: [#sym.plus], width: 2.8cm,  answer-rows: 1))"# },
    Fixture { id: "addition-basic-d5-op2-blank",  label: "addition 5-digit × 2-operand (blank)",  snippet: r#"addition-basic-problem((12345, 67890, 80235), opts: (operator: [#sym.plus], width: 3.35cm, answer-rows: 1))"# },
    Fixture { id: "addition-basic-d2-op3-blank",  label: "addition 2-digit × 3-operand (blank)",  snippet: r#"addition-basic-problem((12, 34, 56, 102),     opts: (operator: [#sym.plus], width: 2.2cm,  answer-rows: 1))"# },
    Fixture { id: "addition-basic-d3-op2-worked", label: "addition 3-digit × 2-operand (worked)", snippet: r#"addition-basic-problem((123, 456, 579),       mode: "worked", opts: (operator: [#sym.plus], width: 2.25cm, answer-rows: 1))"# },

    // --- multiplication (vertical-stack primitive; answer-rows = N+1 partials+sum) ---
    Fixture { id: "multiplication-basic-d2x2-blank", label: "multiplication 2×2-digit (blank)", snippet: r#"multiplication-basic-problem((23, 45, 1035),   opts: (operator: [#sym.times], width: 2.8cm,  answer-rows: 3))"# },
    Fixture { id: "multiplication-basic-d3x2-blank", label: "multiplication 3×2-digit (blank)", snippet: r#"multiplication-basic-problem((123, 45, 5535),  opts: (operator: [#sym.times], width: 3.35cm, answer-rows: 3))"# },
    Fixture { id: "multiplication-basic-d3x3-blank", label: "multiplication 3×3-digit (blank)", snippet: r#"multiplication-basic-problem((123, 456, 56088),opts: (operator: [#sym.times], width: 3.9cm, answer-rows: 4))"# },
    Fixture { id: "multiplication-basic-d2x1-grid", label: "multiplication 2×1-digit, grid (blank)", snippet: r#"multiplication-basic-problem((99, 9, 891),     opts: (operator: [#sym.times], width: 2.25cm,  answer-rows: 1, grid: true, grid-cols: 4))"# },
    Fixture { id: "multiplication-basic-d2x2-grid", label: "multiplication 2×2-digit, grid (blank)", snippet: r#"multiplication-basic-problem((99, 99, 9801),   opts: (operator: [#sym.times], width: 2.8cm,  answer-rows: 3, grid: true, grid-cols: 5))"# },
    Fixture { id: "multiplication-basic-d3x2-grid", label: "multiplication 3×2-digit, grid (blank)", snippet: r#"multiplication-basic-problem((999, 99, 98901),  opts: (operator: [#sym.times], width: 3.35cm,  answer-rows: 3, grid: true, grid-cols: 6))"# },
    Fixture { id: "multiplication-basic-d3x3-grid", label: "multiplication 3×3-digit, grid (blank)", snippet: r#"multiplication-basic-problem((999, 999, 998001),opts: (operator: [#sym.times], width: 3.9cm,  answer-rows: 4, grid: true, grid-cols: 7))"# },
    Fixture { id: "multiplication-basic-d4x4-grid", label: "multiplication 4×4-digit, grid (blank)", snippet: r#"multiplication-basic-problem((9999, 9999, 99980001),opts: (operator: [#sym.times], width: 5.0cm,  answer-rows: 5, grid: true, grid-cols: 9))"# },

    // --- long division (answer-rows = ~2 × dividend digits) ---
    Fixture { id: "division-long-d2-blank", label: "long division, 2-digit dividend (blank)", snippet: r#"division-long-problem((96, 4, 24),     opts: (width: 3.0cm, answer-rows: 4))"# },
    Fixture { id: "division-long-d3-blank", label: "long division, 3-digit dividend (blank)", snippet: r#"division-long-problem((375, 5, 75),    opts: (width: 3.0cm, answer-rows: 6))"# },
    Fixture { id: "division-long-d4-blank", label: "long division, 4-digit dividend (blank)", snippet: r#"division-long-problem((8192, 8, 1024), opts: (width: 3.6cm, answer-rows: 8))"# },

    // --- long division, equation layout (`852 : 4 = 213`, working below) ---
    // Worst case per digit count: the first digit already fits the
    // divisor, so every digit gets a step, and the quotient is as long
    // as the dividend. Remainder variants reserve the widest suffix
    // (`rest 8`, the Norwegian prefix — longer than `r=`), so one size
    // fits every locale.
    Fixture { id: "division-equation-d2", label: "long division equation, 2-digit dividend", snippet: r#"division-equation-problem((96, 4, 24),       opts: (operator: [#sym.colon]))"# },
    Fixture { id: "division-equation-d3", label: "long division equation, 3-digit dividend", snippet: r#"division-equation-problem((852, 4, 213),     opts: (operator: [#sym.colon]))"# },
    Fixture { id: "division-equation-d4", label: "long division equation, 4-digit dividend", snippet: r#"division-equation-problem((8192, 8, 1024),   opts: (operator: [#sym.colon]))"# },
    Fixture { id: "division-equation-d2-rem", label: "long division equation, 2-digit dividend, remainder", snippet: r#"division-equation-problem((97, 4, 24),   opts: (operator: [#sym.colon], reserve-remainder: true, remainder-prefix: "rest\u{a0}"))"# },
    Fixture { id: "division-equation-d3-rem", label: "long division equation, 3-digit dividend, remainder", snippet: r#"division-equation-problem((853, 4, 213),  opts: (operator: [#sym.colon], reserve-remainder: true, remainder-prefix: "rest\u{a0}"))"# },
    Fixture { id: "division-equation-d4-rem", label: "long division equation, 4-digit dividend, remainder", snippet: r#"division-equation-problem((9825, 6, 1637), opts: (operator: [#sym.colon], reserve-remainder: true, remainder-prefix: "rest\u{a0}"))"# },

    // --- simple division, equation layout (horizontal-inline primitive) ---
    Fixture { id: "division-drill-d2x1", label: "simple division equation, 2-digit dividend", snippet: r#"division-drill-problem((56, 7, 8),   opts: (operator: [#sym.colon]))"# },
    Fixture { id: "division-drill-d3x1", label: "simple division equation, 3-digit dividend", snippet: r#"division-drill-problem((108, 9, 12), opts: (operator: [#sym.colon]))"# },

    // --- multiplication drill (horizontal-inline primitive) ---
    Fixture { id: "multiplication-drill-d1x1", label: "multiplication drill 1×1-digit (mult table)", snippet: r#"multiplication-drill-problem((7, 3, 21),  opts: (operator: [#sym.times]))"# },
    Fixture { id: "multiplication-drill-d2x1", label: "multiplication drill 2×1-digit",              snippet: r#"multiplication-drill-problem((12, 7, 84), opts: (operator: [#sym.times]))"# },

    // --- fraction multiplication ---
    Fixture { id: "fraction-multiplication-unit-d2",     label: "fraction multiplication (unit, 2-digit whole)",     snippet: r#"fraction-multiplication-problem((12, 1, 2), opts: (operator: [#sym.times]))"# },
    Fixture { id: "fraction-multiplication-non-unit-d2", label: "fraction multiplication (non-unit, 2-digit whole)", snippet: r#"fraction-multiplication-problem((15, 2, 3), opts: (operator: [#sym.times]))"# },
    // --- fraction addition / subtraction (one component) ---
    // Worst case under MAX_COMMON_DENOMINATOR = 36: two-digit numerators
    // in the rewrite (33/36 + 32/36) and a mixed-number answer.
    Fixture { id: "fraction-addition-worst",    label: "fraction addition (unrelated denominators, 36ths)", snippet: r#"fraction-addition-problem((11, 12, 8, 9, 1, 29, 36), mode: "worked", opts: (operator: [#sym.plus]))"# },
    Fixture { id: "fraction-addition-same-den", label: "fraction addition (same denominator, 2 rows)",      snippet: r#"fraction-addition-problem((11, 12, 7, 12, 1, 1, 2), mode: "worked", opts: (operator: [#sym.plus], rows: 2))"# },
    // --- fraction ↔ decimal ↔ percent ---
    // Widest values the generator allows, Norwegian notation (" %").
    Fixture { id: "fraction-conversion-widest", label: "fraction/decimal/percent (2 39/40 = 2,975 = 297,5 %)", snippet: r#"fraction-conversion-problem((119, 40, 0, 2975, 3, 2975, 1), mode: "worked", opts: (decimal-sep: ",", percent-suffix: "\u{a0}%"))"# },
    // --- decimal multiplication (vertical-stack, widened points) ---
    Fixture { id: "decimal-multiply-d1x1-blank", label: "decimal multiply 2.5 × 3 (blank)", snippet: r#"decimal-multiply-problem((25, 3, 75), opts: (operator: [#sym.times], width: 2.8cm, decimal-places: (1, 0, 1), answer-rows: 1))"# },
    Fixture { id: "decimal-multiply-d2x2-blank", label: "decimal multiply 9.9 × 9.9 (blank)", snippet: r#"decimal-multiply-problem((99, 99, 9801), opts: (operator: [#sym.times], width: 3.6cm, decimal-places: (1, 1, 2), answer-rows: 3))"# },
    // --- greatest common divisor (factor lists sized to the longest allowed) ---
    Fixture { id: "gcf-widest", label: "GCF (SFF(60, 96) = 12, worked)", snippet: r#"gcf-problem((60, 96, 12), mode: "worked", opts: (label: "SFF"))"# },
    // --- factor pairs (height grows with the reserved pair rows) ---
    Fixture { id: "factor-pairs-rows2", label: "factor pairs, 2 rows (9, worked)", snippet: r#"factor-pairs-problem((9,), mode: "worked", opts: (operator: [#sym.dot.op], rows: 2))"# },
    Fixture { id: "factor-pairs-rows4", label: "factor pairs, 4 rows (24, worked)", snippet: r#"factor-pairs-problem((24,), mode: "worked", opts: (operator: [#sym.dot.op], rows: 4))"# },
    Fixture { id: "factor-pairs-rows6", label: "factor pairs, 6 rows (100, worked)", snippet: r#"factor-pairs-problem((100,), mode: "worked", opts: (operator: [#sym.dot.op], rows: 6))"# },
    // --- prime factorization (room for the biggest tree, 64 / 96) ---
    Fixture { id: "prime-factors-widest", label: "prime factors (96 = 2·2·2·2·2·3, worked)", snippet: r#"prime-factors-problem((96,), mode: "worked", opts: (operator: [#sym.dot.op]))"# },
    // --- percent of a number ---
    // --- angles in a triangle (one full-width row; every mode measures
    // the same, since the worked sums are reserved hidden). The block
    // is the row's content width: 18cm less the separator inset. ---
    Fixture { id: "triangle-angles-worked", label: "triangle angles (115° + 40°, 180° − 155° = 25°, worked)", snippet: r#"block(width: 17.3cm, geometry-triangle-angles-problem((115, 40, 25, 2, 0, 0), mode: "worked"))"# },
    Fixture { id: "line-angles-worked", label: "line angles (180° − 128° = 52°, worked)", snippet: r#"block(width: 17.3cm, geometry-line-angles-problem((52, 128, 0, 0), mode: "worked"))"# },
    // --- powers: worked cells at the widest pair each preset allows
    // (`powers::widest`); `powers::cell_size_cm` reproduces these. ---
    Fixture { id: "powers-level-1", label: "powers 4⁴ (level 1 widest, worked)", snippet: r#"powers-problem((4, 4, 256), mode: "worked", opts: (widest: (4, 4), widest-power: (4, 4)))"# },
    Fixture { id: "powers-level-2", label: "powers 8⁵ (level 2 widest, worked)", snippet: r#"powers-problem((8, 5, 32768), mode: "worked", opts: (widest: (8, 5), widest-power: (8, 5)))"# },
    Fixture { id: "powers-ten-factors", label: "powers 3¹⁰ (ten factors, worked)", snippet: r#"powers-problem((3, 10, 59049), mode: "worked", opts: (widest: (3, 10), widest-power: (3, 10)))"# },
    // --- binary to decimal: worked, all-ones (the widest sum) ---
    Fixture { id: "binary-to-decimal-4", label: "binary to decimal 1111 (4 places, worked)", snippet: r#"binary-to-decimal-problem((15,), mode: "worked", opts: (bits: 4))"# },
    Fixture { id: "binary-to-decimal-8", label: "binary to decimal 11111111 (8 places, worked)", snippet: r#"binary-to-decimal-problem((255,), mode: "worked", opts: (bits: 8))"# },
    Fixture { id: "binary-to-decimal-8-place-values", label: "binary to decimal 11111111 (8 places, place values, worked)", snippet: r#"binary-to-decimal-problem((255,), mode: "worked", opts: (bits: 8, place-values: true))"# },
    Fixture { id: "percent-of-widest", label: "percent of (99 % av 999 = 989,01)", snippet: r#"percent-of-problem((99, 999, 98901, 2), mode: "worked", opts: (operator: [#sym.dot.op], percent-suffix: "\u{a0}%", of: "av", decimal-sep: ","))"# },

    // --- algebra two-step ---
    Fixture { id: "algebra-two-step-small-form0", label: "algebra two-step (small, form 0)", snippet: r#"algebra-two-step-problem((4, 5, 4, 21, 0),    opts: (operator: [#sym.dot.op]))"# },
    Fixture { id: "algebra-two-step-large-form0", label: "algebra two-step (large, form 0)", snippet: r#"algebra-two-step-problem((12, 87, 3, 123, 0), opts: (operator: [#sym.dot.op]))"# },

    // --- algebra one-step ---
    // data = (form, p, x-val, c). One sample per form to exercise both
    // operators (mult-operator + div-operator) and the widest LHS.
    Fixture { id: "algebra-one-step-add",      label: "algebra one-step (add, x + b = c)",   snippet: r#"algebra-one-step-problem((0, 7, 5, 12),    opts: (mult-operator: [#sym.dot.op], div-operator: [#sym.div]))"# },
    Fixture { id: "algebra-one-step-multiply", label: "algebra one-step (mul, a · x = c)",   snippet: r#"algebra-one-step-problem((2, 5, 6, 30),    opts: (mult-operator: [#sym.dot.op], div-operator: [#sym.div]))"# },
    Fixture { id: "algebra-one-step-divide",   label: "algebra one-step (div, x ÷ a = c)",   snippet: r#"algebra-one-step-problem((3, 6, 24, 4),    opts: (mult-operator: [#sym.dot.op], div-operator: [#sym.div]))"# },
    Fixture { id: "algebra-one-step-large",    label: "algebra one-step (large, x + 99 = c)", snippet: r#"algebra-one-step-problem((0, 99, 50, 149), opts: (mult-operator: [#sym.dot.op], div-operator: [#sym.div]))"# },
];

/// Preamble with the typst imports every fixture needs, plus a
/// caller-supplied additional preamble line (e.g. page/text setup).
pub fn preamble() -> &'static str {
    r##"#import "/lib/problems/addition/basic.typ": addition-basic-problem
#import "/lib/problems/multiplication/basic.typ": multiplication-basic-problem
#import "/lib/problems/multiplication/drill.typ": multiplication-drill-problem
#import "/lib/problems/division/long.typ": division-long-problem
#import "/lib/problems/division/equation.typ": division-equation-problem
#import "/lib/problems/division/drill.typ": division-drill-problem
#import "/lib/problems/fraction/multiplication.typ": fraction-multiplication-problem
#import "/lib/problems/fraction/addition.typ": fraction-addition-problem
#import "/lib/problems/fraction/conversion.typ": fraction-conversion-problem
#import "/lib/problems/percent/of.typ": percent-of-problem
#import "/lib/problems/geometry/triangle-angles.typ": geometry-triangle-angles-problem
#import "/lib/problems/geometry/line-angles.typ": geometry-line-angles-problem
#import "/lib/problems/powers/powers.typ": powers-problem
#import "/lib/problems/binary/to-decimal.typ": binary-to-decimal-problem
#import "/lib/problems/factors/gcf.typ": gcf-problem
#import "/lib/problems/factors/pairs.typ": factor-pairs-problem
#import "/lib/problems/factors/prime.typ": prime-factors-problem
#import "/lib/problems/decimal/multiply.typ": decimal-multiply-problem
#import "/lib/problems/algebra/two-step.typ": algebra-two-step-problem
#import "/lib/problems/algebra/one-step.typ": algebra-one-step-problem
#import "/lib/problems/shared.typ": body-font
"##
}

/// Small fixed padding applied around every rendered problem. Gives
/// content breathing room against its container border and makes the
/// padding behavior consistent across components. Applied at display
/// time until the components self-pad (LAYOUT_REFACTOR step 3).
pub const CELL_PADDING_CM: f32 = 0.15;

/// Wrap a raw component-call snippet in the standard cell padding.
/// Returns a typst expression that evaluates to the padded content.
pub fn padded(snippet: &str) -> String {
    format!("pad({}cm, {})", CELL_PADDING_CM, snippet)
}

/// Ceil to the next 0.1cm (1mm) so declared cell sizes carry a small
/// safety margin over the measured natural size. Shared by both the
/// measurement tool and the summary sheet renderer.
pub fn ceil_mm(x: f32) -> f32 {
    (x * 10.0).ceil() / 10.0
}
