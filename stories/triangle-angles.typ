#import "/lib/problems/geometry/triangle-angles.typ": geometry-triangle-angles-problem
// Full-width row: the page body is the cell width the worksheet gives
// it (18cm content area minus the separator inset on both sides).
#set page(width: 17.3cm + 1em, height: auto, margin: 0.5em)

// Blank, level 1: a right triangle, the 90° labelled beside its square.
#geometry-triangle-angles-problem((90, 35, 55, 1, 2, 0), debug: true)
