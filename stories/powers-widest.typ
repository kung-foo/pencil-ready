#import "/lib/problems/powers/powers.typ": powers-problem
#set page(width: auto, height: auto, margin: 0.5em)

// Level 2's widest cell: 8⁵, five factors and a five-digit answer.
#powers-problem((8, 5, 32768), mode: "worked", opts: (widest: (8, 5), widest-power: (8, 5)), debug: true)
