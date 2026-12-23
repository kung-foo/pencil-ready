//! pencil-ready-core: worksheet generation and typst compilation.
//!
//! Each worksheet type lives in its own module.
//! They share a common template renderer and the typst World implementation.

mod add;
mod algebra_one_step;
mod algebra_square_root;
mod algebra_two_step;
mod decimal_add;
mod decimal_mult;
mod decimal_sub;
mod div_drill;
mod divide;
mod fraction_add;
mod fraction_convert;
mod fraction_equiv;
mod fraction_mult;
mod fraction_simplify;
mod i18n;
mod meta;
mod mean;
mod mult_drill;
mod multiply;
mod order_of_ops;
mod percent_of;
mod gcf;
mod factor_pairs;
mod prime_factors;
mod rng;
mod subtract;
mod triangle_angles;
mod line_angles;
mod powers;
mod binary_to_decimal;

mod document;
mod world;

pub use fraction_equiv::MissingSlot;
pub use i18n::LocaleStrings;
pub use world::Fonts;
/// Angle sets the line-angles generator draws from; the drawing lab
/// renders them all to check each fits its box.
pub use line_angles::candidates as line_angles_candidates;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

const MAX_DIGITS: u32 = 5;
/// Upper bound on total problems across the whole worksheet (all
/// pages combined). Chosen to cover realistic teacher packets without
/// exposing a trivial DoS vector against the public server — typst
/// compile time scales roughly with problem count.
const MAX_PROBLEMS: u32 = 100;
/// Same cap for drills, which are cheaper per problem (horizontal
/// single-line) so can afford more.
const MAX_PROBLEMS_DRILL: u32 = 200;
const MAX_OPERANDS: usize = 4;

/// A digit count that can be a fixed value or a range.
///
/// `DigitRange { min: 2, max: 4 }` means each problem randomly picks
/// 2, 3, or 4 digits for that operand. When min == max, it's fixed.
///
/// In Go this would be a struct with Min/Max fields. Same here.
/// Serialized as its `Display` form ("3" or "2-4") so it round-trips
/// through JSON/query strings the same way the CLI writes it. OpenAPI
/// schema is overridden at the point of use via
/// `#[param(value_type = String)]` to avoid exposing the internal shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DigitRange {
    pub min: u32,
    pub max: u32,
}

impl TryFrom<String> for DigitRange {
    type Error = String;
    fn try_from(s: String) -> std::result::Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<DigitRange> for String {
    fn from(d: DigitRange) -> String {
        d.to_string()
    }
}

impl DigitRange {
    pub fn new(min: u32, max: u32) -> Self {
        Self { min, max }
    }

    pub fn fixed(n: u32) -> Self {
        Self { min: n, max: n }
    }

    /// Pick a random digit count in the range, then generate a random
    /// number with that many digits.
    pub fn random(&self, rng: &mut crate::rng::Rng) -> u32 {
        let d = rng.gen_range(self.min..=self.max);
        let lo = 10u32.pow(d - 1);
        let hi = 10u32.pow(d) - 1;
        rng.gen_range(lo..=hi)
    }
}

impl std::fmt::Display for DigitRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.min == self.max {
            write!(f, "{}", self.min)
        } else {
            write!(f, "{}-{}", self.min, self.max)
        }
    }
}

/// Parse "3" or "2-4" into a DigitRange.
impl std::str::FromStr for DigitRange {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if let Some((lo, hi)) = s.split_once('-') {
            let min = lo
                .parse::<u32>()
                .map_err(|e| format!("bad digit range: {e}"))?;
            let max = hi
                .parse::<u32>()
                .map_err(|e| format!("bad digit range: {e}"))?;
            if min > max {
                return Err(format!("invalid range: {min} > {max}"));
            }
            Ok(DigitRange { min, max })
        } else {
            let n = s
                .parse::<u32>()
                .map_err(|e| format!("bad digit count: {e}"))?;
            Ok(DigitRange::fixed(n))
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "none: no carries. any: unconstrained. force: every problem carries at least once. ripple: every problem has a carry chaining through 2+ columns.")]
pub enum CarryMode {
    None,
    #[default]
    Any,
    Force,
    Ripple,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "none: no borrows. no-across-zero: borrows allowed, never across a 0 digit. any: unconstrained. force: every problem borrows at least once. ripple: every problem has a borrow chaining through 2+ columns.")]
pub enum BorrowMode {
    None,
    NoAcrossZero,
    #[default]
    Any,
    Force,
    Ripple,
}

/// How the two denominators of a fraction addition / subtraction problem
/// relate. This is what sets the difficulty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "same: 3/8 + 1/8. multiple: one denominator divides the other, 1/2 + 1/4. unrelated: neither divides the other, 2/3 + 3/4. any: all of these.")]
pub enum DenominatorRelation {
    Same,
    Multiple,
    Unrelated,
    #[default]
    Any,
}

impl DenominatorRelation {
    pub(crate) fn allows(self, b: u32, d: u32) -> bool {
        match self {
            DenominatorRelation::Same => b == d,
            DenominatorRelation::Multiple => b != d && (b % d == 0 || d % b == 0),
            DenominatorRelation::Unrelated => b % d != 0 && d % b != 0,
            DenominatorRelation::Any => true,
        }
    }
}

/// Which form a fraction ↔ decimal ↔ percent problem prints; the
/// student writes the other two.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "fraction, decimal or percent: that form is printed on every problem. any: a third of the page each.")]
pub enum ConversionGiven {
    #[default]
    Any,
    Fraction,
    Decimal,
    Percent,
}

#[derive(Debug, Clone)]
pub enum WorksheetType {
    Add {
        digits: Vec<DigitRange>,
        carry: CarryMode,
        /// Binary mode: operand digit counts become **bit** counts, the
        /// operands take values in `[0, 2^d − 1]`, and the rendered
        /// numbers appear in base 2 (with leading-zero padding).
        binary: bool,
    },
    Subtract {
        digits: Vec<DigitRange>,
        borrow: BorrowMode,
    },
    Multiply {
        digits: Vec<DigitRange>,
    },
    SimpleDivision {
        max_quotient: u32,
        style: DivisionStyle,
    },
    LongDivision {
        digits: DigitRange,
        remainder: bool,
        style: DivisionStyle,
    },
    MultiplicationDrill {
        /// Which tables to drill (e.g. [2,3] or [1-10]).
        multiplicand: Vec<DigitRange>,
        /// Range of the other factor (default 1-10).
        multiplier: DigitRange,
    },
    DivisionDrill {
        /// Which divisors to drill (e.g. [2,3] or [1-10]).
        divisor: Vec<DigitRange>,
        /// Range of the quotient (default 1-10).
        max_quotient: DigitRange,
    },
    FractionMultiply {
        /// Allowed denominators (e.g. [2, 3, 4, 5, 10]).
        denominators: Vec<u32>,
        /// Whole-number range (inclusive).
        min_whole: u32,
        max_whole: u32,
        /// If true, numerator is always 1 (unit fractions only).
        unit_only: bool,
    },
    /// `a/b + c/d`, proper fractions in lowest terms, answer in
    /// simplest form. See `fraction_add.rs`.
    FractionAdd {
        /// Allowed denominators of the two operands.
        denominators: Vec<u32>,
        relation: DenominatorRelation,
    },
    /// `a/b − c/d` with a/b > c/d. Same generator as `FractionAdd`.
    FractionSubtract {
        denominators: Vec<u32>,
        relation: DenominatorRelation,
    },
    /// `3/4 = 0.75 = 75%`: one form given, two to fill in. See
    /// `fraction_convert.rs`.
    FractionDecimalPercent {
        /// Allowed denominators; each must divide 1000
        /// (`fraction_convert::ALLOWED_DENOMINATORS`).
        denominators: Vec<u32>,
        /// Allow values above 1 (below 3), written as mixed numbers.
        improper: bool,
        given: ConversionGiven,
    },
    /// `20% of 350 = ___`, whole-number answers. See `percent_of.rs`.
    PercentOf {
        /// Percents to use (1-100).
        percents: Vec<u32>,
        /// Largest base (10-1000).
        max_base: u32,
        /// Allow answers with up to two decimal places, so any percent
        /// pairs with any base. Otherwise answers are whole numbers.
        decimals: bool,
    },
    /// Every factor of a number, as factor pairs. See `factor_pairs.rs`.
    FactorPairs {
        /// Largest number (10-100); numbers come from its top two thirds.
        max_number: u32,
        /// Include primes (one pair, `1 × p`).
        primes: bool,
        /// Show only as many pair rows as each number has, as a hint.
        exact_rows: bool,
    },
    /// Prime factorization with a factor tree. See `prime_factors.rs`.
    PrimeFactors {
        /// Largest number (10-100); composites from its top two thirds.
        max_number: u32,
    },
    /// `GCF(12, 18) = ___` with room to list factors. See `gcf.rs`.
    Gcf {
        /// Largest number in a pair (10-100).
        max_number: u32,
        /// Mix in pairs whose GCF is 1.
        coprime: bool,
        /// A blank per factor instead of one line per number, so the
        /// student knows how many factors to find.
        slots: bool,
    },
    FractionSimplify {
        /// Allowed denominators of the printed fraction.
        denominators: Vec<u32>,
        /// Maximum numerator of the printed fraction. Setting it larger
        /// than the largest denominator lets improper fractions appear.
        max_numerator: u32,
        /// If true, allow numerator >= denominator (answers become mixed
        /// numbers). Default true.
        include_improper: bool,
        /// If true, allow problems whose reduced denominator collapses
        /// to 1 (answer is a pure whole number, e.g. 12/4 → 3). Default
        /// false — these feel more like division than simplification.
        include_whole: bool,
    },
    AlgebraTwoStep {
        /// Coefficient range (default 2-12).
        a_range: DigitRange,
        /// Constant range (default 1-30).
        b_range: DigitRange,
        /// Answer range (default 0-20). 0 and 1 are deliberately included.
        x_range: DigitRange,
        /// The variable glyph to solve for. Typically "x", but any string
        /// (letter, symbol, emoji) works as long as a loaded font renders it.
        variable: String,
        /// Implicit coefficient-variable juxtaposition (`4x`) when true,
        /// explicit operator (`4 · x` or `4 × x`) when false.
        implicit: bool,
        /// Randomly mix canonical (`ax + b = c`) and const-first (`b + ax = c`).
        mix_forms: bool,
    },
    AlgebraOneStep {
        /// Coefficient/divisor range used by the multiply/divide forms
        /// (default 2-10).
        a_range: DigitRange,
        /// Constant range used by the add/subtract forms (default 1-30).
        b_range: DigitRange,
        /// Answer (x) range (default 0-20).
        x_range: DigitRange,
        /// Variable glyph; same rules as `AlgebraTwoStep::variable`.
        variable: String,
        /// `x + b = c`.
        add: bool,
        /// `x − b = c` — only triples with `x ≥ b` are emitted so `c ≥ 0`.
        subtract: bool,
        /// `a · x = c`.
        multiply: bool,
        /// `x ÷ a = c` — only triples where `a` divides `x` evenly.
        divide: bool,
    },
    FractionEquiv {
        /// Allowed denominators of the base (reduced) fraction.
        denominators: Vec<u32>,
        /// Scale-factor range — the multiplier applied to produce the
        /// equivalent fraction. Min 2; max reasonable 10.
        scale: DigitRange,
        /// Which of the four slots is left blank. `Any` picks randomly.
        missing: MissingSlot,
        /// Restrict base fraction to proper fractions (num < den).
        proper_only: bool,
    },
    AlgebraSquareRoot {
        /// Constant range (default 1-30). Same shape as two-step's
        /// `b_range` so the two algebra worksheets feel uniform.
        b_range: DigitRange,
        /// Variable glyph; same rules as `AlgebraTwoStep::variable`.
        variable: String,
        /// Include `x² ± b = c` problems.
        squares: bool,
        /// Include `√x ± b = c` problems.
        roots: bool,
    },
    /// Decimal column addition. Operands and answer all share the same
    /// number of decimal places, so the printed decimal points line up
    /// column-wise. Values flow through `Sheet.problems` as scaled
    /// integers (e.g. `1.23` → `123`), and the typst component
    /// re-introduces the decimal point at render time using the
    /// `decimal-places` opt.
    DecimalAdd {
        /// Per-operand integer-part digit count (e.g. `2,2` for two
        /// 2-digit-integer operands). Length determines operand count.
        digits: Vec<DigitRange>,
        /// Decimal places shared by every operand and the answer.
        decimal_places: u32,
    },
    /// Decimal column subtraction. Always 2 operands; first is always ≥
    /// second so the answer is non-negative. Same encoding as
    /// `DecimalAdd`.
    DecimalSubtract {
        digits: Vec<DigitRange>,
        decimal_places: u32,
    },
    /// Decimal multiplication. Top operand has `decimal_places` dp, the
    /// multiplier (bottom) has `bottom_decimal_places` (0 = whole), and
    /// the answer's dp is the sum. Single answer-row layout — partial
    /// products with the dp shift come later.
    DecimalMultiply {
        /// Integer-part digit count of the top (decimal) operand.
        digits: DigitRange,
        /// Decimal places on the top operand.
        decimal_places: u32,
        /// Multiplier integer-part value range (e.g. 2..=9). Inclusive.
        /// When `bottom_decimal_places > 0` these bound the integer
        /// part; the random fractional part is drawn separately.
        multiplier_min: u32,
        multiplier_max: u32,
        /// Decimal places on the multiplier. 0 = whole number.
        bottom_decimal_places: u32,
    },
    /// Order of operations — horizontal expressions that mix additive
    /// and multiplicative operators. The level system maps a small
    /// number of presets onto these two knobs.
    OrderOfOperations {
        /// Number of operators per problem. 2 or 3.
        operations: u32,
        /// Wrap the additive sub-expression in parentheses, forcing
        /// it to evaluate first (e.g. `(a + b) × c`). Implies
        /// `operations == 2` — the additional structure is enough.
        use_parens: bool,
    },
    /// Mean (average) of a small data set — sum, then divide by the
    /// count. Problems encode `[v1..vn, sum, mean]`; see `mean.rs`.
    Mean {
        /// How many values per data set, as an inclusive range. A range
        /// (e.g. 3-4) deliberately mixes counts across the page so the
        /// student has to notice the divisor per problem.
        count: DigitRange,
        /// Digit count of each value, read as a value range: `1-2` means
        /// values in [1, 99], `3` means [100, 999].
        digits: DigitRange,
        /// Paint the pre-filled column-addition stack in blank mode. The
        /// long-division bracket is reserved either way (hidden until
        /// solved), so this doesn't change the cell footprint — only how
        /// much scaffolding the student is handed. Ignored in the
        /// open-workspace layout, which prints no scaffold at all.
        scaffold: bool,
        /// Give every value one decimal place (tenths). Values flow
        /// through `Sheet.problems` as scaled integers — `12.5` is
        /// `125` — the same encoding the decimal worksheets use, and
        /// the component re-inserts the point at render time.
        decimals: bool,
        /// Layout of the division half of the scaffold.
        style: DivisionStyle,
    },
    /// Powers: evaluate `bᵉ` by writing it out as repeated
    /// multiplication. Problems encode `[base, exponent, answer]`; see
    /// `powers.rs`.
    Powers {
        /// Base range, 0-12.
        base: DigitRange,
        /// Exponent range, 0-10. Pairs whose answer passes 999 999 are
        /// left out.
        exponent: DigitRange,
    },
    /// Binary to decimal: each digit times its power of 2, then the
    /// sum, on a printed scaffold. Problems encode `[value]`; see
    /// `binary_to_decimal.rs`.
    BinaryToDecimal {
        /// Places in the number, 2-8 (levels use 4 and 8). Every number
        /// is written with all of them (`0101`).
        bits: u32,
        /// Print each place's value (8 4 2 1) under the number.
        place_values: bool,
        /// Blank problems print only the number and room, no scaffold.
        /// Worked problems and the answer key are unchanged.
        plain: bool,
    },
    /// Angles on a straight line: rays from one point split its 180°;
    /// all angles but one are given, find x. Problems encode
    /// `[..angles, unknown, flip]`; see `line_angles.rs`.
    LineAngles {
        /// 1 (x = 180 − a) or 2 (x = 180 − (a + b)).
        rays: u32,
    },
    /// Angles in a triangle: two given, find the third. Problems encode
    /// `[a, b, c, unknown, apex, flip]`; see `triangle_angles.rs`.
    TriangleAngles {
        /// Every angle is a multiple of this (1, 5 or 10).
        step: u32,
        /// One angle is always a given 90°, labelled beside its square.
        /// Otherwise a right angle, when one comes up, shows only the
        /// square.
        right: bool,
    },
}

