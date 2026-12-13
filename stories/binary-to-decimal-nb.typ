#import "/lib/problems/binary/to-decimal.typ": binary-to-decimal-problem
#set page(width: auto, height: auto, margin: 0.5em)

// Norwegian notation: · for multiplication. 8 places, blank.
#binary-to-decimal-problem((45,), opts: (bits: 8, operator: [#sym.dot.op]), debug: true)
