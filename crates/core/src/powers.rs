//! Powers: evaluate `bᵉ` by writing it out as repeated multiplication.
//!
//! ```text
//!   3⁴ = 3 · 3 · 3 · 3
//!      = 81
//! ```
//!
//! `b⁰` and `b¹` have nothing to write out, so they solve on one row
//! (`5⁰ = 1`, `5¹ = 5`). `0⁰` is excluded.
//!
//! Problems are drawn from every `(base, exponent)` pair in the two
//! ranges whose answer is at most [`MAX_ANSWER`], without repeats until
//! the pool runs out. When the ranges allow it, a sheet always carries
//! at least one `b⁰` with `b > 0` and one `1ʸ` with `y ≥ 2`: the two
//! rules a student tends to get wrong by multiplying.
//!
//! Problem tuple: `[base, exponent, answer]` — see
//! `lib/problems/powers/powers.typ`.

use crate::rng::{Rng, SliceShuffle};
use crate::{ComponentOpts, DigitRange, Sheet, WorksheetParams, WorksheetType};

/// Largest base the API accepts.
pub(crate) const MAX_BASE: u32 = 12;
/// Largest exponent the API accepts.
pub(crate) const MAX_EXPONENT: u32 = 10;
/// Pairs whose answer is larger than this are left out, so the answer
/// stays at six digits and the written-out row stays on the page.
pub(crate) const MAX_ANSWER: u64 = 999_999;

pub fn generate(params: &WorksheetParams) -> anyhow::Result<Sheet> {
    // Same locale glyph as the multiplication sheets: `×` in the US,
    // `·` in Norway; `--symbol` wins.
    let operator = params
        .symbol
        .clone()
        .unwrap_or_else(|| params.locale.multiply_symbol().to_string());
    Ok(Sheet {
        worksheet: params.worksheet.clone(),
        problems: generate_problems(params),
        opts: ComponentOpts {
            operator,
            divide_operator: String::new(),
            width_cm: 0.0,
            answer_rows: 0,
            pad_width: 0,
            implicit: false,
            variable: String::new(),
            decimal_places: Vec::new(),
            reserve_remainder: false,
        },
    })
}

fn ranges(ws: &WorksheetType) -> (DigitRange, DigitRange) {
    match ws {
        WorksheetType::Powers { base, exponent } => (*base, *exponent),
        _ => unreachable!(),
    }
}

/// `base^exponent`, or `None` for `0⁰` or answers past [`MAX_ANSWER`].
pub(crate) fn power(base: u32, exponent: u32) -> Option<u32> {
    if base == 0 && exponent == 0 {
        return None;
    }
    let v = (base as u64).checked_pow(exponent)?;
    (v <= MAX_ANSWER).then_some(v as u32)
}

/// Every `(base, exponent)` pair in the ranges with an answer in bounds.
pub(crate) fn candidates(base: DigitRange, exponent: DigitRange) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for b in base.min..=base.max {
        for e in exponent.min..=exponent.max {
            if power(b, e).is_some() {
                out.push((b, e));
            }
        }
    }
    out
}

/// `b⁰` with `b > 0`: anything to the power zero is 1.
fn is_zero_power(&(b, e): &(u32, u32)) -> bool {
    e == 0 && b > 0
}

/// `1ʸ` with `y ≥ 2`: one times itself is still one.
fn is_one_power(&(b, e): &(u32, u32)) -> bool {
    b == 1 && e >= 2
}

// Cell geometry, measured from the component at 18pt with `×` (wider
// than `·`, so one size serves both locales): see `powers-*` in
// `generated/cell-sizes.toml`. A row is a sum of glyph widths, so the
// width of any problem follows from its digit and operator counts.
const DIGIT_CM: f32 = 0.356;
/// An exponent digit, at the math font's 72% script size.
const EXP_DIGIT_CM: f32 = 0.256;
/// ` × ` between two factors, spaces included.
const OP_CM: f32 = 0.654;
/// The `=`, the column gutters and the box's side insets.
const FIXED_CM: f32 = 0.977;
/// Two rows with writing room between them (`powers-*` fixtures,
/// 2.27cm measured, plus the fixture padding).
pub(crate) const CELL_H_CM: f32 = 2.6;
/// Breathing room per side, as the fixtures add (`CELL_PADDING_CM` in
/// `examples/common/fixtures.rs`).
const CELL_PADDING_CM: f32 = 0.15;

fn digits(n: u32) -> f32 {
    crate::document::digit_count(n) as f32
}

/// Width of `bᵉ`.
fn lhs_cm(&(b, e): &(u32, u32)) -> f32 {
    digits(b) * DIGIT_CM + digits(e) * EXP_DIGIT_CM
}