impl WorksheetType {
    /// Whether this worksheet type can draw an answer grid (the
    /// `grid` param; other types ignore it). Multiply only: on add,
    /// subtract and simple division the grid is a single row of answer
    /// boxes, which doesn't help with alignment.
    pub fn supports_grid(&self) -> bool {
        self.grid_cols().is_some()
    }

    /// Answer-grid column count for types that support the grid: the
    /// digits of the largest possible product (top max + multiplier max),
    /// plus a column for the `+` before the last partial product.
    pub(crate) fn grid_cols(&self) -> Option<u32> {
        match self {
            WorksheetType::Multiply { digits } => Some(product_digits(digits) + 1),
            _ => None,
        }
    }

    /// Cell size with the answer grid on, for types that support it.
    /// The grid sets the width once it outgrows the stack's box; the
    /// answer area becomes a 0.5em gap plus one 0.9em row per line of
    /// working (`multiplication-basic-d*-grid` fixtures).
    fn grid_cell_size_cm(&self) -> Option<(f32, f32)> {
        const PITCH_CM: f32 = 0.5485;
        const PAD_CM: f32 = 0.3;
        const BASE_H_CM: f32 = 2.831;
        const ROW_H_CM: f32 = 0.6985;
        let cols = self.grid_cols()? as f32;
        let WorksheetType::Multiply { digits } = self else {
            return None;
        };
        // The stack's box is sized for the product (see
        // `multiply_cell_width_cm`); the grid widens it further if needed.
        let box_w = document::box_width_cm(self, product_digits(digits)) as f32;
        let w = ceil_mm(box_w.max(cols * PITCH_CM) + PAD_CM);
        // One row per partial (multiplier digit) + the sum, or just the
        // product for a 1-digit multiplier.
        let mult = digits.get(1).or(digits.first()).map(|r| r.max).unwrap_or(2);
        let rows = if mult <= 1 { 1 } else { mult + 1 } as f32;
        Some((w, ceil_mm(BASE_H_CM + ROW_H_CM * rows)))
    }

    /// `cell_size_cm`, or the grid cell size when `grid` is on and the
    /// type supports it.
    pub fn cell_size_cm_for(&self, max_digits: u32, grid: bool) -> (f32, f32) {
        if grid {
            if let Some(sz) = self.grid_cell_size_cm() {
                return sz;
            }
        }
        self.cell_size_cm(max_digits)
    }

