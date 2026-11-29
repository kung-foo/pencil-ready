// Drawing-options gallery for geometry-triangle-angles-problem.
// Rendered by `cargo run --release --example triangle_lab -p pencil-ready-core`.
// Rows = drawing variants, columns = sample triangles.

#import "/lib/problems/geometry/triangle-angles.typ": triangle-figure as tri
#import "/lib/problems/shared.typ": body-font

#set page(width: auto, height: auto, margin: 1em)
#set text(font: body-font, size: 9pt)

// (angles, unknown, apex, flip)
#let samples = (
  ((60, 60, 60), 2, 2, false),
  ((90, 35, 55), 1, 2, false),
  ((90, 35, 55), 0, 2, false),
  ((120, 35, 25), 0, 0, false),
  ((120, 35, 25), 2, 1, false),
  ((15, 70, 95), 0, 2, false),
  ((50, 65, 65), 1, 0, true),
  ((25, 20, 135), 2, 2, false),
)

#let variants = (
  ("arc · inside", (mark: "arc", label: "inside"), "blank"),
  ("arc · auto", (mark: "arc", label: "auto"), "blank"),
  ("wedge · auto", (mark: "wedge", label: "auto"), "blank"),
  ("none · outside", (mark: "none", label: "outside"), "blank"),
  ("arc · auto · names", (mark: "arc", label: "auto", vertex-names: ("A", "B", "C")), "blank"),
  ("arc · auto · answer", (mark: "arc", label: "auto", answer-color: rgb("#c0392b")), "answer-only"),
)

#grid(
  columns: (auto,) + (auto,) * samples.len(),
  gutter: 0.6em,
  align: horizon,
  [], ..samples.map(s => text(size: 8pt, s.at(0).map(str).join("/") + " ?" + str(s.at(1)) + " apex" + str(s.at(2)) + if s.at(3) { " flip" } else { "" })),
  ..variants.map(((name, opts, mode)) => (
    strong(name),
    ..samples.map(s => tri(s, mode: mode, opts: opts, debug: true)),
  )).flatten(),
)
