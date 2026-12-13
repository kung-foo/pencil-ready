#import "/lib/problems/powers/powers.typ": powers-problem
#set page(width: auto, height: auto, margin: 0.5em)

// x⁰ has nothing to write out: one row, `5⁰ = 1`. Level 2 sizing.
#powers-problem((5, 0, 1), mode: "worked", opts: (widest: (8, 5), widest-power: (8, 5)), debug: true)