    /// Name of the typst component function this worksheet renders
    /// with. Matches the wrapper files under `lib/problems/<folder>/`.
    pub(crate) fn component_typst_name(&self) -> &'static str {
        match self {
            WorksheetType::Add { .. } => "addition-basic-problem",
            WorksheetType::Subtract { .. } => "subtraction-basic-problem",
            WorksheetType::Multiply { .. } => "multiplication-basic-problem",
            // Equation-style simple division is a one-line problem, which
            // is exactly the drill's horizontal layout.
            WorksheetType::SimpleDivision {
                style: DivisionStyle::Equation,
                ..
            } => "division-drill-problem",
            WorksheetType::SimpleDivision { .. } => "division-simple-problem",
            WorksheetType::LongDivision {
                style: DivisionStyle::Equation,
                ..
            } => "division-equation-problem",
            WorksheetType::LongDivision { .. } => "division-long-problem",
            WorksheetType::MultiplicationDrill { .. } => "multiplication-drill-problem",
            WorksheetType::DivisionDrill { .. } => "division-drill-problem",
            WorksheetType::FractionMultiply { .. } => "fraction-multiplication-problem",
            WorksheetType::FractionSimplify { .. } => "fraction-simplification-problem",
            WorksheetType::FractionAdd { .. } => "fraction-addition-problem",
            WorksheetType::FractionDecimalPercent { .. } => "fraction-conversion-problem",
            WorksheetType::PercentOf { .. } => "percent-of-problem",
            WorksheetType::Gcf { .. } => "gcf-problem",
            WorksheetType::FactorPairs { .. } => "factor-pairs-problem",
            WorksheetType::PrimeFactors { .. } => "prime-factors-problem",
            WorksheetType::FractionSubtract { .. } => "fraction-subtraction-problem",
            WorksheetType::AlgebraTwoStep { .. } => "algebra-two-step-problem",
            WorksheetType::AlgebraOneStep { .. } => "algebra-one-step-problem",
            WorksheetType::FractionEquiv { .. } => "fraction-equivalence-problem",
            WorksheetType::AlgebraSquareRoot { .. } => "algebra-square-root-problem",
            WorksheetType::DecimalAdd { .. } => "decimal-add-problem",
            WorksheetType::DecimalSubtract { .. } => "decimal-subtract-problem",
            WorksheetType::DecimalMultiply { .. } => "decimal-multiply-problem",
            WorksheetType::OrderOfOperations { .. } => "order-of-ops-problem",
            WorksheetType::Mean { .. } => "mean-problem",
            WorksheetType::TriangleAngles { .. } => "geometry-triangle-angles-problem",
            WorksheetType::LineAngles { .. } => "geometry-line-angles-problem",
            WorksheetType::Powers { .. } => "powers-problem",
            WorksheetType::BinaryToDecimal { .. } => "binary-to-decimal-problem",
        }
    }

    /// Natural cell rectangle (width, height) in cm. Mirror of the
    /// measured + ceiled values in `crates/core/generated/cell-sizes.toml`
    /// (that file is the source of truth; re-run `cargo run --example
    /// measure_cells` and update this table in the same review).
    ///
    /// `max_digits` is the largest operand digit count across all
    /// problems on a page (or the dividend digit count for long-division,
    /// the whole-number digit count for fraction, the coefficient /
    /// constant magnitude for algebra).
    ///
    /// The rectangle is the same across all render modes — "Cell envelope
    /// rule" (LAYOUT_REFACTOR.md § "Render modes"): `Blank` dominates,
    /// `Worked` fills it in, `AnswerOnly` leaves it empty. This keeps
    /// grid pitch consistent between problem pages and answer-key pages.
    pub fn cell_size_cm(&self, max_digits: u32) -> (f32, f32) {
        match self {
            // Vertical stack, single answer line — width grows with
            // digit count, height fixed at 3.5cm.
            // Equation-style simple division: one horizontal line
            // (`division-drill-d2x1` / `-d3x1`).
            WorksheetType::SimpleDivision {
                style: DivisionStyle::Equation,
                ..
            } => (if max_digits <= 2 { 5.0 } else { 5.5 }, 1.0),

            WorksheetType::Add { .. }
            | WorksheetType::Subtract { .. }
            | WorksheetType::SimpleDivision { .. } => (vertical_stack_width(max_digits), 3.5),

            // Vertical stack with partial-products machinery. Height
            // depends on multiplier digit count (one partial row per
            // multiplier digit, plus a final sum row). We key off the
            // smaller of the two operand digit counts — that's the
            // multiplier by convention in the generator.
            WorksheetType::Multiply { digits } => {
                let min_dig = digits.iter().map(|r| r.max).min().unwrap_or(2).max(1);
                let height = match min_dig {
                    1..=2 => 5.5, // 2 partials + sum + padding
                    3 => 6.5,     // 3 partials + sum + padding
                    _ => 7.5,     // 4+ partials; conservative
                };
                // Width: the stack's box is sized for the widest number on the
                // sheet, and for multiply that's the product
                // (`document::max_digits` counts it), so size the cell for
                // the worst-case product rather than the operands.
                (multiply_cell_width_cm(self, digits), height)
            }

            // Long division: unique layout, sized per style. Height grows
            // with dividend digits (each digit is a step of working).
            WorksheetType::LongDivision {
                digits,
                remainder,
                style,
            } => division_cell(*style, digits.max, *remainder),

            // Horizontal drills — same primitive for multiplication and
            // division. d1x1 fits in 4.5cm; d2x1 needs 5.0cm.
            WorksheetType::MultiplicationDrill { .. } | WorksheetType::DivisionDrill { .. } => {
                let w = if max_digits <= 1 { 4.5 } else { 5.0 };
                (w, 1.0)
            }

            // Fraction × whole — width is fixed (the fraction slot
            // dominates). 2-row vertical layout gives 2.8cm height.
            WorksheetType::FractionMultiply { .. } => (6.0, 2.8),

            // Fraction simplification: LHS fraction + `=` + answer slot
            // on a single row. Width fixed — largest answers fit a 2-digit
            // mixed number (e.g. "2 7/12"). Height is the fraction stack.
            WorksheetType::FractionSimplify { .. } => (5.0, 2.6),

            // Fraction add / subtract: `equation-rows`, one row per
            // step. Same-denominator pages skip the rewrite step, so
            // they reserve two rows instead of three. Width covers the
            // widest rewrite the common-denominator cap allows
            // (`fraction-addition-worst` in cell-sizes.toml).
            WorksheetType::FractionAdd { relation, .. }
            | WorksheetType::FractionSubtract { relation, .. } => {
                (FRACTION_ADD_CELL_W, fraction_add_cell_h(fraction_add_rows(*relation)))
            }

            // Fraction ↔ decimal ↔ percent: one row of three fixed-width
            // slots (`fraction-conversion-widest` in cell-sizes.toml).
            WorksheetType::FractionDecimalPercent { .. } => (8.9, 2.2),

            // Percent of: one line, the expression boxed to the widest
            // allowed, over room for the working (a decimal column
            // multiplication; `percent-of-widest` in cell-sizes.toml).
            WorksheetType::PercentOf { .. } => (8.6, 6.3),

            // GCF: the problem line over two factor lines as long as the
            // longest list the generator allows (`gcf-widest` in
            // cell-sizes.toml). One column.
            WorksheetType::Gcf { .. } => (GCF_CELL_W, GCF_CELL_H),

            // Factor pairs: the number over a row per pair, as many rows
            // as the range's number with the most pairs needs
            // (`factor-pairs-rows*` in cell-sizes.toml).
            WorksheetType::FactorPairs { max_number, primes, .. } => {
                factor_pairs_cell(factor_pairs::rows(*max_number, *primes))
            }

            // Prime factors: the answer line over room for the biggest
            // tree (`prime-factors-widest` in cell-sizes.toml).
            WorksheetType::PrimeFactors { .. } => (8.3, 6.5),

            // Algebra two-step — width grows with coefficient / constant
            // magnitude (more digits in the LHS expression).
            WorksheetType::AlgebraTwoStep {
                a_range,
                b_range,
                x_range,
                ..
            } => {
                let max = a_range.max.max(b_range.max).max(x_range.max);
                let w = if max <= 30 { 7.3 } else { 8.0 };
                (w, 4.1)
            }

            // Algebra one-step — narrower than two-step (no coefficient
            // grouping or const-first reshuffling) and shorter (two rows
            // instead of three). Widths from cell-sizes.toml fixtures:
            // small numbers (≤30) fit in ~6.0cm, up to 99 needs ~6.4cm.
            WorksheetType::AlgebraOneStep {
                a_range,
                b_range,
                x_range,
                ..
            } => {
                let max = a_range.max.max(b_range.max).max(x_range.max);
                let w = if max <= 30 { 6.2 } else { 6.5 };
                (w, 2.6)
            }

            // Equivalent fractions — two stacked fractions + `=` on one row.
            // Width fixed at 5.5cm; height matches fraction-simplify.
            WorksheetType::FractionEquiv { .. } => (5.5, 2.6),

            // Squares and square-roots — same 3-row shape as two-step
            // (given equation, intermediate, `x = ___`). Inner is pinned
            // 0..10 and answer at most 100, so `b_range.max` (≤99) is
            // the only knob that can push width up.
            WorksheetType::AlgebraSquareRoot { b_range, .. } => {
                let w = if b_range.max <= 30 { 7.3 } else { 8.0 };
                (w, 4.1)
            }

            // Decimal worksheets: `max_digits` is the encoded digit
            // count (integer + dp), so visible-glyph count is
            // max_digits + 1 (the decimal point). Single answer-row.
            WorksheetType::DecimalAdd { .. } | WorksheetType::DecimalSubtract { .. } => {
                (decimal_stack_width(max_digits + 1), 3.5)
            }
            // Decimal multiply: vertical-stack with a row per partial
            // product for a multi-digit multiplier, so it grows like
            // whole multiplication.
            WorksheetType::DecimalMultiply {
                multiplier_max,
                bottom_decimal_places,
                ..
            } => {
                let height = match decimal_mult::answer_rows(*multiplier_max, *bottom_decimal_places) {
                    1 => 3.5,
                    2..=3 => 5.5,
                    4 => 6.5,
                    _ => 7.5,
                };
                (decimal_stack_width(max_digits + 1), height)
            }

            // Order of operations — horizontal single-line. Width
            // scales with how many operators/operands fit on the row;
            // three-op problems are widest. Cell height stays at the
            // drill standard (1cm).
            WorksheetType::OrderOfOperations {
                operations,
                use_parens,
            } => {
                let w = match (*operations, *use_parens) {
                    (3, _) => 8.5,
                    (_, true) => 8.0,
                    _ => 7.5,
                };
                (w, 1.0)
            }

            // Mean: a data line stacked above two side-by-side halves —
            // the column-addition stack and the long-division bracket.
            // The tall half (long division, whose work space grows with
            // the sum's digit count) sets the height; `max_digits` here
            // is the sum's digit count, since the sum is both the
            // widest printed number and the division's dividend.
            // Mean composes two different cell layouts; all of that
            // geometry lives with the generator in `mean.rs`.
            WorksheetType::Mean {
                count,
                digits,
                decimals,
                style,
                ..
            } => mean::cell_size_cm(*count, *digits, *decimals, *style, max_digits),

            // Angle sheets: one full-width row — figure, open space for
            // the written sums, answer line — plus the separator inset
            // on both axes.
            WorksheetType::TriangleAngles { .. } | WorksheetType::LineAngles { .. } => (
                ANGLE_ROW_CELL_W + 2.0 * SEPARATOR_INSET_CM,
                ANGLE_ROW_CELL_H + 2.0 * SEPARATOR_INSET_CM,
            ),

            // Powers: two `equation-rows`-style rows, as wide as the
            // widest pair the ranges allow (`powers-*` in cell-sizes.toml).
            WorksheetType::Powers { base, exponent } => powers::cell_size_cm(*base, *exponent),

            // Binary to decimal: the scaffold, a row per place
            // (`binary-to-decimal-*` in cell-sizes.toml).
            WorksheetType::BinaryToDecimal { bits, place_values, .. } => {
                binary_to_decimal::cell_size_cm(*bits, *place_values)
            }
        }
    }

    /// Worst-case operand digit count implied by the worksheet config,
    /// computed WITHOUT generating any problems. Feeds `cell_size_cm`
    /// for `Document::validate` — we want an upper bound, not an
    /// exact figure.
    pub fn max_digits_bound(&self) -> u32 {
        match self {
            WorksheetType::Add { digits, .. }
            | WorksheetType::Subtract { digits, .. }
            | WorksheetType::Multiply { digits } => digits.iter().map(|r| r.max).max().unwrap_or(2),
            WorksheetType::LongDivision { digits, .. } => digits.max,
            WorksheetType::MultiplicationDrill {
                multiplicand,
                multiplier,
            } => {
                let a = multiplicand.iter().map(|r| r.max).max().unwrap_or(1);
                a.max(multiplier.max)
            }
            WorksheetType::DivisionDrill {
                divisor,
                max_quotient,
            } => {
                let a = divisor.iter().map(|r| r.max).max().unwrap_or(1);
                a.max(max_quotient.max)
            }
            // A simple-division problem is dividend÷divisor = quotient
            // where quotient ≤ max_quotient and divisor is 1-digit.
            // The widest operand is the product (dividend), up to
            // ~9 * max_quotient — at most 3 digits for sane inputs.
            WorksheetType::SimpleDivision { max_quotient, .. } => {
                document::digit_count(9 * *max_quotient)
            }
            // Fixed-size cells (see `cell_size_cm`): the bound only
            // feeds the grid-hint width.
            WorksheetType::FractionAdd { .. } | WorksheetType::FractionSubtract { .. } => {
                document::digit_count(fraction_add::MAX_COMMON_DENOMINATOR)
            }
            // Fixed slots; the widest denominator is 100.
            WorksheetType::FractionDecimalPercent { .. } => 3,
            WorksheetType::PercentOf { max_base, .. } => document::digit_count(*max_base),
            WorksheetType::Gcf { max_number, .. } => document::digit_count(*max_number),
            WorksheetType::FactorPairs { max_number, .. }
            | WorksheetType::PrimeFactors { max_number } => document::digit_count(*max_number),
            // Fraction-mult's width is driven by the whole-number LHS.
            WorksheetType::FractionMultiply { max_whole, .. } => document::digit_count(*max_whole),
            // Simplify's width is capped by max_numerator (the widest
            // operand printed on the LHS) and the largest denominator.
            WorksheetType::FractionSimplify {
                max_numerator,
                denominators,
                ..
            } => {
                let max_den = denominators.iter().copied().max().unwrap_or(2);
                document::digit_count((*max_numerator).max(max_den))
            }
            // Algebra's width bound is the largest numeric literal in
            // the LHS / intermediate / solution lines — worst case the
            // a*x+b product or `c` itself.
            WorksheetType::AlgebraTwoStep {
                a_range,
                b_range,
                x_range,
                ..
            } => document::digit_count(
                (a_range.max * x_range.max)
                    .max(b_range.max)
                    .max(a_range.max),
            ),
            // One-step's widest literal: `c` for add (x_max + b_max) or
            // mul (a_max * x_max). Sub and div produce smaller `c`s.
            WorksheetType::AlgebraOneStep {
                a_range,
                b_range,
                x_range,
                ..
            } => document::digit_count(
                (a_range.max * x_range.max).max(x_range.max + b_range.max),
            ),
            // Widest number: scaled denominator = max_den * scale_max.
            WorksheetType::FractionEquiv {
                denominators,
                scale,
                ..
            } => {
                let max_den = denominators.iter().copied().max().unwrap_or(2);
                document::digit_count(max_den * scale.max)
            }
            // Square-roots: inner ≤ 10, so x² ≤ 100 and the root-form
            // answer (r²) is also ≤ 100. The widest emitted literal is
            // therefore max(100, b_max).
            WorksheetType::AlgebraSquareRoot { b_range, .. } => {
                document::digit_count(100u32.max(b_range.max))
            }
            // Decimal worksheets — encoded digit count (integer part +
            // decimal places). The widest sum's integer part can be 1
            // wider than its operands' (carry); decimal_places is on
            // top of that.
            WorksheetType::DecimalAdd {
                digits,
                decimal_places,
            } => digits.iter().map(|r| r.max).max().unwrap_or(2) + 1 + *decimal_places,
            WorksheetType::DecimalSubtract {
                digits,
                decimal_places,
            } => digits.iter().map(|r| r.max).max().unwrap_or(2) + *decimal_places,
            // Decimal multiply: encoded answer up to top_max * bot_max
            // = 10^(top_int+top_dp+bot_int+bot_dp). The bot integer
            // digit count comes from `multiplier_max`.
            WorksheetType::DecimalMultiply {
                digits,
                decimal_places,
                multiplier_max,
                bottom_decimal_places,
                ..
            } => {
                let bot_int = document::digit_count((*multiplier_max).max(1));
                digits.max + decimal_places + bot_int + bottom_decimal_places
            }
            // Order of operations: operands are single-digit by
            // design; answers cap at 100, so the widest printed
            // literal is at most 3 digits.
            WorksheetType::OrderOfOperations { .. } => 3,
            // Mean: the widest printed number is the sum, which also
            // serves as the long-division dividend. Worst case is
            // `count.max` values all at the top of the value range.
            WorksheetType::Mean {
                count,
                digits,
                decimals,
                ..
            } => {
                let (_, hi) = mean::value_range(digits.min, digits.max, count.max, *decimals);
                document::digit_count(count.max * hi)
            }
            // Angles are at most 3 digits (180 in the subtraction).
            WorksheetType::TriangleAngles { .. } | WorksheetType::LineAngles { .. } => 3,
            // The all-ones sum, the widest number written.
            WorksheetType::BinaryToDecimal { bits, .. } => {
                document::digit_count(binary_to_decimal::pool_size(*bits))
            }
            // The largest answer the ranges allow.
            WorksheetType::Powers { base, exponent } => document::digit_count(
                powers::candidates(*base, *exponent)
                    .into_iter()
                    .filter_map(|(b, e)| powers::power(b, e))
                    .max()
                    .unwrap_or(1),
            ),
        }
    }
}

/// Shared with Add/Subtract/Multiply/SimpleDivision. Vertical-stack
/// width is driven by the widest operand.
/// Fraction add / subtract cell width in cm, from the
/// `fraction-addition-worst` fixture in cell-sizes.toml.
const FRACTION_ADD_CELL_W: f32 = 5.5;

/// Factor-pairs cell for `rows` pair rows: the number, then 0.85cm per
/// row (`factor-pairs-rows2/4/6` in cell-sizes.toml: 2.9, 4.6, 6.3).
fn factor_pairs_cell(rows: u32) -> (f32, f32) {
    (4.4, 1.2 + 0.85 * rows as f32)
}

/// Default problem count for factor pairs: four columns of as many rows
/// as one page holds on every paper, given the level's pair rows.
pub fn factor_pairs_default_problems(max_number: u32, primes: bool) -> u32 {
    let (_, h) = factor_pairs_cell(factor_pairs::rows(max_number, primes));
    let (_, area_h) = common_content_area_cm(HEADER_HEIGHT_CM);
    4 * ((area_h / h).floor() as u32).max(1)
}

/// Angle-sheet row content (`lib/problems/geometry/_angle-row.typ`),
/// before the separator inset: `triangle-angles-worked` and
/// `line-angles-worked` in cell-sizes.toml (17.6 × 3.6) less the
/// fixture's own padding (`CELL_PADDING_CM`, 0.15 per side), which the
/// separator inset replaces. 17.3 + the inset is the full 18cm content
/// width; 3.3 + the inset (4.0) is what fits five rows on US Letter.
const ANGLE_ROW_CELL_W: f32 = 17.3;
const ANGLE_ROW_CELL_H: f32 = 3.3;

/// GCF cell (`gcf-widest` in cell-sizes.toml).
const GCF_CELL_W: f32 = 17.7;
const GCF_CELL_H: f32 = 3.8;

/// Rows a fraction add / subtract cell reserves: same-denominator
/// problems never need the rewrite step.
pub(crate) fn fraction_add_rows(relation: DenominatorRelation) -> u32 {
    if relation == DenominatorRelation::Same { 2 } else { 3 }
}

/// Fraction add / subtract cell height in cm for `rows` rows
/// (`fraction-addition-same-den` / `-worst` in cell-sizes.toml).
fn fraction_add_cell_h(rows: u32) -> f32 {
    if rows == 2 { 2.7 } else { 3.9 }
}

/// Ceil to the next 0.1cm, as `measure_cells` does for declared sizes.
/// The small epsilon keeps f32 noise (3.1 stored as 3.1000001) from
/// rounding a whole millimetre up.
fn ceil_mm(x: f32) -> f32 {
    ((x * 10.0) - 1e-3).ceil() / 10.0
}

/// Digits of the largest possible product: top max + multiplier max.
fn product_digits(digits: &[DigitRange]) -> u32 {
    let top = digits.first().map(|r| r.max).unwrap_or(2);
    let bot = digits.get(1).map(|r| r.max).unwrap_or(top);
    top + bot
}

/// Multiply cell width: the vertical stack's box at the worst-case
/// product width (what `opts_body` emits on a sheet whose largest
/// product is that wide), plus the measuring tool's cell padding.
fn multiply_cell_width_cm(worksheet: &WorksheetType, digits: &[DigitRange]) -> f32 {
    const PAD_CM: f32 = 0.3;
    ceil_mm(document::box_width_cm(worksheet, product_digits(digits)) as f32 + PAD_CM)
}

/// Default grid columns for a multiply worksheet: as many as fit every
/// paper, capped at the usual four. Shared by the server and CLI so an
/// omitted `cols` never fails the paper-fit check (wide products, or
/// the answer grid, need wider cells).
pub fn multiply_default_cols(digits: &[DigitRange], grid: bool) -> u32 {
    let ws = WorksheetType::Multiply { digits: digits.to_vec() };
    let max_digits = ws.max_digits_bound();
    let (w, _) = ws.cell_size_cm_for(max_digits, grid);
    let (area_w, _) = common_content_area_cm(HEADER_HEIGHT_CM);
    ((area_w / w).floor() as u32).clamp(1, 4)
}

