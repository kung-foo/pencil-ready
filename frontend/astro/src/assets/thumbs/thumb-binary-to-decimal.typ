// Thumbnail: one worked 4-digit number, 1011 = 11, with each digit,
// value and the sum in the handwriting font. US notation (×);
// thumb-binary-to-decimal-nb.typ is the Norwegian one.
#import "/lib/thumb-page.typ": thumb-page, thumb-answer-style
#import "/lib/problems/binary/to-decimal.typ": binary-to-decimal-problem

#show: thumb-page.with(width: 205pt)

#align(center + horizon, binary-to-decimal-problem(
  (11,),
  mode: "worked",
  opts: (bits: 4, operator: [#sym.times], ..thumb-answer-style),
))
