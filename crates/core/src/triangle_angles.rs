//! Angles in a triangle — two angles given, find the third
//! (`x = 180° − a − b`).
//!
//! Every angle is a multiple of `step`, at least [`MIN_ANGLE`]
//! (narrower corners leave no room for the arc and its label) and at
//! most [`MAX_ANGLE`] (wider ones flatten the triangle to a sliver). With
//! `right`, one angle is always 90° and the unknown is one of the two
//! acute angles: the right angle is the given fact, so the sum is
//! really `90° − a`.
//!
//! Problems are drawn from distinct angle sets (`{35, 55, 90}`), then
//! each gets a random vertex order, unknown, base side and up/down
//! orientation, so repeats on a small pool still look different. The
//! smallest angle never sits at the apex: that puts the shortest side
//! on the base, and a tall, thin triangle shrinks to fit the wide cell.
//!
//! Problem tuple: `[a, b, c, unknown, apex, flip]` — see
//! `lib/problems/geometry/triangle-angles.typ`.

use crate::rng::{Rng, SliceShuffle};
use crate::{ComponentOpts, Sheet, WorksheetParams, WorksheetType};

/// Smallest angle drawn. Below this the arc and its label stop reading
/// (see the drawing lab, `crates/core/examples/triangle_lab.rs`).
pub(crate) const MIN_ANGLE: u32 = 15;

/// Largest angle drawn.
pub(crate) const MAX_ANGLE: u32 = 140;

/// Steps the generator accepts: every angle is a multiple of one.
pub(crate) const STEPS: [u32; 3] = [1, 5, 10];

/// Share of problems drawn apex-down, for variety.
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

/// Smallest multiple of `step` that is at least [`MIN_ANGLE`].
fn min_angle(step: u32) -> u32 {
    MIN_ANGLE.div_ceil(step) * step
}

/// Every distinct angle set `a ≤ b ≤ c` for the configuration.
pub(crate) fn candidates(step: u32, right: bool) -> Vec<[u32; 3]> {
    let lo = min_angle(step);
    let mut out = Vec::new();
    if right {
        for a in (lo..=45).step_by(step as usize) {
            let b = 90 - a;
            if b >= a && b >= lo {
                out.push([a, b, 90]);
            }
        }
        return out;
    }
    for a in (lo..=60).step_by(step as usize) {
        for b in (a..=180).step_by(step as usize) {
            let Some(c) = 180u32.checked_sub(a + b) else { break };
            if c >= b && c <= MAX_ANGLE {
                out.push([a, b, c]);
            }
        }
    }
    out
}

fn generate_problems(params: &WorksheetParams) -> Vec<Vec<u32>> {
    let (step, right) = match &params.worksheet {
        WorksheetType::TriangleAngles { step, right } => (*step, *right),
        _ => unreachable!(),
    };
    let mut rng = Rng::from_seed(params.seed);
    let mut pool = candidates(step, right);
    pool.shuffle(&mut rng);
    let total = params.total_problems() as usize;
    pool.truncate(total);
    crate::pad_with_duplicates(&mut pool, total, &mut rng);
    pool.into_iter()
        .map(|set| {
            let mut angles = set.to_vec();
            angles.shuffle(&mut rng);
            // With `right`, the 90° is given: pick the unknown among
            // the other two.
            let choices: Vec<u32> = (0..3u32).filter(|&i| !right || angles[i as usize] != 90).collect();
            let unknown = choices[rng.gen_range(0..choices.len())];
            let smallest = *angles.iter().min().unwrap();
            let apexes: Vec<u32> = (0..3u32).filter(|&i| angles[i as usize] > smallest).collect();
            let apex = if apexes.is_empty() { rng.gen_range(0..3u32) } else { apexes[rng.gen_range(0..apexes.len())] };
            let flip = rng.gen_bool(FLIP_P) as u32;
            vec![angles[0], angles[1], angles[2], unknown, apex, flip]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Locale, Paper};

    fn params(step: u32, right: bool, n: u32) -> WorksheetParams {
        WorksheetParams {
            worksheet: WorksheetType::TriangleAngles { step, right },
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
    fn angles_are_valid() {
        for step in STEPS {
            for right in [false, true] {
                for p in generate_problems(&params(step, right, 30)) {
                    let (angles, unknown) = (&p[0..3], p[3] as usize);
                    assert_eq!(angles.iter().sum::<u32>(), 180, "{p:?}");
                    for &a in angles {
                        assert!(a >= MIN_ANGLE && a <= MAX_ANGLE && a % step == 0, "step {step}: {p:?}");
                    }
                    let smallest = *angles.iter().min().unwrap();
                    assert!(angles[p[4] as usize] > smallest || angles.iter().all(|&a| a == smallest), "{p:?}");
                    assert!(p[3] < 3 && p[4] < 3 && p[5] < 2, "{p:?}");
                    if right {
                        assert!(angles.contains(&90), "{p:?}");
                        assert_ne!(angles[unknown], 90, "right angle is given: {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn candidate_pools() {
        // Right, multiples of 5: 15+75 … 45+45.
        assert_eq!(candidates(5, true).len(), 7);
        assert!(candidates(5, false).len() > 50);
        assert!(candidates(1, false).len() > candidates(5, false).len());
    }

    #[test]
    fn sets_are_distinct_when_the_pool_allows() {
        let probs = generate_problems(&params(5, false, 5));
        let mut sets: Vec<Vec<u32>> = probs
            .iter()
            .map(|p| {
                let mut s = p[0..3].to_vec();
                s.sort();
                s
            })
            .collect();
        sets.sort();
        sets.dedup();
        assert_eq!(sets.len(), 5, "{probs:?}");
    }
}
