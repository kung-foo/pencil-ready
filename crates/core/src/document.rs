//! Typst source emission. Takes a `Document` (owning a `Sheet` +
//! `Chrome` + `cols` + pagination fields) and returns the complete
//! `.typ` source — preamble, chrome via page.header/page.footer, then
//! a `#worksheet-grid(...)` call per page plus optional answer pages.
//!
//! Nothing in here generates problems, validates digit ranges, or
//! knows about RNGs — all of that lives in the per-worksheet
//! generators (add.rs, multiply.rs, …) which populate `Sheet`.

use anyhow::Result;

use crate::{
    ComponentOpts, DivisionStyle, Document, LocaleStrings, FOOTER_DESCENT_CM, FOOTER_PAD_BOTTOM_CM, HEADER_ASCENT_CM,
    HEADER_PAD_TOP_CM, MARGINS_CM, RenderMode, WorksheetType, chrome_height_cm,
    margin_top_for_chrome,
};

fn page_modes(is_answer_page: bool, solve_first: bool, len: usize) -> Vec<RenderMode> {
    if is_answer_page {
        vec![RenderMode::AnswerOnly; len]
    } else if solve_first {
        let mut v = vec![RenderMode::Blank; len];
        if let Some(slot) = v.first_mut() {
            *slot = RenderMode::Worked;
        }
        v
    } else {
        vec![RenderMode::Blank; len]
    }
}

/// Cell width in cm for the vertical-stack and horizontal-inline
/// primitives (and the long-division layout). Drives the `width`
/// opts key emitted for those components. Formulas match what
/// `render_inner_with_pad` computed pre-refactor.
pub(crate) fn box_width_cm(worksheet: &WorksheetType, max_digits: u32) -> f64 {
    match worksheet {
        WorksheetType::LongDivision { .. } => f64::max(3.0, max_digits as f64 * 0.6 + 1.2),
        WorksheetType::MultiplicationDrill { .. } | WorksheetType::DivisionDrill { .. } => {
            f64::max(6.0, max_digits as f64 * 1.2 + 4.0)
        }
        // Fraction + algebra set their widths internally; the value
        // emitted here is a grid hint, not consumed by the component.
        WorksheetType::FractionMultiply { .. } => 6.0,
        WorksheetType::FractionSimplify { .. } => 5.0,
        WorksheetType::FractionAdd { .. } | WorksheetType::FractionSubtract { .. } => 5.5,
        WorksheetType::FractionDecimalPercent { .. } => 8.9,
        WorksheetType::PercentOf { .. } => 8.6,
        WorksheetType::Gcf { .. } => 17.7,
        WorksheetType::FactorPairs { .. } => 4.4,
        WorksheetType::PrimeFactors { .. } => 8.3,
        WorksheetType::AlgebraTwoStep { .. } => 6.0,
        WorksheetType::AlgebraOneStep { .. } => 6.0,
        WorksheetType::AlgebraSquareRoot { .. } => 6.0,
        // Decimal worksheets: max_digits is already the encoded digit
        // count (int + dp); add 1 for the decimal point.
        WorksheetType::DecimalAdd { .. }
        | WorksheetType::DecimalSubtract { .. }
        | WorksheetType::DecimalMultiply { .. } => {
            f64::max(2.5, (max_digits + 1) as f64 * 0.55 + 0.4)
        }
        _ => f64::max(2.2, max_digits as f64 * 0.55 + 0.6),
    }
}

/// Max operand digit count across the actual generated problems.
/// Feeds `box_width_cm` — the UI-level formula wants the real max, not
/// the `WorksheetType::max_digits_bound` worst-case upper bound used
/// by `Document::validate`.
pub(crate) fn max_digits(problems: &[Vec<u32>]) -> u32 {
    problems
        .iter()
        .flat_map(|nums| nums.iter().map(|n| digit_count(*n)))
        .max()
        .unwrap_or(2)
}