/// Default problem count for multiply: up to `max`, but never more than
/// one page holds at `cols` columns on every paper — so an omitted
/// `problems` never spills onto a second page when wide products drop
/// the default column count.
pub fn multiply_default_problems(digits: &[DigitRange], grid: bool, cols: u32, max: u32) -> u32 {
    let ws = WorksheetType::Multiply { digits: digits.to_vec() };
    let (_, h) = ws.cell_size_cm_for(ws.max_digits_bound(), grid);
    let (_, area_h) = common_content_area_cm(HEADER_HEIGHT_CM);
    let rows = ((area_h / h).floor() as u32).max(1);
    (cols * rows).min(max)
}

/// Default grid columns for a powers worksheet: as many as fit every
/// paper, at most three. Shared by the server and CLI.
pub fn powers_default_cols(base: DigitRange, exponent: DigitRange) -> u32 {
    let (w, _) = powers::cell_size_cm(base, exponent);
    let (area_w, _) = common_content_area_cm(HEADER_HEIGHT_CM);
    ((area_w / w).floor() as u32).clamp(1, 3)
}

/// Problems on a default powers sheet: 3 × 4 at level 1, 2 × 6 at
/// level 2.
pub const POWERS_DEFAULT_PROBLEMS: u32 = 12;

/// Default problem count for powers: [`POWERS_DEFAULT_PROBLEMS`], but no
/// more than a page holds at `cols` columns, nor than the ranges have
/// distinct problems (rounded down to whole rows), so a narrow range
/// like `base=2` doesn't repeat by default.
pub fn powers_default_problems(base: DigitRange, exponent: DigitRange, cols: u32) -> u32 {
    let (_, h) = powers::cell_size_cm(base, exponent);
    let (_, area_h) = common_content_area_cm(HEADER_HEIGHT_CM);
    // Saturating: an absurd `cols` must reach the paper-fit check and be
    // rejected there, not overflow here.
    let page = cols.saturating_mul(((area_h / h).floor() as u32).max(1));
    let pool = powers::pool_size(base, exponent) as u32;
    let whole_rows = (pool / cols.max(1)) * cols;
    POWERS_DEFAULT_PROBLEMS.min(page).min(whole_rows.max(cols))
}

/// Default grid columns for binary to decimal: as many as fit every
/// paper, at most three. Shared by the server and CLI.
pub fn binary_to_decimal_default_cols(bits: u32, place_values: bool) -> u32 {
    let (w, _) = binary_to_decimal::cell_size_cm(bits, place_values);
    let (area_w, _) = common_content_area_cm(HEADER_HEIGHT_CM);
    ((area_w / w).floor() as u32).clamp(1, 3)
}

/// Default problem count for binary to decimal: a page at `cols`
/// columns, at most 12, and no more than the place count has numbers
/// (in whole rows), so 2 or 3 places don't repeat by default.
pub fn binary_to_decimal_default_problems(bits: u32, place_values: bool, cols: u32) -> u32 {
    let (_, h) = binary_to_decimal::cell_size_cm(bits, place_values);
    let (_, area_h) = common_content_area_cm(HEADER_HEIGHT_CM);
    // Saturating: an absurd `cols` must reach the paper-fit check and be
    // rejected there, not overflow here.
    let page = cols.saturating_mul(((area_h / h).floor() as u32).max(1));
    let pool = binary_to_decimal::pool_size(bits.clamp(1, 8));
    let whole_rows = (pool / cols.max(1)) * cols;
    12.min(page).min(whole_rows.max(cols))
}

pub(crate) fn vertical_stack_width(max_digits: u32) -> f32 {
    match max_digits {
        0..=2 => 2.5,
        3 => 2.6,
        4 => 3.1,
        _ => 3.7, // 5+ digits
    }
}

/// Long-division cell rectangle (width, height) in cm for a dividend of
/// `digits` digits. Shared by the long-division worksheet and the
/// divide half of a mean cell; mirrors `cell-sizes.toml`.
pub(crate) fn long_division_cell(digits: u32) -> (f32, f32) {
    match digits {
        1..=2 => (3.8, 6.0),
        3 => (3.8, 8.0),
        _ => (4.4, 10.0), // 4+ digits; conservative
    }
}

/// Equation-layout long division (`852 : 4 = 213`, working below)
/// cell rectangle in cm, from `cell-sizes.toml` (`division-equation-*`).
/// The remainder variants reserve the widest suffix, `rest 8`.
pub(crate) fn equation_division_cell(digits: u32, remainder: bool) -> (f32, f32) {
    match (digits, remainder) {
        (0..=2, false) => (5.0, 3.8),
        (3, false) => (5.9, 5.4),
        (_, false) => (6.9, 6.9), // 4+ digits
        (0..=2, true) => (7.1, 3.8),
        (3, true) => (8.0, 5.4),
        (_, true) => (8.9, 6.9),
    }
}

/// Default grid columns for a long-division worksheet: as many as fit
/// every paper, capped at the bracket's traditional four. Shared by the
/// server and CLI so an omitted `cols` never fails the paper-fit check.
pub fn long_division_default_cols(style: DivisionStyle, digits: DigitRange, remainder: bool) -> u32 {
    let (w, _) = division_cell(style, digits.max, remainder);
    let (area_w, _) = common_content_area_cm(HEADER_HEIGHT_CM);
    ((area_w / w).floor() as u32).clamp(1, 4)
}

/// Default problem count for long division: up to `max`, but never more
/// than one page holds at `cols` columns on every paper — so an omitted
/// `problems` never spills onto a second page.
pub fn long_division_default_problems(
    style: DivisionStyle,
    digits: DigitRange,
    remainder: bool,
    cols: u32,
    max: u32,
) -> u32 {
    let (_, h) = division_cell(style, digits.max, remainder);
    let (_, area_h) = common_content_area_cm(HEADER_HEIGHT_CM);
    let rows = ((area_h / h).floor() as u32).max(1);
    (cols * rows).min(max)
}

/// Long-division cell for either layout. The bracket's remainder
/// variant widens by 1.2cm for the `r=N` slot beside the overline.
pub(crate) fn division_cell(style: DivisionStyle, digits: u32, remainder: bool) -> (f32, f32) {
    match style {
        DivisionStyle::Bracket => {
            let (w, h) = long_division_cell(digits);
            if remainder { (w + 1.2, h) } else { (w, h) }
        }
        DivisionStyle::Equation => equation_division_cell(digits, remainder),
    }
}

/// Vertical-stack height in cm for `operands` operands. Measured: a
/// 2-operand stack is 3.5cm and each further operand adds one typeset
/// line (`cell-sizes.toml` puts the 2→3 operand step at 0.975cm).
fn vertical_stack_height(operands: u32) -> f32 {
    3.5 + operands.saturating_sub(2) as f32
}

/// Per-side cell inset applied by `worksheet-grid` when a kind turns on
/// separator hairlines. Mirrors `separator-inset` in `lib/layout.typ`;
/// kinds that opt in must add it to both axes in `cell_size_cm` or the
/// grid fits one fewer row than the page can hold.
pub(crate) const SEPARATOR_INSET_CM: f32 = 0.35;

/// How much taller a vertical stack renders once its answer row is
/// painted. `cell-sizes.toml` measures the same 3-digit 2-operand stack
/// at 3.453cm blank and 4.428cm worked, and a cell has to reserve the
/// taller of the two.
pub(crate) const VERTICAL_STACK_WORKED_DELTA_CM: f32 = 1.0;


/// Width for decimal-stack cells. `total_glyphs` counts integer digits +
/// decimal point + decimal places. Roughly 0.55cm per glyph plus a small
/// padding allowance.
fn decimal_stack_width(total_glyphs: u32) -> f32 {
    match total_glyphs {
        0..=3 => 2.8,
        4 => 3.1,
        5 => 3.6,
        6 => 4.1,
        7 => 4.6,
        _ => 5.2,
    }
}

/// Worksheet locale: drives the printed copy (titles, instructions,
/// chrome labels — see `i18n.rs` and `meta.rs`), number formatting
/// (decimal separator) and the default × / ÷ operator glyphs. Algebra
/// keeps its own `·` regardless (see `algebra_*.rs`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "us: English copy, decimal point, × and ÷. no: Norwegian Bokmål copy, decimal comma, · and :.")]
pub enum Locale {
    #[default]
    Us,
    No,
}

impl Locale {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "us" => Some(Locale::Us),
            "no" => Some(Locale::No),
            _ => None,
        }
    }

    /// Default multiplication symbol.
    pub fn multiply_symbol(&self) -> &'static str {
        match self {
            Locale::Us => "sym.times",
            Locale::No => "sym.dot.op",
        }
    }

    /// Default division symbol.
    pub fn divide_symbol(&self) -> &'static str {
        match self {
            Locale::Us => "sym.div",
            Locale::No => "sym.colon",
        }
    }

    /// How this locale writes division by default. Callers can override
    /// per worksheet (`division=` on the API).
    pub fn division_style(&self) -> DivisionStyle {
        match self {
            Locale::Us => DivisionStyle::Bracket,
            Locale::No => DivisionStyle::Equation,
        }
    }
}

/// How division is laid out on the page — a notation family, not a
/// locale, so any locale can use either and new locales pick a default
/// (`Locale::division_style`).
///
/// - `Bracket`: US/UK. Long division uses the bracket (`4)852` with the
///   quotient on top); simple division is a vertical stack.
/// - `Equation`: Norway, Germany, Denmark, Poland, …. The problem is one
///   line, `852 : 4 = 213`; long division writes its working under the
///   dividend, simple division is just the line.
///
/// Applies to long division, simple division, and the division half of
/// the mean scaffold. Drills are already one line in either style.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "bracket: `4)852`, quotient on top; simple division as a vertical stack. equation: one line, `852 : 4 = 213`, long-division working written under the dividend.")]
pub enum DivisionStyle {
    #[default]
    Bracket,
    Equation,
}

/// Physical paper size. Owns the page dimensions so nothing else has
/// to string-match "a4" vs "us-letter". Switching paper is a single
/// field change: all downstream layout math keys off
/// `Paper::dimensions_cm()` and `content_area_cm(paper)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[schema(description = "a4 or us-letter (alias: letter). Problem count and layout are identical on both.")]
pub enum Paper {
    #[default]
    #[serde(rename = "a4")]
    A4,
    /// US-Letter, 8.5 × 11 in. Accepts both `"us-letter"` (canonical,
    /// matches typst's `#set page(paper: "us-letter")`) and `"letter"`
    /// (alias for query-string convenience) on the wire.
    #[serde(rename = "us-letter", alias = "letter")]
    Letter,
}

impl Paper {
    /// Every supported paper size. Geometry that has to hold on all of
    /// them (see `mean::workspace_height_cm`) folds over this rather
    /// than hard-coding one size's numbers — tuning a cell against A4
    /// alone silently turns a one-page worksheet into two on Letter.
    pub const ALL: &'static [Paper] = &[Paper::A4, Paper::Letter];

    /// (width, height) in centimeters.
    pub fn dimensions_cm(self) -> (f32, f32) {
        match self {
            Paper::A4 => (21.0, 29.7),       // 210 × 297 mm
            Paper::Letter => (21.59, 27.94), // 8.5 × 11 in
        }
    }

    /// String passed to typst's `#set page(paper: ...)`.
    pub fn typst_name(self) -> &'static str {
        match self {
            Paper::A4 => "a4",
            Paper::Letter => "us-letter",
        }
    }
}

impl std::fmt::Display for Paper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.typst_name())
    }
}

impl std::str::FromStr for Paper {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "a4" | "A4" => Ok(Paper::A4),
            "us-letter" | "letter" | "Letter" => Ok(Paper::Letter),
            _ => Err(format!(
                "unknown paper size {s:?}; expected \"a4\" or \"us-letter\""
            )),
        }
    }
}