/// Width of the right-hand column: the written-out row or the answer,
/// whichever is wider. `b⁰` and `b¹` have only the answer.
fn rhs_cm(&(b, e): &(u32, u32)) -> f32 {
    let answer = digits(power(b, e).unwrap_or(0)) * DIGIT_CM;
    if e < 2 {
        return answer;
    }
    let written = (e as f32) * digits(b) * DIGIT_CM + (e - 1) as f32 * OP_CM;
    written.max(answer)
}

/// The candidates with the widest left-hand side and the widest
/// right-hand column. They size every cell, so they're taken over the
/// whole pool rather than the problems drawn: every seed of the same
/// ranges lays out the same. The component measures these two pairs
/// itself (`widest-power`, `widest` opts).
pub(crate) fn widest(base: DigitRange, exponent: DigitRange) -> Option<((u32, u32), (u32, u32))> {
    let pool = candidates(base, exponent);
    let lhs = pool
        .iter()
        .copied()
        .max_by(|a, b| lhs_cm(a).total_cmp(&lhs_cm(b)))?;
    let rhs = pool
        .iter()
        .copied()
        .max_by(|a, b| rhs_cm(a).total_cmp(&rhs_cm(b)))?;
    Some((lhs, rhs))
}

/// Cell size in cm for these ranges, padding included.
pub(crate) fn cell_size_cm(base: DigitRange, exponent: DigitRange) -> (f32, f32) {
    let w = match widest(base, exponent) {
        Some((lhs, rhs)) => FIXED_CM + lhs_cm(&lhs) + rhs_cm(&rhs),
        None => FIXED_CM,
    };
    (crate::ceil_mm(w + 2.0 * CELL_PADDING_CM), CELL_H_CM)
}

/// Number of distinct problems the ranges can make.
pub fn pool_size(base: DigitRange, exponent: DigitRange) -> usize {
    candidates(base, exponent).len()
}

