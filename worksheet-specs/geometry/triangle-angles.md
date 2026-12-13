# Angles in a triangle

## Goals

* Find a missing angle as 180° minus the sum of the other two
* Spot a right angle from its square mark, without a number beside it
* Check by adding all three angles back up to 180°

## Dependencies

* Column addition and subtraction with three-digit numbers
* The angles in a triangle add up to 180°
* The square mark for a right angle
* Angles on a straight line

## Example

Figure: an obtuse triangle with 115° at the top corner, 40° at the
bottom-left and x at the bottom-right. Open space beside it for two
written sums, `x = ____°` bottom-right.

```
blank:    (figure)                          x = ____°

solved:     115        180
          +  40      − 155
          ─────      ─────
            155         25                  x = 25°
```

## Levels

* Level 1: Right triangles: one angle is always a given 90°, shown with
  its square mark and a "90°" label; x is one of the acute angles;
  multiples of 5 (e.g. 90°, 35°, x = 55°)
* Level 2: Any triangle: acute, right or obtuse, multiples of 5; a right
  angle, when one comes up, shows only its square (e.g. 115°, 40°,
  x = 25°)
* Level 3: Any whole degrees: any shape, angles not rounded to 5
  (e.g. 73°, 48°, x = 59°)

## Options

* None beyond the levels. The API's `step` (1, 5 or 10, default 5) and
  `right` (default off) are what the levels set

## Notes

* Every angle is between 15° and 140°: narrower corners leave no room
  for the arc and label, wider ones flatten the triangle to a sliver
* Problems are drawn from distinct angle sets ({35, 55, 90}); each gets
  a shuffled vertex order, a random unknown, a base side and a 25%
  chance of pointing apex-down, so repeats still look different
* The smallest angle never sits at the apex (a tall thin triangle
  shrinks to fit the wide cell)
* Without the right-triangle level the unknown can be the right angle;
  with it, never
* Pad with duplicates when the pool is short: level 1 has only seven
  sets (15°/75° … 45°/45°)
* The worked sums always add the two given angles then subtract from
  180, even on level 1 where 90° − a would do
* One column, 5 rows per page; the answer key fills only the answer
  line, the figure keeps x

## TODO

* [idea] `step=10` is accepted by the API but no level uses it (with `right`
  it gives only three sets: 20/70, 30/60, 40/50)
* [idea] Right triangles in whole degrees (`step=1&right=true`) aren't reachable
  from the configurator