/// Page-chrome geometry — the header/footer bands live in the page
/// margins (via typst's `page.header` / `page.footer`) rather than in
/// body flow, so these constants MUST stay in sync with:
///   - `lib/header.typ`'s `box(height: 1.5cm, ...)`
///   - `lib/footer.typ`'s `box(height: 0.8cm, ...)`
///   - `crates/core/src/document.rs`'s `#set page(margin: ..., header-ascent: ..., footer-descent: ...)` emission.
///
/// Template.rs interpolates these into the generated typst source so
/// the Rust side is the single source of truth; changing a value here
/// changes the emitted page layout too.
#[derive(Debug, Clone, Copy)]
pub struct Margins {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

pub const MARGINS_CM: Margins = Margins {
    // `top` is overridden per-page by `margin_top_for_chrome` — chrome
    // height varies with which sections are present (Name/Date, title,
    // instructions). The constant here is just the worst-case (all
    // three sections) used by callers that don't compute it themselves.
    // bottom/left/right are constant across worksheets.
    top: 5.2,
    bottom: 2.2,
    left: 1.5,
    right: 1.5,
};

// Section heights for the variable-chrome layout in `lib/header.typ`.
// Mirror the typst constants of the same name; the two must stay in
// sync.
pub const NAME_DATE_SECTION_CM: f32 = 0.7;
pub const TITLE_SECTION_CM: f32 = 0.85;
pub const INSTRUCTIONS_SECTION_CM: f32 = 1.65;
/// Legacy COMPACT chrome height — Name/Date + plain rule + bottom
/// padding, used when neither title nor instructions is set.
pub const COMPACT_CHROME_CM: f32 = 1.5;

/// Worst-case chrome height (Name/Date + title + instructions). Used
/// where a single conservative figure is needed (e.g. PDF metadata
/// sizing); per-worksheet pagination uses [`chrome_height_cm`] instead.
pub const HEADER_HEIGHT_CM: f32 =
    NAME_DATE_SECTION_CM + TITLE_SECTION_CM + INSTRUCTIONS_SECTION_CM;

/// Compute the chrome's box height in cm for the given combination of
/// sections. Mirrors the typst layout in `lib/header.typ`.
///
/// The legacy compact case (Name/Date only, no title or instructions)
/// returns 1.5cm to preserve existing story-baseline pixel positions.
pub fn chrome_height_cm(show_name_date: bool, has_title: bool, has_instructions: bool) -> f32 {
    if show_name_date && !has_title && !has_instructions {
        return COMPACT_CHROME_CM;
    }
    let mut h = 0.0;
    if show_name_date {
        h += NAME_DATE_SECTION_CM;
    }
    if has_title {
        h += TITLE_SECTION_CM;
    } else if has_instructions && show_name_date {
        // Plain divider rule between Name/Date and instructions when
        // there's no title to provide one — small slot taken from the
        // instructions section's budget.
        h += 0.35;
    }
    if has_instructions {
        h += INSTRUCTIONS_SECTION_CM;
    }
    h
}

/// Compute `margin.top` (in cm) needed to fit the given chrome above
/// the body grid. Adds [`HEADER_ASCENT_CM`] (gap above header) +
/// [`HEADER_PAD_TOP_CM`] (the `pad(top: ...)` wrapper around the
/// header callback) + the chrome's box height + [`CHROME_BODY_GAP_CM`].
///
/// The body-gap (matched to prod's pre-banner layout, where
/// `MARGINS_CM.top` was 3.2cm vs chrome content of 3.0cm) gives typst
/// a non-zero slack between the chrome bottom and the body-grid top.
/// Without it the chrome content overflows upward — typst's
/// page-header positioning collapses to zero-buffer when chrome fills
/// the available margin exactly, which jams Name/Date against the
/// page edge.
pub fn margin_top_for_chrome(chrome_h_cm: f32) -> f32 {
    HEADER_ASCENT_CM + HEADER_PAD_TOP_CM + chrome_h_cm + CHROME_BODY_GAP_CM
}

/// Slack between chrome bottom and body-grid top — see
/// [`margin_top_for_chrome`]. Empirically tuned to 0.6cm so Name/Date
/// lands at the same y as the pre-banner prod layout (cap top at
/// ~1.29cm from page top); smaller values jam the chrome against the
/// page edge because typst's page-header positioning doesn't honour
/// `pad(top: ...)` the way you'd expect when the chrome content
/// fills the available margin space exactly.
pub const CHROME_BODY_GAP_CM: f32 = 0.6;
/// Height of `worksheet-footer`'s box in `lib/footer.typ`.
pub const FOOTER_HEIGHT_CM: f32 = 0.8;
/// typst `header-ascent` — distance from page top to the top of the
/// header box within the top margin.
pub const HEADER_ASCENT_CM: f32 = 0.8;
/// typst `footer-descent` — distance from page bottom to the bottom of
/// the footer box within the bottom margin.
pub const FOOTER_DESCENT_CM: f32 = 0.4;
/// `pad(top: ...)` applied around `worksheet-header` in the page.header
/// callback — pushes the header content down so the Name/Date row
/// doesn't kiss the top margin.
pub const HEADER_PAD_TOP_CM: f32 = 0.7;
/// `pad(bottom: ...)` applied around `worksheet-footer`.
pub const FOOTER_PAD_BOTTOM_CM: f32 = 0.7;

/// Body content area (grid region) on the given paper, in cm.
///
/// `chrome_h_cm` is the worksheet's chrome height (see
/// [`chrome_height_cm`]); that determines the page's top margin via
/// [`margin_top_for_chrome`]. Footer/left/right margins are constant
/// across worksheets, so only the top margin varies.
pub fn content_area_cm(paper: Paper, chrome_h_cm: f32) -> (f32, f32) {
    let (pw, ph) = paper.dimensions_cm();
    let margin_top = margin_top_for_chrome(chrome_h_cm);
    (
        pw - MARGINS_CM.left - MARGINS_CM.right,
        ph - margin_top - MARGINS_CM.bottom,
    )
}

/// Content area every supported paper can hold: the narrowest width and
/// the shortest height across [`Paper::ALL`] (A4's width, US Letter's
/// height).
///
/// Pagination and the column check use this rather than the configured
/// paper, so a worksheet has the same problems, the same page breaks and
/// the same text sizes on every paper — a shared link or QR reproduces
/// the same sheet whatever the printer takes. The larger paper just gets
/// more air: the grid's `1fr` rows spread the spare height.
pub fn common_content_area_cm(chrome_h_cm: f32) -> (f32, f32) {
    Paper::ALL
        .iter()
        .map(|p| content_area_cm(*p, chrome_h_cm))
        .fold((f32::INFINITY, f32::INFINITY), |(w, h), (pw, ph)| {
            (w.min(pw), h.min(ph))
        })
}

/// Per-problem rendering choice. Emitted to typst as a string tag
/// ("blank" | "worked" | "answer-only"); `lib/layout.typ` derives
/// the per-problem `solved` and `answer-only` flags from the tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenderMode {
    Blank,
    Worked,
    AnswerOnly,
}

impl RenderMode {
    pub(crate) fn as_tag(self) -> &'static str {
        match self {
            RenderMode::Blank => "blank",
            RenderMode::Worked => "worked",
            RenderMode::AnswerOnly => "answer-only",
        }
    }
}

/// Page-level surroundings of a worksheet. Everything the grid doesn't
/// care about lives here — paper size, student name overlay, whether
/// to emit an answer-key section, debug borders. `solve_first` lives
/// here per LAYOUT_REFACTOR.md § "Open questions": kept as a chrome
/// convenience flag; `Document::render` translates it to per-problem
/// modes at emission time.
#[derive(Debug, Clone)]
pub struct Chrome {
    pub student_name: Option<String>,
    pub paper: Paper,
    pub include_answers: bool,
    pub debug: bool,
    pub solve_first: bool,
    /// Answer grid on, and supported by this worksheet type.
    pub grid: bool,
    /// Override for the worksheet's default instruction text. `None`
    /// means use `WorksheetType::instructions()` for the type. `Some`
    /// means render the provided string verbatim — used by callers
    /// (typically the server) that want to ship custom copy without
    /// touching the per-type defaults.
    pub instructions: Option<String>,
    /// URL to encode as a QR code in the bottom-right page margin.
    /// `None` skips the QR. Plumbed in from the frontend so the QR
    /// resolves to the same `?seed=...` that produced the worksheet.
    pub share_url: Option<String>,
    /// Language of the printed copy and number formatting.
    pub locale: Locale,
}

impl Chrome {
    /// Copy the chrome-relevant fields out of a flat `WorksheetParams`.
    pub fn from_params(p: &WorksheetParams) -> Self {
        Self {
            student_name: p.student_name.clone(),
            paper: p.paper,
            include_answers: p.include_answers,
            debug: p.debug,
            solve_first: p.solve_first,
            grid: p.grid && p.worksheet.supports_grid(),
            instructions: p.instructions.clone(),
            share_url: p.share_url.clone(),
            locale: p.locale,
        }
    }

    /// Body content area (grid region) in cm on the configured paper,
    /// for the given chrome height. Use [`Chrome::problem_chrome_h_cm`]
    /// or compute directly via [`chrome_height_cm`] for the worksheet
    /// at hand.
    pub fn content_area_cm(&self, chrome_h_cm: f32) -> (f32, f32) {
        content_area_cm(self.paper, chrome_h_cm)
    }
}

/// Per-component knobs fed into `worksheet-grid` at emission time.
/// Flat bag — which keys a given component reads is up to the typst
/// side. `Document::render` emits only the keys that the current
/// worksheet's component uses.
///
/// TODO: revisit this shape. Today it's flat with every possible key,
/// but most keys are dead for any given worksheet:
///   - `operator`        — everyone except long-div
///   - `width_cm`        — vertical-stack + long-div
///   - `answer_rows`     — vertical-stack + long-div
///   - `pad_width`       — vertical-stack (binary add only)
///   - `implicit`        — algebra-two-step only
///   - `variable`        — algebra-two-step only
///
/// A variant enum (`ComponentOpts::VerticalStack { .. }`,
/// `::LongDivision { .. }`, `::HorizontalInline { .. }`,
/// `::AlgebraTwoStep { .. }`, …) would encode the shape honestly —
/// each variant carries only its relevant keys, `Document::render`
/// matches once. The redundancy with `WorksheetType`'s discriminator
/// is real but represents a different dimension (which layout
/// primitive, not which problems).
#[derive(Debug, Clone, Default)]
pub struct ComponentOpts {
    /// Typst expression yielding the operator content (e.g.
    /// `"sym.plus"`). Empty string for long-division.
    pub operator: String,
    /// Secondary operator for components that render two operations
    /// in the same problem (algebra one-step renders both `·` for
    /// multiply and `÷`/`:` for divide). Empty string when unused.
    pub divide_operator: String,
    /// Cell width for the vertical-stack / long-division layouts.
    /// Other components ignore it.
    pub width_cm: f64,
    /// Rows of writing space below the answer line (vertical +
    /// long-division).
    pub answer_rows: u32,
    /// Left-pad operands with "0" up to this many digits. Binary
    /// addition only; 0 elsewhere.
    pub pad_width: u32,
    /// Implicit coefficient-variable juxtaposition (`4x` vs `4·x`).
    /// Algebra two-step only.
    pub implicit: bool,
    /// Variable glyph in algebra problems. Validated to a single
    /// unicode scalar upstream.
    pub variable: String,
    /// Per-slot decimal places, one entry per number in each problem
    /// tuple (operands + answer). Empty for non-decimal worksheets.
    pub decimal_places: Vec<u32>,
    /// Long-division only: when true, every cell reserves overline
    /// width for the worst-case `Q r N` answer, so brackets render
    /// uniformly across cells even when individual problems have no
    /// remainder.
    pub reserve_remainder: bool,
}

/// Pure data a generator produces. Zero awareness of chrome or paging
/// — just the problems, the worksheet type, and the component options.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub worksheet: WorksheetType,
    pub problems: Vec<Vec<u32>>,
    pub opts: ComponentOpts,
}

/// A worksheet ready to validate and render. Owns its `Sheet`.
/// Pagination is derived — `cells_per_page` and `pages` come from
/// `cols × rows_per_page` where `rows_per_page = floor(content_area_cm.h
/// / cell_size_cm.h)`. Users no longer supply `pages` directly.
#[derive(Debug, Clone)]
pub struct Document {
    pub sheet: Sheet,
    pub cols: u32,
    pub chrome: Chrome,
    /// `cols × rows_per_page`. Drives the per-page chunking in
    /// `Document::render`.
    pub cells_per_page: u32,
    /// Number of problem pages. `ceil(problems.len() / cells_per_page)`.
    /// Does not include answer-key pages (they're appended in render).
    pub pages: u32,
}

impl Document {
    /// Build a Document from legacy `WorksheetParams` — runs the
    /// appropriate per-worksheet generator to produce the `Sheet`,
    /// derives pagination from `cell_size_cm` + `content_area_cm`,
    /// and runs `validate()`.
    pub fn from_params(params: &WorksheetParams) -> Result<Self> {
        validate_worksheet_params(params)?;
        let sheet = match &params.worksheet {
            WorksheetType::Add { .. } => add::generate(params)?,
            WorksheetType::Subtract { .. } => subtract::generate(params)?,
            WorksheetType::Multiply { .. } => multiply::generate(params)?,
            WorksheetType::SimpleDivision { .. } => divide::generate_simple(params)?,
            WorksheetType::LongDivision { .. } => divide::generate_long(params)?,
            WorksheetType::MultiplicationDrill { .. } => mult_drill::generate(params)?,
            WorksheetType::DivisionDrill { .. } => div_drill::generate(params)?,
            WorksheetType::FractionMultiply { .. } => fraction_mult::generate(params)?,
            WorksheetType::FractionSimplify { .. } => fraction_simplify::generate(params)?,
            WorksheetType::FractionAdd { .. } | WorksheetType::FractionSubtract { .. } => {
                fraction_add::generate(params)?
            }
            WorksheetType::FractionDecimalPercent { .. } => fraction_convert::generate(params)?,
            WorksheetType::PercentOf { .. } => percent_of::generate(params)?,
            WorksheetType::Gcf { .. } => gcf::generate(params)?,
            WorksheetType::FactorPairs { .. } => factor_pairs::generate(params)?,
            WorksheetType::PrimeFactors { .. } => prime_factors::generate(params)?,
            WorksheetType::AlgebraTwoStep { .. } => algebra_two_step::generate(params)?,
            WorksheetType::AlgebraOneStep { .. } => algebra_one_step::generate(params)?,
            WorksheetType::FractionEquiv { .. } => fraction_equiv::generate(params)?,
            WorksheetType::AlgebraSquareRoot { .. } => algebra_square_root::generate(params)?,
            WorksheetType::DecimalAdd { .. } => decimal_add::generate(params)?,
            WorksheetType::DecimalSubtract { .. } => decimal_sub::generate(params)?,
            WorksheetType::DecimalMultiply { .. } => decimal_mult::generate(params)?,
            WorksheetType::OrderOfOperations { .. } => order_of_ops::generate(params)?,
            WorksheetType::Mean { .. } => mean::generate(params)?,
            WorksheetType::TriangleAngles { .. } => triangle_angles::generate(params)?,
            WorksheetType::LineAngles { .. } => line_angles::generate(params)?,
            WorksheetType::Powers { .. } => powers::generate(params)?,
            WorksheetType::BinaryToDecimal { .. } => binary_to_decimal::generate(params)?,
        };
        // Settings can pass validation and still leave the generator
        // nothing to draw (e.g. subtraction where every problem borrows,
        // with one-digit numbers). Say so here: an empty problem list
        // would otherwise reach typst as a syntax error, or render a
        // blank page.
        if sheet.problems.is_empty() {
            bail!(
                "{}: no problems fit these settings; widen a range or relax a rule",
                sheet.worksheet.title(Locale::Us),
            );
        }
        let chrome = Chrome::from_params(params);
        let max_digits = sheet.worksheet.max_digits_bound();
        let (cell_w, cell_h) = sheet.worksheet.cell_size_cm_for(max_digits, chrome.grid);
        let chrome_h = chrome_height_cm(
            true,
            true,
            chrome
                .instructions
                .as_deref()
                .map(|s| !s.is_empty())
                .unwrap_or_else(|| sheet.worksheet.instructions(params.locale).is_some()),
        );
        // Sized against the area every paper shares, not the configured
        // paper, so pagination is identical on all of them (see
        // `common_content_area_cm`).
        let (area_w, area_h) = common_content_area_cm(chrome_h);

        // Paper-fit check: cols must fit in the content-area width.
        let max_cols = (area_w / cell_w).floor() as u32;
        if params.cols > max_cols {
            bail!(
                "{} cols is too wide for {}: at {max_digits} digits \
                 each cell is {cell_w:.2}cm but the printable width is only \
                 {area_w:.2}cm (max {max_cols} cols)",
                params.cols,
                sheet.worksheet.component_typst_name(),
            );
        }
        let rows_per_page = (area_h / cell_h).floor() as u32;
        if rows_per_page == 0 {
            bail!(
                "content area is {area_h:.2}cm tall but a single {} cell \
                 needs {cell_h:.2}cm — nothing fits.",
                sheet.worksheet.component_typst_name(),
            );
        }
        let cells_per_page = params.cols * rows_per_page;
        let pages = (sheet.problems.len() as u32).div_ceil(cells_per_page);

        let doc = Document {
            sheet,
            cols: params.cols,
            chrome,
            cells_per_page,
            pages,
        };
        doc.validate()?;
        Ok(doc)
    }

