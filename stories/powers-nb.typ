#import "/lib/problems/powers/powers.typ": powers-problem
#set page(width: auto, height: auto, margin: 0.5em)

// Norwegian notation: · for multiplication.
#powers-problem((3, 4, 81), mode: "worked", opts: (operator: [#sym.dot.op], widest: (4, 4), widest-power: (4, 4)), debug: true)
