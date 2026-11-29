#import "/lib/problems/geometry/line-angles.typ": geometry-line-angles-problem
// Full-width row: the page body is the cell width the worksheet gives
// it (18cm content area minus the separator inset on both sides).
#set page(width: 17.3cm + 1em, height: auto, margin: 0.5em)

// Level 1, blank: one ray up, x on the left of a 35° angle.
#geometry-line-angles-problem((35, 145, 1, 0), debug: true)