    /// Check the user-supplied `cols` fits on the configured paper for
    /// the worst-case operand digit count. Kept as a pub method for
    /// callers that construct Document directly.
    pub fn validate(&self) -> Result<()> {
        let max_digits = self.sheet.worksheet.max_digits_bound();
        let (cell_w, _) = self.sheet.worksheet.cell_size_cm_for(max_digits, self.chrome.grid);
        // Width is independent of chrome height; use any value here.
        let (area_w, _) = common_content_area_cm(0.0);
        let max_cols = (area_w / cell_w).floor() as u32;
        if self.cols > max_cols {
            bail!(
                "{} cols is too wide for {}: at {max_digits} digits \
                 each cell is {cell_w:.2}cm but the printable width is only \
                 {area_w:.2}cm (max {max_cols} cols)",
                self.cols,
                self.sheet.worksheet.component_typst_name(),
            );
        }
        Ok(())
    }

    /// Emit the complete typst source for this document.
    pub fn render(&self) -> Result<String> {
        document::render_document(self)
    }
}

#[derive(Debug, Clone)]
pub struct WorksheetParams {
    pub worksheet: WorksheetType,
    pub num_problems: u32,
    pub cols: u32,
    pub paper: Paper,
    pub debug: bool,
    pub seed: Option<u64>,
    /// Explicit symbol override. Takes precedence over locale.
    pub symbol: Option<String>,
    pub locale: Locale,
    /// Render the first problem as a worked example — applies to any
    /// worksheet type whose problem component understands a `solved` flag.
    pub solve_first: bool,
    /// Draw a grid in the answer area to keep digits in columns. Only
    /// types where `WorksheetType::supports_grid` is true draw it; the
    /// rest ignore the flag.
    pub grid: bool,
    /// Append an answer-key page (or pages, one per problem page) showing
    /// just the correct answer for each problem. Requires PDF output since
    /// multi-page layouts don't fit in PNG/SVG.
    pub include_answers: bool,
    /// Pre-filled student name rendered on the Name line in a handwriting
    /// font. `None` leaves the blank signature line.
    pub student_name: Option<String>,
    /// Override for the worksheet's default instruction text. `None`
    /// uses `WorksheetType::instructions()`; `Some` is rendered verbatim.
    pub instructions: Option<String>,
    /// Optional URL to encode as a bottom-right QR code on every page.
    /// Set by the server from a validated `share_url=` query param.
    pub share_url: Option<String>,
}

