//! Binary to decimal: write each digit of a binary number times its
//! power of 2, then add.
//!
//! ```text
//!   1 0 1 1
//!   | | | └── 1 × 2⁰ = 1
//!   | | └──── 1 × 2¹ = 2
//!   | └────── 0 × 2² = 0
//! + └──────── 1 × 2³ = 8
//!   ──────────────────────
//!                       11
//! ```
//!
//! Every number is written with all `bits` places (`0101`), so every
//! power appears in every problem; all zeros is left out. A blank
//! problem prints the scaffold above with blanks for the digits, the
//! values and the sum. Spec: `worksheet-specs/binary/binary-to-decimal.md`.
//!
//! Problem tuple: `[value]`; the place count comes from the worksheet
//! (`bits` opt). See `lib/problems/binary/to-decimal.typ`.

use crate::rng::{Rng, SliceShuffle};
use crate::{ComponentOpts, Sheet, WorksheetParams, WorksheetType};

/// Place counts the API accepts. Levels use 4 and 8.
pub(crate) const MIN_BITS: u32 = 2;
pub(crate) const MAX_BITS: u32 = 8;

pub fn generate(params: &WorksheetParams) -> anyhow::Result<Sheet> {
    // Same locale glyph as the other multiplication sheets: `×` in the
    // US, `·` in Norway; `--symbol` wins.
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

fn bits(ws: &WorksheetType) -> u32 {
    match ws {
        WorksheetType::BinaryToDecimal { bits, .. } => *bits,
        _ => unreachable!(),
    }
}

// Worked cell sizes in cm for 2-8 places (index `bits - 2`), measured
// from the component at the scaffold text size; `binary-to-decimal-*`
// in `generated/cell-sizes.toml` records 4 and 8. The width covers the
// widest values (2^(bits-1) and the all-ones sum). The place-value row
// adds less height at 7-8 places, where its text shrinks to fit 128.
const MEASURED_W: [f32; 7] = [5.606, 6.114, 6.622, 7.130, 7.638, 8.172, 8.680];
const MEASURED_H: [f32; 7] = [3.189, 3.866, 4.544, 5.221, 5.898, 6.576, 7.253];
const MEASURED_H_PLACE_VALUES: [f32; 7] = [3.821, 4.499, 5.176, 5.823, 6.501, 7.178, 7.654];
/// Breathing room per side, as the fixtures add (`CELL_PADDING_CM` in
/// `examples/common/fixtures.rs`).
const CELL_PADDING_CM: f32 = 0.15;

/// Cell size in cm, padding included. 8 places comes to 9.0cm wide:
/// two columns, just.
pub(crate) fn cell_size_cm(bits: u32, place_values: bool) -> (f32, f32) {
    let i = (bits.clamp(MIN_BITS, MAX_BITS) - MIN_BITS) as usize;
    let h = if place_values {
        MEASURED_H_PLACE_VALUES[i]
    } else {
        MEASURED_H[i]
    };
    (
        crate::ceil_mm(MEASURED_W[i] + 2.0 * CELL_PADDING_CM),
        crate::ceil_mm(h + 2.0 * CELL_PADDING_CM),
    )
}

/// Every number with `bits` places, all zeros left out: 1 to 2ᵇⁱᵗˢ − 1.
pub fn pool_size(bits: u32) -> u32 {
    (1 << bits) - 1
}

fn generate_problems(params: &WorksheetParams) -> Vec<Vec<u32>> {
    let bits = bits(&params.worksheet);
    let mut rng = Rng::from_seed(params.seed);
    let mut pool: Vec<u32> = (1..=pool_size(bits)).collect();
    pool.shuffle(&mut rng);
    // The first problem is the worked example when the sheet solves one:
    // lead with a number that has at least two 1s and a 0, so the
    // example shows both a sum and a place that adds nothing. Chosen
    // from the whole pool before it's cut to size, so a short sheet
    // still gets one. 2 places have none (01, 10, 11).
    let ordinary = |v: u32| v.count_ones() >= 2 && v.count_ones() < bits;
    if let Some(i) = pool.iter().position(|&v| ordinary(v)) {
        pool.swap(0, i);
    }
    let total = params.total_problems() as usize;
    pool.truncate(total);
    crate::pad_with_duplicates(&mut pool, total, &mut rng);
    pool.into_iter().map(|v| vec![v]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Locale, Paper};

    fn params(bits: u32, n: u32, seed: u64) -> WorksheetParams {
        WorksheetParams {
            worksheet: WorksheetType::BinaryToDecimal {
                bits,
                place_values: false,
                plain: false,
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
    fn numbers_fit_the_places_and_skip_zero() {
        for bits in [4, 8] {
            for seed in 0..20 {
                for p in generate_problems(&params(bits, 12, seed)) {
                    assert!(p[0] >= 1 && p[0] < 1 << bits, "{bits} bits: {p:?}");
                }
            }
        }
    }

    #[test]
    fn no_repeats_until_the_pool_runs_out() {
        let mut vals: Vec<u32> = generate_problems(&params(8, 12, 3))
            .into_iter()
            .map(|p| p[0])
            .collect();
        vals.sort();
        vals.dedup();
        assert_eq!(vals.len(), 12);
        // 4 places have 15 numbers; asking for 20 repeats some.
        assert_eq!(generate_problems(&params(4, 20, 3)).len(), 20);
    }

    #[test]
    fn cells_per_page() {
        // Level 1 (4 places): 2 columns × 4 rows; level 2 (8): 2 × 2.
        assert_eq!(cell_size_cm(4, false), (7.0, 4.9));
        assert_eq!(cell_size_cm(8, false), (9.0, 7.6));
        assert_eq!(cell_size_cm(8, true), (9.0, 8.0));
    }

    #[test]
    fn worked_example_has_ones_and_a_zero() {
        // Short sheets too: the choice is made before the pool is cut.
        for n in [1, 2, 3, 8] {
            for seed in 0..200 {
                let v = generate_problems(&params(4, n, seed))[0][0];
                assert!(v.count_ones() >= 2 && v.count_ones() < 4, "{n} problems, seed {seed}: {v:04b}");
            }
        }
        // 2 places have no such number; the sheet still renders.
        assert_eq!(generate_problems(&params(2, 3, 1)).len(), 3);
    }
}
