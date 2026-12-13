// Norwegian variant of thumb-binary-to-decimal.typ: the same problem
// with · for multiplication. Served on /no/ by WorksheetThumb.astro.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/binary/to-decimal.typ": binary-to-decimal-problem

#show: thumb-page.with(width: 205pt)

#align(center + horizon, binary-to-decimal-problem(
  (11,),
  mode: "worked",
  opts: (bits: 4, operator: [#sym.dot.op], ..thumb-answer-style),
))