impl WorksheetParams {
    /// Total number of unique problems on the worksheet. Page count
    /// is derived from `cell_size_cm` + `content_area_cm` by
    /// `Document::from_params`.
    pub fn total_problems(&self) -> u32 {
        self.num_problems
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(description = "pdf: printable, any page count. png / svg: single page only; multi-page worksheets and include_answers return 400.")]
pub enum OutputFormat {
    Pdf,
    Png,
    Svg,
}

pub struct Worksheet {
    pub bytes: Vec<u8>,
    pub format: OutputFormat,
}

/// Compile arbitrary .typ source and export to the given format.
/// Used by visual testing / Storybook generation to render isolated components.
pub fn compile_typst(
    typ_source: &str,
    format: OutputFormat,
    root: &std::path::Path,
    fonts: &Fonts,
) -> Result<Vec<u8>> {
    world::compile_and_export(typ_source, format, root, fonts)
}

/// Compile a .typ source and return the first page's natural bounding
/// box in centimeters. Pair with `#set page(width: auto, height: auto,
/// margin: 0pt)` to measure a single rendered component.
pub fn measure_typst(
    typ_source: &str,
    root: &std::path::Path,
    fonts: &Fonts,
) -> Result<(f32, f32)> {
    world::measure(typ_source, root, fonts)
}

pub fn generate(
    params: &WorksheetParams,
    format: OutputFormat,
    root: &std::path::Path,
    fonts: &Fonts,
) -> Result<Worksheet> {
    // Typst memoizes compilation via the global `comemo` cache (shared
    // across all `World`s in the process). Without periodic eviction the
    // cache grows unbounded under load — on a 256 MB Fly machine that
    // OOMs within minutes. Scoped here rather than inside `compile_typst`
    // so callers measuring raw cache behavior (see examples/cache_growth)
    // can render without side-effects.
    typst::comemo::evict(10);
    // `Document::from_params` runs all config + paper-fit validation
    // and derives the page count; the format check below keys off the
    // derived value rather than a user-supplied hint.
    let doc = Document::from_params(params)?;
    if (doc.pages > 1 || doc.chrome.include_answers) && !matches!(format, OutputFormat::Pdf) {
        bail!(
            "this worksheet spans {} pages (or has --include-answers set); \
             PNG/SVG are single-image formats — use --format pdf",
            doc.pages,
        );
    }
    let typ_source = doc.render()?;
    let bytes = world::compile_and_export(&typ_source, format, root, fonts)?;
    Ok(Worksheet { bytes, format })
}

/// Build the typst source for a worksheet without compiling it. Exposed
/// so the CLI can concatenate several worksheets into a single multi-page
/// PDF (the `all` subcommand).
pub fn generate_typst_source(params: &WorksheetParams) -> Result<String> {
    Document::from_params(params)?.render()
}

/// Per-worksheet range / shape validation. Cheap checks on the config
/// itself, separate from the paper-fit check in `Document::validate()`
/// and from generator-internal validation. Called by
/// `Document::from_params` (so direct callers get it too, not just
/// the `generate` / `generate_typst_source` entry points).
fn validate_worksheet_params(params: &WorksheetParams) -> Result<()> {
    if params.cols == 0 {
        bail!("cols must be at least 1, got 0");
    }
    let is_drill = matches!(
        &params.worksheet,
        WorksheetType::MultiplicationDrill { .. } | WorksheetType::DivisionDrill { .. }
    );
    let max_problems = if is_drill {
        MAX_PROBLEMS_DRILL
    } else {
        MAX_PROBLEMS
    };
    // Drills allow 0 = "all problems" (auto-sized from table enumeration).
    if is_drill {
        if params.num_problems > max_problems {
            bail!(
                "number of problems must be 0-{max_problems}, got {}",
                params.num_problems
            );
        }
    } else if params.num_problems == 0 || params.num_problems > max_problems {
        bail!(
            "number of problems must be 1-{max_problems}, got {}",
            params.num_problems
        );
    }

    match &params.worksheet {
        WorksheetType::Add { digits, .. } => validate_digit_ranges(digits)?,
        WorksheetType::Subtract { digits, .. } => {
            validate_digit_ranges(digits)?;
            if digits.len() > 2 {
                bail!("subtract supports max 2 operands, got {}", digits.len());
            }
        }
        WorksheetType::Multiply { digits } => {
            validate_digit_ranges(digits)?;
            if digits.len() > 2 {
                bail!("multiply supports max 2 operands, got {}", digits.len());
            }
            // Products are u32: 10 digits (5×5) would overflow.
            let product = product_digits(digits);
            if product > 9 {
                bail!("multiply products can have at most 9 digits (e.g. 5,4), got up to {product}");
            }
        }
        WorksheetType::SimpleDivision { max_quotient, .. } => {
            validate_max_quotient(*max_quotient)?;
        }
        WorksheetType::LongDivision { digits, .. } => {
            validate_digit_range(*digits, "long division dividend")?;
            if digits.min < 2 || digits.max > 4 {
                bail!(
                    "long division dividend must be 2-4 digits, got {}-{}",
                    digits.min,
                    digits.max
                );
            }
        }
        WorksheetType::MultiplicationDrill {
            multiplicand,
            multiplier,
        } => {
            if params.cols > 3 {
                bail!(
                    "multiplication drill supports max 3 columns, got {}",
                    params.cols
                );
            }
            for r in multiplicand {
                if r.min < 1 || r.max > 12 {
                    bail!("multiplicand must be 1-12, got {}-{}", r.min, r.max);
                }
            }
            if multiplier.min < 1 || multiplier.max > 12 {
                bail!(
                    "multiplier must be 1-12, got {}-{}",
                    multiplier.min,
                    multiplier.max
                );
            }
        }
        WorksheetType::DivisionDrill {
            divisor,
            max_quotient,
        } => {
            if params.cols > 3 {
                bail!("division drill supports max 3 columns, got {}", params.cols);
            }
            for r in divisor {
                if r.min < 1 || r.max > 12 {
                    bail!("divisor must be 1-12, got {}-{}", r.min, r.max);
                }
            }
            if max_quotient.min < 1 || max_quotient.max > 12 {
                bail!(
                    "max-quotient must be 1-12, got {}-{}",
                    max_quotient.min,
                    max_quotient.max
                );
            }
        }
        WorksheetType::FractionMultiply {
            denominators,
            min_whole,
            max_whole,
            ..
        } => {
            if denominators.is_empty() {
                bail!("denominators must have at least one value");
            }
            for &d in denominators {
                if d < 2 || d > 12 {
                    bail!("denominator must be 2-12, got {d}");
                }
            }
            if *min_whole < 2 || *max_whole > 99 || min_whole > max_whole {
                bail!("whole range must be 2-99 with min ≤ max, got {min_whole}-{max_whole}");
            }
        }
        WorksheetType::FractionAdd { .. } | WorksheetType::FractionSubtract { .. } => {
            let (denominators, relation, subtract) = fraction_add::terms(&params.worksheet);
            if denominators.is_empty() {
                bail!("denominators must have at least one value");
            }
            for &d in denominators {
                if d < 2 || d > 20 {
                    bail!("denominator must be 2-20, got {d}");
                }
            }
            if fraction_add::candidates(denominators, relation, subtract).is_empty() {
                bail!(
                    "no problems fit these denominators with relation={} \
                     (common denominator at most {})",
                    format!("{relation:?}").to_lowercase(),
                    fraction_add::MAX_COMMON_DENOMINATOR
                );
            }
        }
        WorksheetType::PercentOf {
            percents,
            max_base,
            decimals,
        } => {
            if percents.is_empty() {
                bail!("percents must have at least one value");
            }
            for &p in percents {
                if p == 0 || p > 100 {
                    bail!("percent must be 1-100, got {p}");
                }
            }
            if *max_base < 10 || *max_base > 1000 {
                bail!("max-base must be 10-1000, got {max_base}");
            }
            if percent_of::candidates(percents, *max_base, *decimals).is_empty() {
                bail!("no base up to {max_base} gives a whole-number answer for these percents");
            }
        }
        WorksheetType::FactorPairs { max_number, .. }
        | WorksheetType::PrimeFactors { max_number } => {
            if *max_number < 10 || *max_number > 100 {
                bail!("max-number must be 10-100, got {max_number}");
            }
        }
        WorksheetType::Gcf { max_number, .. } => {
            if *max_number < 10 || *max_number > 100 {
                bail!("max-number must be 10-100, got {max_number}");
            }
        }
        WorksheetType::FractionDecimalPercent { denominators, .. } => {
            if denominators.is_empty() {
                bail!("denominators must have at least one value");
            }
            for &d in denominators {
                if !fraction_convert::ALLOWED_DENOMINATORS.contains(&d) {
                    bail!(
                        "denominator must be one of {:?} (decimals that end within three places), got {d}",
                        fraction_convert::ALLOWED_DENOMINATORS
                    );
                }
            }
        }
        WorksheetType::FractionSimplify {
            denominators,
            max_numerator,
            ..
        } => {
            if denominators.is_empty() {
                bail!("denominators must have at least one value");
            }
            for &d in denominators {
                if d < 2 || d > 20 {
                    bail!("denominator must be 2-20, got {d}");
                }
            }
            if *max_numerator < 2 || *max_numerator > 99 {
                bail!("max-numerator must be 2-99, got {max_numerator}");
            }
        }
        WorksheetType::AlgebraTwoStep {
            a_range,
            b_range,
            x_range,
            variable,
            ..
        } => {
            if a_range.min < 2 || a_range.max > 12 {
                bail!("a-range must be 2-12, got {}-{}", a_range.min, a_range.max);
            }
            if b_range.max > 99 || b_range.min > b_range.max {
                bail!(
                    "b-range must be 0-99 with min ≤ max, got {}-{}",
                    b_range.min,
                    b_range.max
                );
            }
            if x_range.max > 99 || x_range.min > x_range.max {
                bail!(
                    "x-range must be 0-99 with min ≤ max, got {}-{}",
                    x_range.min,
                    x_range.max
                );
            }
            // Variable must be exactly one unicode scalar (a single letter,
            // symbol, or single-codepoint emoji like 🍌). Compound emoji
            // sequences (flags, ZWJ) aren't supported.
            if variable.chars().count() != 1 {
                bail!("variable must be a single character, got {:?}", variable);
            }
        }
        WorksheetType::AlgebraOneStep {
            a_range,
            b_range,
            x_range,
            variable,
            add,
            subtract,
            multiply,
            divide,
        } => {
            if a_range.min < 2 || a_range.max > 12 {
                bail!("a-range must be 2-12, got {}-{}", a_range.min, a_range.max);
            }
            if b_range.max > 99 || b_range.min > b_range.max {
                bail!(
                    "b-range must be 0-99 with min ≤ max, got {}-{}",
                    b_range.min,
                    b_range.max
                );
            }
            if x_range.max > 99 || x_range.min > x_range.max {
                bail!(
                    "x-range must be 0-99 with min ≤ max, got {}-{}",
                    x_range.min,
                    x_range.max
                );
            }
            if variable.chars().count() != 1 {
                bail!("variable must be a single character, got {:?}", variable);
            }
            if !(*add || *subtract || *multiply || *divide) {
                bail!(
                    "at least one of add/subtract/multiply/divide must be enabled"
                );
            }
        }
        WorksheetType::FractionEquiv {
            denominators,
            scale,
            ..
        } => {
            if denominators.is_empty() {
                bail!("denominators must have at least one value");
            }
            for &d in denominators {
                if d < 2 || d > 20 {
                    bail!("denominator must be 2-20, got {d}");
                }
            }
            if scale.min < 2 || scale.max > 10 || scale.min > scale.max {
                bail!(
                    "scale must be 2-10 with min ≤ max, got {}-{}",
                    scale.min,
                    scale.max
                );
            }
        }
        WorksheetType::DecimalAdd {
            digits,
            decimal_places,
        } => {
            validate_digit_ranges(digits)?;
            validate_decimal_places(*decimal_places)?;
        }
        WorksheetType::DecimalSubtract {
            digits,
            decimal_places,
        } => {
            validate_digit_ranges(digits)?;
            if digits.len() > 2 {
                bail!(
                    "decimal subtract supports max 2 operands, got {}",
                    digits.len()
                );
            }
            validate_decimal_places(*decimal_places)?;
        }
        WorksheetType::DecimalMultiply {
            digits,
            decimal_places,
            multiplier_min,
            multiplier_max,
            bottom_decimal_places,
        } => {
            validate_digit_range(*digits, "decimal multiply top operand")?;
            validate_decimal_places(*decimal_places)?;
            // Multiplier integer part 0-99. With bottom_decimal_places=0
            // and min=0 the multiplier could be 0 — students get the
            // trivial × 0 = 0 case but it isn't a generation failure.
            if *multiplier_max > 99 || multiplier_min > multiplier_max {
                bail!(
                    "multiplier integer part must be 0-99 with min ≤ max, got {multiplier_min}-{multiplier_max}"
                );
            }
            if *bottom_decimal_places > 4 {
                bail!(
                    "bottom-decimal-places must be 0-4, got {bottom_decimal_places}"
                );
            }
        }
        WorksheetType::AlgebraSquareRoot {
            b_range,
            variable,
            squares,
            roots,
        } => {
            if b_range.max > 99 || b_range.min > b_range.max {
                bail!(
                    "b-range must be 0-99 with min ≤ max, got {}-{}",
                    b_range.min,
                    b_range.max
                );
            }
            if variable.chars().count() != 1 {
                bail!("variable must be a single character, got {:?}", variable);
            }
            if !(*squares || *roots) {
                bail!("at least one of squares/roots must be enabled");
            }
        }
        WorksheetType::OrderOfOperations {
            operations,
            use_parens: _,
        } => {
            if !(*operations == 2 || *operations == 3) {
                bail!("operations must be 2 or 3, got {operations}");
            }
        }
        WorksheetType::TriangleAngles { step, .. } => {
            if !triangle_angles::STEPS.contains(step) {
                bail!("step must be one of {:?}, got {step}", triangle_angles::STEPS);
            }
        }
        WorksheetType::LineAngles { rays } => {
            if !line_angles::RAYS.contains(rays) {
                bail!("rays must be one of {:?}, got {rays}", line_angles::RAYS);
            }
        }
        WorksheetType::BinaryToDecimal { bits, .. } => {
            if !(binary_to_decimal::MIN_BITS..=binary_to_decimal::MAX_BITS).contains(bits) {
                bail!(
                    "bits must be {}-{}, got {bits}",
                    binary_to_decimal::MIN_BITS,
                    binary_to_decimal::MAX_BITS
                );
            }
        }
        WorksheetType::Powers { base, exponent } => {
            if base.max > powers::MAX_BASE {
                bail!("base must be at most {}, got {base}", powers::MAX_BASE);
            }
            if exponent.max > powers::MAX_EXPONENT {
                bail!("exponent must be at most {}, got {exponent}", powers::MAX_EXPONENT);
            }
            if base.max == 0 && exponent.max == 0 {
                bail!("0⁰ is excluded; widen the base or exponent range");
            }
            if powers::pool_size(*base, *exponent) == 0 {
                bail!(
                    "no powers with base {base} and exponent {exponent} have an answer \
                     of at most {}",
                    powers::MAX_ANSWER
                );
            }
        }
        WorksheetType::Mean { count, digits, .. } => {
            // Two values is a midpoint, not really an average. Past
            // MEAN_MAX_SCAFFOLD_COUNT the printed stack no longer fits,
            // so the layout switches to open work space — see
            // `mean_uses_scaffold_layout`.
            if count.min < 3 || count.max > 8 || count.min > count.max {
                bail!(
                    "value count must be 3-8 with min <= max, got {}-{}",
                    count.min,
                    count.max
                );
            }
            // 4-digit values push the sum to 5 digits, which no longer
            // fits the long-division half of the cell.
            if digits.min < 1 || digits.max > 3 || digits.min > digits.max {
                bail!(
                    "value digits must be 1-3 with min <= max, got {}-{}",
                    digits.min,
                    digits.max
                );
            }
        }
    };
    Ok(())
}

/// When a generator's unique-problem pool is smaller than `target`
/// (narrow search spaces — `carry=none` + small binary operands, forced
/// ripple in few digits, etc.), fill the remaining slots by randomly
/// sampling from whatever was generated. Students get some repetition
/// instead of the generator bailing with "not enough unique".
pub(crate) fn pad_with_duplicates<T: Clone>(
    problems: &mut Vec<T>,
    target: usize,
    rng: &mut crate::rng::Rng,
) {
    if problems.is_empty() || problems.len() >= target {
        return;
    }
    let pool_len = problems.len();
    while problems.len() < target {
        let idx = rng.gen_range(0..pool_len);
        problems.push(problems[idx].clone());
    }
}

fn validate_digit_ranges(ranges: &[DigitRange]) -> Result<()> {
    if ranges.is_empty() {
        bail!("digits must have at least one value");
    }
    for r in ranges {
        validate_digit_range(*r, "operand")?;
    }
    if ranges.len() > MAX_OPERANDS {
        bail!("max {MAX_OPERANDS} operands, got {}", ranges.len());
    }
    Ok(())
}

fn validate_digit_range(r: DigitRange, label: &str) -> Result<()> {
    if r.min == 0 || r.max > MAX_DIGITS {
        bail!(
            "{label} digit count must be 1-{MAX_DIGITS}, got {}-{}",
            r.min,
            r.max
        );
    }
    if r.min > r.max {
        bail!("{label} digit range invalid: {} > {}", r.min, r.max);
    }
    Ok(())
}

fn validate_max_quotient(mq: u32) -> Result<()> {
    if mq < 2 || mq > 12 {
        bail!("max-quotient must be 2-12, got {mq}");
    }
    Ok(())
}

fn validate_decimal_places(dp: u32) -> Result<()> {
    if dp == 0 || dp > 4 {
        bail!("decimal-places must be 1-4, got {dp}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet_params(worksheet: WorksheetType) -> WorksheetParams {
        WorksheetParams {
            worksheet,
            num_problems: 12,
            cols: 1,
            paper: Paper::default(),
            debug: false,
            seed: Some(1),
            symbol: None,
            locale: Locale::Us,
            solve_first: false,
            grid: false,
            include_answers: false,
            student_name: None,
            instructions: None,
            share_url: None,
        }
    }

    /// Settings that pass validation but leave the generator nothing to
    /// draw used to reach typst as an empty problem list ("unexpected
    /// comma"), or, for algebra one-step, a blank page. They're now a
    /// readable error, raised before any typst is built.
    #[test]
    fn settings_with_no_problems_are_rejected() {
        let empty = [
            // Every problem borrows, but one-digit subtraction can't.
            WorksheetType::Subtract {
                digits: vec![DigitRange::fixed(1), DigitRange::fixed(1)],
                borrow: BorrowMode::Force,
            },
            // A ripple borrow needs a top number of 3+ digits.
            WorksheetType::Subtract {
                digits: vec![DigitRange::fixed(2), DigitRange::fixed(2)],
                borrow: BorrowMode::Ripple,
            },
            // 1/12 of a whole up to 11 is never a whole number.
            WorksheetType::FractionMultiply {
                denominators: vec![12],
                min_whole: 2,
                max_whole: 11,
                unit_only: true,
            },
            // × 0 is skipped, and 0 is the only multiplier.
            WorksheetType::DecimalMultiply {
                digits: DigitRange::fixed(2),
                decimal_places: 1,
                multiplier_min: 0,
                multiplier_max: 0,
                bottom_decimal_places: 0,
            },
            // Subtract only, and every b is larger than every x.
            WorksheetType::AlgebraOneStep {
                a_range: DigitRange::new(2, 10),
                b_range: DigitRange::new(20, 30),
                x_range: DigitRange::new(0, 10),
                variable: "x".to_string(),
                add: false,
                subtract: true,
                multiply: false,
                divide: false,
            },
        ];
        for ws in empty {
            let err = Document::from_params(&sheet_params(ws.clone()))
                .expect_err(&format!("{ws:?} should be rejected"))
                .to_string();
            assert!(err.contains("no problems"), "{ws:?}: {err}");
        }
        // A narrow pool that does have problems still renders.
        let ok = WorksheetType::Subtract {
            digits: vec![DigitRange::fixed(2), DigitRange::fixed(2)],
            borrow: BorrowMode::Force,
        };
        assert!(Document::from_params(&sheet_params(ok)).is_ok());
    }

    /// Spot-check that `cell_size_cm()` matches the committed
    /// `cell-sizes.toml` fixtures. When this fails: re-run `cargo run
    /// --example measure_cells` and update the mirror in lib.rs in
    /// the same commit.
    #[test]
    fn paper_basics() {
        use std::str::FromStr;
        assert_eq!(Paper::default(), Paper::A4);
        assert_eq!(Paper::A4.typst_name(), "a4");
        assert_eq!(Paper::Letter.typst_name(), "us-letter");
        assert_eq!(Paper::A4.dimensions_cm(), (21.0, 29.7));
        assert_eq!(Paper::Letter.dimensions_cm(), (21.59, 27.94));
        assert_eq!(Paper::from_str("a4").unwrap(), Paper::A4);
        assert_eq!(Paper::from_str("us-letter").unwrap(), Paper::Letter);
        assert_eq!(Paper::from_str("letter").unwrap(), Paper::Letter);
        assert!(Paper::from_str("legal").is_err());
    }

    #[test]
    fn content_area_cm_matches_hand_math() {
        // A4 body = 21 − 1.5 − 1.5 wide. Height depends on chrome size.
        // Worst-case chrome (3.2cm) → margin.top = 0.8 + 0.7 + 3.2 + 0.2
        // (body-gap) = 4.9cm.
        let chrome_h = HEADER_HEIGHT_CM;
        let mtop = margin_top_for_chrome(chrome_h);
        let (w, h) = content_area_cm(Paper::A4, chrome_h);
        assert!((w - 18.0).abs() < 0.01);
        assert!((h - (29.7 - mtop - 2.2)).abs() < 0.01);
        let (w, h) = content_area_cm(Paper::Letter, chrome_h);
        assert!((w - 18.59).abs() < 0.01);
        assert!((h - (27.94 - mtop - 2.2)).abs() < 0.01);
    }

    #[test]
    fn chrome_height_legacy_compact_preserved() {
        // Name/Date only (no banner) keeps the legacy 1.5cm box for
        // existing visual-regression baselines.
        assert!((chrome_height_cm(true, false, false) - 1.5).abs() < 0.001);
    }

    #[test]
    fn chrome_height_drill_problem_page() {
        // Drill problem page: name + title (no instructions). Should
        // be ~1.55cm.
        let h = chrome_height_cm(true, true, false);
        assert!((h - (NAME_DATE_SECTION_CM + TITLE_SECTION_CM)).abs() < 0.001);
    }

    #[test]
    fn chrome_height_full_problem_page() {
        // Standard problem page: all three sections.
        let h = chrome_height_cm(true, true, true);
        assert!(
            (h - (NAME_DATE_SECTION_CM + TITLE_SECTION_CM + INSTRUCTIONS_SECTION_CM)).abs() < 0.001
        );
    }

    #[test]
    fn chrome_height_answer_key_title_only() {
        // Answer-key page: title only (no name/date, no instructions).
        let h = chrome_height_cm(false, true, false);
        assert!((h - TITLE_SECTION_CM).abs() < 0.001);
    }

    #[test]
    fn max_digits_bound_examples() {
        assert_eq!(
            WorksheetType::Add {
                digits: vec![DigitRange::new(2, 4), DigitRange::fixed(3)],
                carry: CarryMode::Any,
                binary: false,
            }
            .max_digits_bound(),
            4
        );
        assert_eq!(
            WorksheetType::LongDivision {
                digits: DigitRange::fixed(3),
                remainder: true,
                style: Default::default(),
            }
            .max_digits_bound(),
            3
        );
    }

    #[test]
    fn document_from_params_rejects_zero_cols() {
        let params = WorksheetParams {
            worksheet: WorksheetType::Add {
                digits: vec![DigitRange::fixed(2), DigitRange::fixed(2)],
                carry: CarryMode::Any,
                binary: false,
            },
            num_problems: 12,
            cols: 0,
            paper: Paper::A4,
            debug: false,
            seed: Some(42),
            symbol: None,
            locale: Locale::Us,
            solve_first: false,
            grid: false,
            include_answers: false,
            student_name: None,
            instructions: None,
            share_url: None,
        };
        let err = Document::from_params(&params).unwrap_err().to_string();
        assert!(
            err.contains("cols must be at least 1"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn locale_picks_division_style() {
        assert_eq!(Locale::Us.division_style(), DivisionStyle::Bracket);
        assert_eq!(Locale::No.division_style(), DivisionStyle::Equation);
    }

    #[test]
    fn equation_style_picks_its_components_and_cells() {
        let long = |digits, remainder, style| WorksheetType::LongDivision {
            digits: DigitRange::fixed(digits),
            remainder,
            style,
        };
        let simple = |style| WorksheetType::SimpleDivision {
            max_quotient: 10,
            style,
        };
        assert_eq!(
            long(3, false, DivisionStyle::Equation).component_typst_name(),
            "division-equation-problem"
        );
        assert_eq!(
            long(3, false, DivisionStyle::Bracket).component_typst_name(),
            "division-long-problem"
        );
        assert_eq!(
            simple(DivisionStyle::Equation).component_typst_name(),
            "division-drill-problem"
        );
        assert_eq!(
            simple(DivisionStyle::Bracket).component_typst_name(),
            "division-simple-problem"
        );
        // division-equation-d3 / -d4-rem / division-drill-d2x1 in cell-sizes.toml.
        assert_eq!(long(3, false, DivisionStyle::Equation).cell_size_cm(3), (5.9, 5.4));
        assert_eq!(long(4, true, DivisionStyle::Equation).cell_size_cm(4), (8.9, 6.9));
        assert_eq!(simple(DivisionStyle::Equation).cell_size_cm(2), (5.0, 1.0));
    }

    /// Every long-division config the API accepts must render with its
    /// default columns, in both styles — an omitted `cols` should never
    /// trip the paper-fit check.
    #[test]
    fn multiply_defaults_always_fit_one_page() {
        // Every digit combination the UI accepts, with and without the
        // answer grid: the default column count must pass the
        // paper-fit check.
        for top in 1..=5 {
            for bot in 1..=top {
                for grid in [false, true] {
                    if top + bot > 9 {
                        continue; // rejected by validation (u32 product)
                    }
                    let digits = vec![DigitRange::fixed(top), DigitRange::fixed(bot)];
                    let cols = multiply_default_cols(&digits, grid);
                    let problems = multiply_default_problems(&digits, grid, cols, 12);
                    let params = WorksheetParams {
                        worksheet: WorksheetType::Multiply { digits },
                        num_problems: problems,
                        cols,
                        paper: Paper::A4,
                        debug: false,
                        seed: Some(42),
                        symbol: None,
                        locale: Locale::Us,
                        solve_first: false,
                        grid,
                        include_answers: false,
                        student_name: None,
                        instructions: None,
                        share_url: None,
                    };
                    let doc = Document::from_params(&params);
                    assert!(doc.is_ok(), "{top}x{bot} grid={grid} cols={cols}");
                    assert_eq!(doc.unwrap().pages, 1, "{top}x{bot} grid={grid} spills");
                }
            }
        }
        // Small products keep the usual four columns.
        assert_eq!(multiply_default_cols(&[DigitRange::fixed(2), DigitRange::fixed(2)], false), 4);
        assert_eq!(multiply_default_cols(&[DigitRange::fixed(3), DigitRange::fixed(3)], true), 4);
        assert_eq!(multiply_default_cols(&[DigitRange::fixed(4), DigitRange::fixed(4)], false), 3);
    }

    #[test]
    fn multiply_rejects_products_that_overflow() {
        let params = WorksheetParams {
            worksheet: WorksheetType::Multiply {
                digits: vec![DigitRange::fixed(5), DigitRange::fixed(5)],
            },
            num_problems: 12,
            cols: 2,
            paper: Paper::A4,
            debug: false,
            seed: Some(42),
            symbol: None,
            locale: Locale::Us,
            solve_first: false,
            grid: false,
            include_answers: false,
            student_name: None,
            instructions: None,
            share_url: None,
        };
        let err = Document::from_params(&params).unwrap_err().to_string();
        assert!(err.contains("at most 9 digits"), "{err}");
    }

    #[test]
    fn long_division_default_cols_always_fit() {
        for style in [DivisionStyle::Bracket, DivisionStyle::Equation] {
            for digits in 2..=4 {
                for remainder in [false, true] {
                    let digits = DigitRange::fixed(digits);
                    let params = WorksheetParams {
                        worksheet: WorksheetType::LongDivision {
                            digits,
                            remainder,
                            style,
                        },
                        num_problems: 12,
                        cols: long_division_default_cols(style, digits, remainder),
                        paper: Paper::A4,
                        debug: false,
                        seed: Some(42),
                        symbol: None,
                        locale: Locale::No,
                        solve_first: false,
                        grid: false,
                        include_answers: false,
                        student_name: None,
                        instructions: None,
                        share_url: None,
                    };
                    assert!(
                        Document::from_params(&params).is_ok(),
                        "{style:?} {digits:?} remainder={remainder}"
                    );
                }
            }
        }
        // Bracket without remainders keeps its four columns.
        assert_eq!(
            long_division_default_cols(DivisionStyle::Bracket, DigitRange::fixed(3), false),
            4
        );
    }

    #[test]
    fn document_validate_rejects_too_many_cols() {
        // Default A4 content width = 18cm. A 3-digit add cell is 2.6cm,
        // so max cols = floor(18 / 2.6) = 6. Asking for 7 should error.
        let sheet = Sheet {
            worksheet: WorksheetType::Add {
                digits: vec![DigitRange::fixed(3), DigitRange::fixed(3)],
                carry: CarryMode::Any,
                binary: false,
            },
            problems: vec![],
            opts: ComponentOpts {
                operator: "sym.plus".to_string(),
                divide_operator: String::new(),
                width_cm: 2.6,
                answer_rows: 1,
                pad_width: 0,
                implicit: false,
                variable: "x".to_string(),
                decimal_places: Vec::new(),
                reserve_remainder: false,
            },
        };
        let chrome = Chrome {
            student_name: None,
            paper: Paper::A4,
            include_answers: false,
            debug: false,
            solve_first: false,
            grid: false,
            instructions: None,
            share_url: None,
            locale: Locale::Us,
        };
        let doc = Document {
            sheet: sheet.clone(),
            cols: 7,
            chrome: chrome.clone(),
            cells_per_page: 7 * 6,
            pages: 1,
        };
        let err = doc.validate().unwrap_err().to_string();
        assert!(err.contains("too wide"), "unexpected error: {err}");

        // 6 cols should fit.
        let ok_doc = Document { cols: 6, ..doc };
        assert!(ok_doc.validate().is_ok());
    }

    #[test]
    fn cell_size_cm_matches_toml_fixtures() {
        // addition-basic-d3-op2-blank: 3-digit operands → 2.6 × 3.5
        let add = WorksheetType::Add {
            digits: vec![DigitRange::fixed(3), DigitRange::fixed(3)],
            carry: CarryMode::Any,
            binary: false,
        };
        assert_eq!(add.cell_size_cm(3), (2.6, 3.5));

        // multiplication-basic-d3x3-blank: 3×3 → 4.2 × 6.5 (width from
        // the 6-digit product, which sets the stack's box)
        let mul_3x3 = WorksheetType::Multiply {
            digits: vec![DigitRange::fixed(3), DigitRange::fixed(3)],
        };
        assert_eq!(mul_3x3.cell_size_cm(3), (4.2, 6.5));

        // multiplication-basic-d2x2-blank / d3x2-blank: 2-digit multiplier
        // drives 5.5 cm height regardless of multiplicand width.
        let mul_3x2 = WorksheetType::Multiply {
            digits: vec![DigitRange::fixed(3), DigitRange::fixed(2)],
        };
        assert_eq!(mul_3x2.cell_size_cm(3), (3.7, 5.5));

        // multiplication-basic-d*-grid: the grid sets the width once it
        // outgrows the stack's box; the height is one row per line of
        // working. (The fixtures hold the largest operands, so the
        // declared width there can only match or exceed the formula.)
        let mul_grid = |top: u32, bot: u32| WorksheetType::Multiply {
            digits: vec![DigitRange::fixed(top), DigitRange::fixed(bot)],
        };
        assert_eq!(mul_grid(2, 2).cell_size_cm_for(2, true), (3.1, 5.0));
        assert_eq!(mul_grid(3, 2).cell_size_cm_for(3, true), (3.7, 5.0));
        assert_eq!(mul_grid(3, 3).cell_size_cm_for(3, true), (4.2, 5.7));
        assert_eq!(mul_grid(4, 4).cell_size_cm_for(4, true), (5.3, 6.4));
        assert_eq!(mul_grid(2, 1).cell_size_cm_for(2, true), (2.6, 3.6));
        // Grid off: unchanged.
        assert_eq!(mul_grid(2, 2).cell_size_cm_for(2, false), (3.1, 5.5));

        // Types without a grid ignore the flag.
        assert_eq!(add.cell_size_cm_for(3, true), add.cell_size_cm(3));
        let long = WorksheetType::LongDivision {
            digits: DigitRange::fixed(3),
            remainder: false,
            style: DivisionStyle::Bracket,
        };
        assert_eq!(long.cell_size_cm_for(3, true), long.cell_size_cm(3));

        // division-long-d3-no-remainder: 3-digit dividend → 3.8 × 8.0.
        // With remainder=true the cell widens by 1.2cm to fit the
        // `Q r N` answer key suffix.
        let long_d3 = WorksheetType::LongDivision {
            digits: DigitRange::fixed(3),
            remainder: false,
            style: Default::default(),
        };
        assert_eq!(long_d3.cell_size_cm(3), (3.8, 8.0));
        let long_d3_rem = WorksheetType::LongDivision {
            digits: DigitRange::fixed(3),
            remainder: true,
            style: Default::default(),
        };
        assert_eq!(long_d3_rem.cell_size_cm(3), (5.0, 8.0));

        // triangle-angles-worked / line-angles-worked: 17.6 × 3.6 less
        // the fixture's 0.15cm padding per side, plus the 0.35cm
        // separator inset per side.
        for ws in [WorksheetType::TriangleAngles { step: 5, right: false }, WorksheetType::LineAngles { rays: 2 }] {
            let (w, h) = ws.cell_size_cm(3);
            assert!((w - 18.0).abs() < 1e-4 && (h - 4.0).abs() < 1e-4, "{ws:?}: {w} × {h}");
        }

        // multiplication-drill-d1x1: 4.5 × 1.0
        let mult_drill = WorksheetType::MultiplicationDrill {
            multiplicand: vec![DigitRange::fixed(7)],
            multiplier: DigitRange::new(1, 10),
        };
        assert_eq!(mult_drill.cell_size_cm(1), (4.5, 1.0));

        // fraction-multiplication-unit-d2: 6.0 × 2.8
        let frac = WorksheetType::FractionMultiply {
            denominators: vec![2, 3, 4],
            min_whole: 1,
            max_whole: 99,
            unit_only: true,
        };
        assert_eq!(frac.cell_size_cm(2), (6.0, 2.8));

        // algebra-two-step-small-form0: 7.3 × 4.1 (all ranges ≤ 30)
        let alg_small = WorksheetType::AlgebraTwoStep {
            a_range: DigitRange::new(2, 12),
            b_range: DigitRange::new(1, 30),
            x_range: DigitRange::new(0, 20),
            variable: "x".into(),
            implicit: false,
            mix_forms: false,
        };
        assert_eq!(alg_small.cell_size_cm(2), (7.3, 4.1));

        // algebra-one-step-add (small): 6.2 × 2.6 (all ranges ≤ 30).
        let one_step_small = WorksheetType::AlgebraOneStep {
            a_range: DigitRange::new(2, 10),
            b_range: DigitRange::new(1, 30),
            x_range: DigitRange::new(0, 20),
            variable: "x".into(),
            add: true,
            subtract: true,
            multiply: false,
            divide: false,
        };
        assert_eq!(one_step_small.cell_size_cm(2), (6.2, 2.6));

        // algebra-one-step-large (b up to 99): 6.5 × 2.6.
        let one_step_large = WorksheetType::AlgebraOneStep {
            a_range: DigitRange::new(2, 10),
            b_range: DigitRange::new(1, 99),
            x_range: DigitRange::new(0, 20),
            variable: "x".into(),
            add: true,
            subtract: true,
            multiply: false,
            divide: false,
        };
        assert_eq!(one_step_large.cell_size_cm(3), (6.5, 2.6));
    }
}
