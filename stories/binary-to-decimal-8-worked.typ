#import "/lib/problems/binary/to-decimal.typ": binary-to-decimal-problem
#set page(width: auto, height: auto, margin: 0.5em)

// 8 places with place values, worked: the widest cell (128 in the
// place row, 2⁷ and 128 in the last row).
#binary-to-decimal-problem((181,), mode: "worked", opts: (bits: 8, place-values: true), debug: true)