fn generate_problems(params: &WorksheetParams) -> Vec<Vec<u32>> {
    let (base, exponent) = ranges(&params.worksheet);
    let mut rng = Rng::from_seed(params.seed);
    let mut pool = candidates(base, exponent);
    pool.shuffle(&mut rng);
    let total = params.total_problems() as usize;
    if total == 0 || pool.is_empty() {
        return Vec::new();
    }
    let mut picked: Vec<(u32, u32)> = pool.iter().copied().take(total).collect();
    // Guarantee the two special rules, swapping a drawn problem for one
    // left in the pool. The swap skips problems that are themselves the
    // other rule, so a sheet with room for two keeps both.
    for rule in [is_zero_power as fn(&(u32, u32)) -> bool, is_one_power] {
        if picked.iter().any(rule) {
            continue;
        }
        let Some(&extra) = pool.iter().find(|p| rule(p)) else {
            continue;
        };
        let swappable: Vec<usize> = (0..picked.len())
            .filter(|&i| !is_zero_power(&picked[i]) && !is_one_power(&picked[i]))
            .collect();
        if swappable.is_empty() {
            continue;
        }
        let i = swappable[rng.gen_range(0..swappable.len())];
        picked[i] = extra;
    }
    crate::pad_with_duplicates(&mut picked, total, &mut rng);
    // The first problem is the worked example when the sheet solves one:
    // lead with an ordinary power (`3⁴`), not `0⁵` or `7¹`. A short
    // sheet may have drawn none; then one from the rest of the pool
    // takes the place of a drawn problem whose loss still leaves the
    // sheet its x⁰ and 1ʸ. Sheets that drew one are unchanged.
    let ordinary = |&(b, e): &(u32, u32)| b >= 2 && e >= 2;
    if !picked.iter().any(ordinary) {
        let extra = pool.iter().find(|p| ordinary(p)).copied();
        let keeps_rules = |i: usize| {
            let others = || picked.iter().enumerate().filter(move |&(j, _)| j != i).map(|(_, p)| p);
            (!picked.iter().any(is_zero_power) || others().any(is_zero_power))
                && (!picked.iter().any(is_one_power) || others().any(is_one_power))
        };
        let slot = (0..picked.len()).find(|&i| keeps_rules(i));
        if let (Some(extra), Some(slot)) = (extra, slot) {
            picked[slot] = extra;
        }
    }
    if let Some(i) = picked.iter().position(ordinary) {
        picked.swap(0, i);
    }
    picked
        .into_iter()
        .map(|(b, e)| vec![b, e, power(b, e).expect("candidate in bounds")])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Locale, Paper};

    fn params(base: (u32, u32), exponent: (u32, u32), n: u32, seed: u64) -> WorksheetParams {
        WorksheetParams {
            worksheet: WorksheetType::Powers {
                base: DigitRange::new(base.0, base.1),
                exponent: DigitRange::new(exponent.0, exponent.1),
            },
            num_problems: n,
            cols: 1,
            paper: Paper::default(),
            debug: false,
            seed: Some(seed),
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

    #[test]
    fn answers_are_powers_in_range() {
        for seed in 0..20 {
            let probs = generate_problems(&params((0, 8), (0, 5), 16, seed));
            assert_eq!(probs.len(), 16);
            for p in &probs {
                let (b, e, a) = (p[0], p[1], p[2]);
                assert!(b <= 8 && e <= 5, "{p:?}");
                assert_eq!(a as u64, (b as u64).pow(e), "{p:?}");
            }
        }
    }

    #[test]
    fn worked_example_is_an_ordinary_power() {
        // Short sheets too. 3 is the fewest that leaves a slot once the
        // x⁰ and 1ʸ rules have theirs.
        for n in [3, 4, 14] {
            for seed in 0..200 {
                let p = &generate_problems(&params((0, 8), (0, 5), n, seed))[0];
                assert!(p[0] >= 2 && p[1] >= 2, "{n} problems, seed {seed}: {p:?}");
            }
        }
    }

    #[test]
    fn zero_to_the_zero_is_excluded() {
        assert_eq!(power(0, 0), None);
        assert_eq!(power(0, 3), Some(0));
        assert_eq!(power(7, 0), Some(1));
        assert!(
            !candidates(DigitRange::new(0, 8), DigitRange::new(0, 5)).contains(&(0, 0))
        );
    }

    #[test]
    fn no_repeats_until_the_pool_runs_out() {
        let probs = generate_problems(&params((0, 8), (0, 5), 16, 7));
        let mut pairs: Vec<(u32, u32)> = probs.iter().map(|p| (p[0], p[1])).collect();
        pairs.sort();
        pairs.dedup();
        assert_eq!(pairs.len(), 16);
        // Level 1 has 16 pairs; asking for 20 repeats some, never fewer.
        assert_eq!(generate_problems(&params((1, 4), (1, 4), 20, 7)).len(), 20);
    }

    #[test]
    fn special_rules_always_appear_when_possible() {
        for seed in 0..200 {
            let probs = generate_problems(&params((0, 8), (0, 5), 12, seed));
            let pairs: Vec<(u32, u32)> = probs.iter().map(|p| (p[0], p[1])).collect();
            assert!(pairs.iter().any(is_zero_power), "seed {seed}: {pairs:?}");
            assert!(pairs.iter().any(is_one_power), "seed {seed}: {pairs:?}");
        }
        // No zero exponent in range: nothing to force, nothing breaks.
        let probs = generate_problems(&params((2, 4), (2, 4), 6, 1));
        assert!(probs.iter().all(|p| p[1] >= 2));
    }

    #[test]
    fn answers_stay_under_the_cap() {
        let pool = candidates(
            DigitRange::new(0, MAX_BASE),
            DigitRange::new(0, MAX_EXPONENT),
        );
        assert!(pool.iter().all(|&(b, e)| power(b, e).is_some()));
        assert!(!pool.contains(&(10, 6)), "10⁶ is past the cap");
        assert!(pool.contains(&(3, 10)), "3¹⁰ = 59049 fits");
    }

    #[test]
    fn widest_pairs_and_cell_width() {
        let r = DigitRange::new;
        assert_eq!(widest(r(1, 4), r(1, 4)), Some(((4, 4), (4, 4))));
        assert_eq!(widest(r(0, 8), r(0, 5)), Some(((8, 5), (8, 5))));
        // Seven one-digit factors (6⁷ or 7⁷) write wider than five
        // two-digit ones (12⁵); a two-digit base is the widest
        // left-hand side.
        let (lhs, rhs) = widest(r(6, 12), r(1, 7)).unwrap();
        assert_eq!(lhs.0, 12);
        assert_eq!(rhs.1, 7);
        // Measured worked cells (`powers-*` fixtures): 4⁴ 4.975cm,
        // 8⁵ 5.984cm, 3¹⁰ 11.289cm, plus 0.3cm padding, to the mm.
        assert_eq!(cell_size_cm(r(1, 4), r(1, 4)), (5.3, CELL_H_CM));
        assert_eq!(cell_size_cm(r(0, 8), r(0, 5)), (6.3, CELL_H_CM));
        assert_eq!(cell_size_cm(r(2, 3), r(0, 10)).0, 11.6);
    }
}
