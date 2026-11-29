//! Angles on a straight line: rays from one point on a line split its
//! 180° into angles; all but one are given, find x.
//!
//! - one ray (level 1): two angles, `x = 180° − a`
//! - two rays (level 2): three angles, `x = 180° − (a + b)`
//!
//! Every angle is a whole number of degrees, at least [`MIN_ANGLE`]
//! (narrower ones push their label too far out along the bisector for
//! the figure's box), and never 90° — a right angle is its own idea
//! (the square mark), and on one ray `180 − 90` gives the answer away.
//!
//! Problems are drawn from distinct angle sets (ordered along the line,
//! so a set and its mirror image both occur), then each gets a random
//! unknown and an up / down orientation.
//!
//! Problem tuple: `[..angles, unknown, flip]` — see
//! `lib/problems/geometry/line-angles.typ`.

use crate::rng::{Rng, SliceShuffle};
use crate::{ComponentOpts, Sheet, WorksheetParams, WorksheetType};

/// Smallest angle. `crates/core/examples/triangle_lab.rs` renders every
/// candidate set to check it fits.
pub(crate) const MIN_ANGLE: u32 = 25;

/// Smallest middle angle with two rays. Its bisector can point straight
/// up, so a narrower one pushes its label above the figure's box (the
/// lab's sweep fails below 27°).
pub(crate) const MIN_MIDDLE_ANGLE: u32 = 30;

/// Rays the generator accepts: one (two angles) or two (three).
pub(crate) const RAYS: [u32; 2] = [1, 2];

/// Share of problems with the ray pointing down, for variety.
const FLIP_P: f64 = 0.25;

pub fn generate(params: &WorksheetParams) -> anyhow::Result<Sheet> {
    Ok(Sheet {
        worksheet: params.worksheet.clone(),
        problems: generate_problems(params),
        opts: ComponentOpts {
            operator: String::new(),
            divide_operator: String::new(),
            width_cm: 0.0,
            answer_rows: 0,
            pad_width: 0,
            implicit: false,
            variable: "x".to_string(),
            decimal_places: Vec::new(),
            reserve_remainder: false,
        },
    })
}

/// Every angle set for `rays` rays: `rays + 1` angles along the line,
/// each at least [`MIN_ANGLE`] (the middle one [`MIN_MIDDLE_ANGLE`]),
/// none 90°, summing to 180.
pub fn candidates(rays: u32) -> Vec<Vec<u32>> {
    let ok = |a: u32| a >= MIN_ANGLE && a != 90;
    let mut out = Vec::new();
    for a in MIN_ANGLE..=180 - MIN_ANGLE {
        if rays == 1 {
            if ok(a) && ok(180 - a) {
                out.push(vec![a, 180 - a]);
            }
            continue;
        }
        for b in MIN_MIDDLE_ANGLE..=180 - MIN_ANGLE - a {
            let c = 180 - a - b;
            if ok(a) && ok(b) && ok(c) {
                out.push(vec![a, b, c]);
            }
        }
    }
    out
}

fn generate_problems(params: &WorksheetParams) -> Vec<Vec<u32>> {
    let rays = match &params.worksheet {
        WorksheetType::LineAngles { rays } => *rays,
        _ => unreachable!(),
    };
    let mut rng = Rng::from_seed(params.seed);
    let mut pool = candidates(rays);
    pool.shuffle(&mut rng);
    let total = params.total_problems() as usize;
    pool.truncate(total);
    crate::pad_with_duplicates(&mut pool, total, &mut rng);
    pool.into_iter()
        .map(|mut set| {
            let unknown = rng.gen_range(0..set.len() as u32);
            let flip = rng.gen_bool(FLIP_P) as u32;
            set.extend([unknown, flip]);
            set
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Locale, Paper};

    fn params(rays: u32, n: u32) -> WorksheetParams {
        WorksheetParams {
            worksheet: WorksheetType::LineAngles { rays },
            num_problems: n,
            cols: 1,
            paper: Paper::default(),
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
        }
    }

    #[test]
    fn angles_are_valid_and_distinct() {
        for rays in RAYS {
            let probs = generate_problems(&params(rays, 40));
            for p in &probs {
                let (angles, tail) = p.split_at(rays as usize + 1);
                assert_eq!(angles.iter().sum::<u32>(), 180, "{p:?}");
                assert!(angles.iter().all(|&a| a >= MIN_ANGLE && a != 90), "{p:?}");
                if rays == 2 {
                    assert!(angles[1] >= MIN_MIDDLE_ANGLE, "{p:?}");
                }
                assert!(tail[0] <= rays && tail[1] < 2, "{p:?}");
            }
            let mut sets: Vec<&[u32]> = probs.iter().map(|p| &p[..rays as usize + 1]).collect();
            sets.sort();
            sets.dedup();
            assert_eq!(sets.len(), 40, "rays {rays}");
        }
    }
}