pub fn digit_count(n: u32) -> u32 {
    if n == 0 { 1 } else { n.ilog10() + 1 }
}

fn header_name_arg(name: Option<&str>) -> String {
    match name {
        Some(n) if !n.is_empty() => typst_string_literal(n),
        _ => "none".to_string(),
    }
}

/// Escape a Rust string into a typst double-quoted literal. Backslashes
/// and quotes are the only characters with special meaning inside a
/// typst string; everything else passes through verbatim, including
/// non-ASCII unicode (typst sources are UTF-8).
fn typst_string_literal(s: &str) -> String {
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Whether this worksheet kind draws hairlines between grid cells.
/// Kinds whose cell holds several sub-figures need the rule to make it
/// unambiguous which working belongs to which problem; a single-figure
/// cell (one stack, one equation) reads fine without it. Not a user
/// param — the kind decides. Kinds that opt in must also add
/// `SEPARATOR_INSET_CM` to both axes in `cell_size_cm`.
/// Height the data line reserves, for a `WorksheetType::Mean`.
fn mean_data_height(worksheet: &WorksheetType) -> f32 {
    match worksheet {
        WorksheetType::Mean {
            count,
            digits,
            decimals,
            ..
        } => crate::mean::data_height_cm(count.max, digits.max, *decimals),
        _ => 0.0,
    }
}

/// Height the working area should fill, for a `WorksheetType::Mean`.
fn mean_fill(worksheet: &WorksheetType, row_height_cm: f32) -> f32 {
    match worksheet {
        WorksheetType::Mean {
            count,
            digits,
            decimals,
            ..
        } => crate::mean::fill_height_cm(row_height_cm, count.max, digits.max, *decimals),
        _ => 0.0,
    }
}

fn uses_separators(worksheet: &WorksheetType) -> bool {
    matches!(
        worksheet,
        WorksheetType::Mean { .. } | WorksheetType::TriangleAngles { .. } | WorksheetType::LineAngles { .. }
    )
}

/// Format a ComponentOpts dict as a typst expression, emitting only
/// the keys the current worksheet's component reads. Keeps the emitted
/// source tight (and easier to eyeball during debugging).
fn opts_body(
    worksheet: &WorksheetType,
    opts: &ComponentOpts,
    max_digits_for_opts: u32,
    row_height_cm: f32,
    strings: &LocaleStrings,
    grid: bool,
) -> String {
    let operator_arg = if opts.operator.is_empty() {
        "[]".to_string()
    } else {
        format!("[#{}]", opts.operator)
    };
    let remainder_prefix = typst_string_literal(strings.remainder_prefix);
    match worksheet {
        // Equation-style simple division renders with the drill's
        // horizontal primitive, which only takes the operator.
        WorksheetType::SimpleDivision {
            style: DivisionStyle::Equation,
            ..
        } => format!("operator: {operator_arg}"),
        WorksheetType::Add { .. }
        | WorksheetType::Subtract { .. }
        | WorksheetType::Multiply { .. }
        | WorksheetType::SimpleDivision { .. } => format!(
            "operator: {operator_arg}, width: {w}cm, answer-rows: {r}, pad-width: {p}{g}",
            w = opts.width_cm,
            r = opts.answer_rows,
            p = opts.pad_width,
            g = match worksheet.grid_cols() {
                Some(c) if grid => format!(", grid: true, grid-cols: {c}"),
                _ => String::new(),
            },
        ),
        WorksheetType::DecimalAdd { .. }
        | WorksheetType::DecimalSubtract { .. }
        | WorksheetType::DecimalMultiply { .. } => {
            // Decimal multiply renders with vertical-stack, which reads
            // answer-rows (partial products for a multi-digit multiplier).
            let rows = if matches!(worksheet, WorksheetType::DecimalMultiply { .. }) {
                format!(", answer-rows: {}", opts.answer_rows)
            } else {
                String::new()
            };
            let dp_inner = opts
                .decimal_places
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            // Typst array: trailing comma forces 1-tuple-as-array syntax
            // when there's a single entry; harmless for longer arrays.
            format!(
                "operator: {operator_arg}, width: {w}cm, decimal-places: ({dp},), \
                 decimal-sep: \"{sep}\"{rows}",
                w = opts.width_cm,
                dp = dp_inner,
                sep = strings.decimal_sep,
            )
        }
        // Equation layout sizes itself from the digits and lays out
        // its own working, so no width / answer-rows.
        WorksheetType::LongDivision {
            style: DivisionStyle::Equation,
            ..
        } => format!(
            "operator: {operator_arg}, reserve-remainder: {rr}, remainder-prefix: {remainder_prefix}",
            rr = opts.reserve_remainder,
        ),
        WorksheetType::LongDivision { .. } => format!(
            "width: {w}cm, answer-rows: {r}, reserve-remainder: {rr}, remainder-prefix: {remainder_prefix}",
            w = opts.width_cm,
            r = opts.answer_rows,
            rr = opts.reserve_remainder,
        ),
        WorksheetType::MultiplicationDrill { .. } | WorksheetType::DivisionDrill { .. } => {
            format!("operator: {operator_arg}")
        }
        WorksheetType::FractionMultiply { .. } => format!("operator: {operator_arg}"),
        // Simplification has no operator / no opts — the fraction bar
        // and `=` are universal. `:` interpolates into `(:)` which is
        // typst's empty-dict literal (as opposed to `()`, an empty array).
        WorksheetType::FractionSimplify { .. } => ":".to_string(),
        WorksheetType::PercentOf { .. } => format!(
            "operator: {operator_arg}, percent-suffix: {pct}, of: {of}, decimal-sep: {sep}",
            sep = typst_string_literal(strings.decimal_sep),
            pct = typst_string_literal(strings.percent_suffix),
            of = typst_string_literal(strings.percent_of),
        ),
        WorksheetType::FactorPairs { exact_rows, .. } => format!(
            "operator: {operator_arg}, rows: {}, exact-rows: {exact_rows}",
            opts.answer_rows
        ),
        WorksheetType::PrimeFactors { .. } => format!("operator: {operator_arg}"),
        WorksheetType::Gcf { slots, .. } => format!(
            "label: {}, slots: {slots}",
            typst_string_literal(strings.gcf_label)
        ),
        WorksheetType::FractionDecimalPercent { .. } => format!(
            "decimal-sep: {sep}, percent-suffix: {pct}",
            sep = typst_string_literal(strings.decimal_sep),
            pct = typst_string_literal(strings.percent_suffix),
        ),
        WorksheetType::FractionAdd { relation, .. }
        | WorksheetType::FractionSubtract { relation, .. } => format!(
            "operator: {operator_arg}, subtract: {s}, rows: {r}",
            s = matches!(worksheet, WorksheetType::FractionSubtract { .. }),
            r = crate::fraction_add_rows(*relation),
        ),
        // Mean composes two primitives, so it needs geometry for both
        // halves. The divide half is sized off the sum's digit count
        // (`max_digits` here is already that bound) and gets 2 rows of
        // work space per dividend digit, matching the long-division
        // worksheet's own convention. `scaffold` reads straight off the
        // worksheet variant rather than ComponentOpts — it's a render
        // choice, not generated data.
        WorksheetType::Mean {
            scaffold,
            count,
            digits,
            decimals,
            ..
        } if !crate::mean::uses_scaffold_layout(count.max, *decimals) => {
            // Open-workspace layout: no stack, no bracket, so the only
            // geometry the component needs is where to wrap the data
            // line and how much blank space to reserve under it.
            let _ = (scaffold, digits);
            format!(
                "layout: \"workspace\", decimal-places: {dp}, data-size: {ds}pt, \
                 data-width: {dw}cm, data-height: {dh}cm, work-height: {wh}cm, \
                 decimal-sep: \"{sep}\", mean-label: \"{ml}\"",
                sep = strings.decimal_sep,
                ml = strings.mean_label,
                dp = if *decimals { 1 } else { 0 },
                ds = crate::mean::WORKSPACE_DATA_LINE_PT,
                dw = crate::mean::data_line_wrap_width_cm(),
                wh = crate::mean::fill_height_cm(row_height_cm, count.max, digits.max, *decimals),
                dh = crate::mean::data_height_cm(count.max, digits.max, *decimals),
            )
        }
        // Fills the row the grid laid out (minus the separator inset), so
        // the answer line sits at the bottom of every cell on any paper.
        WorksheetType::TriangleAngles { right, .. } => format!(
            "variable: \"{var}\", right-label: {right}, height: {h}cm",
            var = opts.variable,
            h = row_height_cm - 2.0 * crate::SEPARATOR_INSET_CM,
        ),
        WorksheetType::LineAngles { .. } => format!(
            "variable: \"{var}\", height: {h}cm",
            var = opts.variable,
            h = row_height_cm - 2.0 * crate::SEPARATOR_INSET_CM,
        ),
        WorksheetType::BinaryToDecimal { bits, place_values, plain } => {
            format!(
                "operator: {operator_arg}, bits: {bits}, place-values: {place_values}, scaffold: {}",
                !plain
            )
        }
        // The widest pairs the ranges allow, which the component measures
        // to size its columns; same pairs `cell_size_cm` sizes the cell by.
        WorksheetType::Powers { base, exponent } => {
            let ((lb, le), (rb, re)) = crate::powers::widest(*base, *exponent).unwrap_or(((1, 1), (1, 1)));
            format!("operator: {operator_arg}, widest-power: ({lb}, {le}), widest: ({rb}, {re})")
        }
        WorksheetType::Mean {
            scaffold, style, ..
        } => format!(
            "operator: {operator_arg}, stack-width: {sw}cm, div-width: {dw}cm, \
             div-rows: {dr}, scaffold: {s}, body-height: {bh}cm, \
             layout: \"scaffold\", decimal-places: 0, data-size: {ds}pt, \
             data-height: {dh}cm, decimal-sep: \"{sep}\", mean-label: \"{ml}\", \
             division-style: \"{st}\", div-operator: {div_op}",
            st = match style {
                DivisionStyle::Bracket => "bracket",
                DivisionStyle::Equation => "equation",
            },
            div_op = if opts.divide_operator.is_empty() {
                "[]".to_string()
            } else {
                format!("[#{}]", opts.divide_operator)
            },
            sep = strings.decimal_sep,
            ml = strings.mean_label,
            ds = crate::mean::SCAFFOLD_DATA_LINE_PT,
            dh = mean_data_height(worksheet),
            // Both halves take their width from the same measured tables
            // `cell_size_cm` uses, so the composite's content is exactly
            // as wide as the cell reserved for it. The generic
            // `box_width_cm` formula is too narrow here: the stack's
            // answer row holds the sum, and an under-wide stack overflows
            // its box (pushing the operator out and spilling past the
            // page margin).
            sw = crate::vertical_stack_width(max_digits_for_opts),
            dw = crate::division_cell(*style, max_digits_for_opts, false).0,
            dr = 2 * max_digits_for_opts,
            s = scaffold,
            bh = mean_fill(worksheet, row_height_cm),
        ),
        WorksheetType::AlgebraTwoStep { .. } => format!(
            "operator: {operator_arg}, implicit: {i}, variable: \"{v}\"",
            i = opts.implicit,
            // Escape backslashes and double-quotes so a variable like `"`
            // or `\` drops into the generated .typ source without
            // breaking string literal syntax. Upstream validation caps
            // variable at one unicode scalar, so this is defence-in-depth.
            v = opts.variable.replace('\\', "\\\\").replace('"', "\\\""),
        ),
        WorksheetType::FractionEquiv { .. } => ":".to_string(),
        WorksheetType::AlgebraOneStep { .. } => {
            // Two operators: `·` for multiply (uses the shared
            // `operator` slot) and `÷`/`:` for divide (its own slot).
            // Empty divide_operator falls back to a literal so typst
            // doesn't choke on `[#]`.
            let div_arg = if opts.divide_operator.is_empty() {
                "[]".to_string()
            } else {
                format!("[#{}]", opts.divide_operator)
            };
            format!(
                "mult-operator: {operator_arg}, div-operator: {div_arg}, variable: \"{v}\"",
                v = opts.variable.replace('\\', "\\\\").replace('"', "\\\""),
            )
        }
        WorksheetType::AlgebraSquareRoot { .. } => format!(
            "variable: \"{v}\"",
            v = opts.variable.replace('\\', "\\\\").replace('"', "\\\""),
        ),
        // Two locale-driven operator glyphs (times + divide). Plus
        // and minus are universal and rendered as literal symbols by
        // the component.
        WorksheetType::OrderOfOperations { .. } => {
            let div_arg = if opts.divide_operator.is_empty() {
                "[]".to_string()
            } else {
                format!("[#{}]", opts.divide_operator)
            };
            format!("times-op: {operator_arg}, divide-op: {div_arg}")
        }
    }
}

pub(crate) fn render_document(doc: &Document) -> Result<String> {
    let sheet = &doc.sheet;
    let chrome = &doc.chrome;

    let debug_str = if chrome.debug { "true" } else { "false" };
    let cols = doc.cols;
    let paper_name = chrome.paper.typst_name();

    // Header student name: either `none` or a typst string literal.
    // Escape backslashes and double quotes so arbitrary UTF-8 names drop
    // straight into the generated .typ source.
    let student_name_arg = header_name_arg(chrome.student_name.as_deref());

    // Title + instructions for the problem-page header banner. Title
    // comes from `WorksheetType::title()` (the same string used for PDF
    // metadata above). Instructions default to the per-type sentence in
    // `WorksheetType::instructions()` (None for drills); a caller can
    // override via `WorksheetParams.instructions`.
    let locale = chrome.locale;
    let strings = locale.strings();
    let header_title_arg = typst_string_literal(&sheet.worksheet.title(locale));
    let resolved_instructions: Option<String> = match chrome.instructions.as_deref() {
        Some(s) if !s.is_empty() => Some(s.to_string()),
        Some(_) => None, // empty override = drop the section
        None => sheet.worksheet.instructions(locale).map(|s| s.to_string()),
    };
    let has_problem_instructions = resolved_instructions.is_some();
    let header_instructions_arg = match &resolved_instructions {
        Some(s) => typst_string_literal(s),
        None => "none".to_string(),
    };

    // Optional bottom-right QR. Set when the frontend (or any caller)
    // wants the printed worksheet to carry a scannable URL — typically
    // the same `?seed=...` that produced it, so a phone scan reopens
    // the same worksheet.
    let footer_share_url_arg = match chrome.share_url.as_deref() {
        Some(s) if !s.is_empty() => typst_string_literal(s),
        _ => "none".to_string(),
    };

    // Per-page chrome heights. Problem pages get all sections that
    // apply; the answer-key page is title-only since the user dropped
    // the across-page alignment requirement (in exchange, drill answer
    // pages — and any answer page where the problem page had
    // instructions — gain back vertical space for the answer grid).
    let problem_chrome_h = chrome_height_cm(true, true, has_problem_instructions);
    let answer_chrome_h = chrome_height_cm(false, true, false);
    let problem_margin_top = margin_top_for_chrome(problem_chrome_h);
    let answer_margin_top = margin_top_for_chrome(answer_chrome_h);

    // Chunk problems across pages — `cells_per_page` is `cols ×
    // rows_per_page` computed upstream in `Document::from_params`.
    let per_page = doc.cells_per_page.max(1) as usize;
    let pages: Vec<&[Vec<u32>]> = if sheet.problems.is_empty() {
        // Degenerate: no problems. Emit one empty grid so the page
        // chrome still renders.
        vec![&[]]
    } else {
        sheet.problems.chunks(per_page).collect()
    };

    // Flatten into a sequence of (problems, is_answer_key_page) tuples so we
    // can render problem pages first and answer pages at the end — each page
    // of problems gets a matching answer page.
    let mut page_sequence: Vec<(&[Vec<u32>], bool)> =
        pages.iter().map(|p| (*p, false)).collect();
    if chrome.include_answers {
        for page in &pages {
            page_sequence.push((*page, true));
        }
    }

    // Render each page's problem list + a worksheet-grid + optional pagebreak.
    let mut page_blocks = String::new();
    let total_page_count = page_sequence.len();
    let first_answer_idx = pages.len();
    let component_name = sheet.worksheet.component_typst_name();
    let header_pad_top = HEADER_PAD_TOP_CM;

    for (i, (page, is_answer_page)) in page_sequence.iter().enumerate() {
        // Height of one grid row as actually laid out on this page, which
        // is what a cell must fill to keep its padding symmetric.
        // `cell_size_cm` is only the *minimum* a cell needs — the grid
        // divides the content area into one `1fr` row per row of
        // problems, so the real row is that or taller (a short last
        // page has fewer rows; an answer-key page has a shorter
        // header), and the difference would otherwise pile up as dead
        // space under the last thing drawn.
        let page_chrome_h = if *is_answer_page { answer_chrome_h } else { problem_chrome_h };
        let page_rows = (page.len() as u32).div_ceil(cols.max(1)).max(1);
        let row_height_cm = doc.chrome.content_area_cm(page_chrome_h).1 / page_rows as f32;
        let opts_text = opts_body(
            &sheet.worksheet,
            &sheet.opts,
            max_digits(&sheet.problems),
            row_height_cm,
            strings,
            chrome.grid,
        );
        let problem_lines: String = page
            .iter()
            .map(|nums| {
                let inner: String = nums
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                // Trailing comma: a one-number problem (factor pairs)
                // must be the array `(24,)`, not the integer `(24)`.
                format!("({inner},)")
            })
            .collect::<Vec<_>>()
            .join(",\n  ");

        // On answer-key pages we force every problem into answer-only
        // mode. The `solve-first` knob only promotes cell 0 of the
        // very first problem page — paginated worksheets don't get a
        // fresh worked example on each page.
        let solve_first_here = chrome.solve_first && !*is_answer_page && i == 0;
        let modes = page_modes(*is_answer_page, solve_first_here, page.len());
        // Typst `(x,)` is a 1-tuple-as-array; `(,)` is a syntax error.
        // Emit `()` for empty so a zero-problem page produces valid source.
        let modes_arg = if modes.is_empty() {
            "()".to_string()
        } else {
            let inner = modes
                .iter()
                .map(|m| format!("\"{}\"", m.as_tag()))
                .collect::<Vec<_>>()
                .join(", ");
            format!("({inner},)")
        };

        // PDF outline entries — sidebar bookmarks that `worksheet-page`
        // emits as suppressed-rendering headings. The preamble's show-rule
        // prevents visual output.
        let outline_key = if chrome.include_answers && i == 0 {
            "problems"
        } else if *is_answer_page && i == first_answer_idx {
            "answer-key"
        } else {
            ""
        };

        // Answer-key region: swap in a smaller chrome (title only —
        // no Name/Date, no instructions). Re-emit `#set page(margin:
        // ..., header: ...)` at the boundary so the new margin.top
        // takes effect along with the new header callback. Driven from
        // here rather than typst because the boundary index
        // (`first_answer_idx`) lives in the rust pagination layer.
        if *is_answer_page && i == first_answer_idx {
            page_blocks.push_str(&format!(
                r#"#set page(
  margin: (top: {answer_margin_top}cm, bottom: {margin_bottom}cm, left: {margin_left}cm, right: {margin_right}cm),
  header: pad(top: {header_pad_top}cm, worksheet-header(show-name-date: false, title: {answer_key_arg}, debug: {debug_str})),
)

"#,
                answer_key_arg = typst_string_literal(strings.answer_key),
                answer_margin_top = answer_margin_top,
                margin_bottom = MARGINS_CM.bottom,
                margin_left = MARGINS_CM.left,
                margin_right = MARGINS_CM.right,
            ));
        }

        let separators = uses_separators(&sheet.worksheet);
        let outline_labels = format!(
            "(problems: {}, answer-key: {})",
            typst_string_literal(strings.problems),
            typst_string_literal(strings.answer_key),
        );
        page_blocks.push_str(&format!(
            r#"#worksheet-page(
  (
  {problem_lines},
  ),
  {component_name},
  cols: {cols},
  debug: {debug_str},
  modes: {modes_arg},
  opts: ({opts_text}),
  outline: "{outline_key}",
  outline-labels: {outline_labels},
  separators: {separators},
)
"#
        ));
        if i + 1 < total_page_count {
            page_blocks.push_str("\n#pagebreak()\n\n");
        }
    }

    // PDF metadata — shows up in the reader's Document Properties panel
    // and gets indexed when the file is ingested by content systems.
    let doc_title = sheet.worksheet.title(locale);
    let doc_kind = sheet.worksheet.kind_slug();
    let doc_description = strings.pdf_description;
    let [doc_kw_a, doc_kw_b] = strings.pdf_keywords;
    let lang = strings.lang;
    let name_label_arg = typst_string_literal(strings.name_label);
    let date_label_arg = typst_string_literal(strings.date_label);
    let footer_content_arg = format!(
        "pencil-ready-footer-content(made-with: {}, in-word: {})",
        typst_string_literal(strings.footer_made_with),
        typst_string_literal(strings.footer_in),
    );

    // Initial page setup uses the problem-page chrome — `margin.top`
    // is sized for whatever sections the problem-page header has. The
    // answer-key boundary above re-emits `#set page(margin: ..., ...)`
    // when the chrome shrinks for the answer pages.
    let margin_top = problem_margin_top;
    let margin_bottom = MARGINS_CM.bottom;
    let margin_left = MARGINS_CM.left;
    let margin_right = MARGINS_CM.right;
    let header_ascent = HEADER_ASCENT_CM;
    let footer_descent = FOOTER_DESCENT_CM;
    let footer_pad_bottom = FOOTER_PAD_BOTTOM_CM;

    Ok(format!(
        r#"#import "/lib/header.typ": worksheet-header
#import "/lib/page.typ": worksheet-page
#import "/lib/footer.typ": worksheet-footer, pencil-ready-footer-content
#import "/lib/problems/shared.typ": body-font
// Problem components are passed to worksheet-grid by reference, so
// they must be in scope at the call site. Each worksheet has its own
// wrapper file under lib/problems/<folder>/ exposing a distinct alias
// even when two worksheets share the same underlying layout primitive.
#import "/lib/problems/addition/basic.typ": addition-basic-problem
#import "/lib/problems/subtraction/basic.typ": subtraction-basic-problem
#import "/lib/problems/multiplication/basic.typ": multiplication-basic-problem
#import "/lib/problems/multiplication/drill.typ": multiplication-drill-problem
#import "/lib/problems/division/simple.typ": division-simple-problem
#import "/lib/problems/division/long.typ": division-long-problem
#import "/lib/problems/division/equation.typ": division-equation-problem
#import "/lib/problems/division/drill.typ": division-drill-problem
#import "/lib/problems/fraction/multiplication.typ": fraction-multiplication-problem
#import "/lib/problems/fraction/simplification.typ": fraction-simplification-problem
#import "/lib/problems/fraction/addition.typ": fraction-addition-problem
#import "/lib/problems/fraction/subtraction.typ": fraction-subtraction-problem
#import "/lib/problems/fraction/conversion.typ": fraction-conversion-problem
#import "/lib/problems/percent/of.typ": percent-of-problem
#import "/lib/problems/factors/gcf.typ": gcf-problem
#import "/lib/problems/factors/pairs.typ": factor-pairs-problem
#import "/lib/problems/factors/prime.typ": prime-factors-problem
#import "/lib/problems/algebra/two-step.typ": algebra-two-step-problem
#import "/lib/problems/algebra/one-step.typ": algebra-one-step-problem
#import "/lib/problems/algebra/square-root.typ": algebra-square-root-problem
#import "/lib/problems/fraction/equivalence.typ": fraction-equivalence-problem
#import "/lib/problems/decimal/add.typ": decimal-add-problem
#import "/lib/problems/decimal/subtract.typ": decimal-subtract-problem
#import "/lib/problems/decimal/multiply.typ": decimal-multiply-problem
#import "/lib/problems/expression/order-of-ops.typ": order-of-ops-problem
#import "/lib/problems/statistics/mean.typ": mean-problem
#import "/lib/problems/geometry/triangle-angles.typ": geometry-triangle-angles-problem
#import "/lib/problems/geometry/line-angles.typ": geometry-line-angles-problem
#import "/lib/problems/powers/powers.typ": powers-problem
#import "/lib/problems/binary/to-decimal.typ": binary-to-decimal-problem

#set document(
  title: "{doc_title}",
  author: "Pencil Ready",
  description: "{doc_description}",
  keywords: ("{doc_kw_a}", "{doc_kw_b}", "{doc_kind}", "pencilready.com"),
)

// Header (HEADER_HEIGHT_CM) and footer (FOOTER_HEIGHT_CM) render as
// page chrome via typst's page.header / page.footer callbacks, not
// body flow. Margin / ascent / descent / header-pad / footer-pad
// values are interpolated from Rust constants (MARGINS_CM,
// HEADER_ASCENT_CM, …) — single source of truth.
#set page(
  paper: "{paper_name}",
  margin: (top: {margin_top}cm, bottom: {margin_bottom}cm, left: {margin_left}cm, right: {margin_right}cm),
  header-ascent: {header_ascent}cm,
  footer-descent: {footer_descent}cm,
  header: pad(top: {header_pad_top}cm, worksheet-header(student-name: {student_name_arg}, title: {header_title_arg}, instructions: {header_instructions_arg}, name-label: {name_label_arg}, date-label: {date_label_arg}, debug: {debug_str})),
  footer: pad(bottom: {footer_pad_bottom}cm, worksheet-footer({footer_content_arg}, share-url: {footer_share_url_arg}, debug: {debug_str})),
)
#set text(font: body-font, size: 10pt)

// Separate from the line above on purpose: that exact line (plus the
// blank line) is the marker the CLI's `all` command splits on to strip
// this preamble (`typst_body` in crates/cli). Setting `lang` here also
// keeps it in each body when `all` concatenates them.
#set text(lang: "{lang}")

// Headings exist only to populate the PDF outline (sidebar bookmarks)
// when --include-answers is used. Suppress visible rendering here — the
// worksheet-header already provides the on-page title area.
#show heading: _ => []

{page_blocks}"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_modes_plain_problem_page() {
        assert_eq!(
            page_modes(false, false, 3),
            vec![RenderMode::Blank, RenderMode::Blank, RenderMode::Blank],
        );
    }

    #[test]
    fn page_modes_solve_first_problem_page() {
        assert_eq!(
            page_modes(false, true, 3),
            vec![RenderMode::Worked, RenderMode::Blank, RenderMode::Blank],
        );
    }

    #[test]
    fn page_modes_answer_page_ignores_solve_first() {
        let expected = vec![
            RenderMode::AnswerOnly,
            RenderMode::AnswerOnly,
            RenderMode::AnswerOnly,
        ];
        assert_eq!(page_modes(true, false, 3), expected);
        assert_eq!(page_modes(true, true, 3), expected);
    }
}
