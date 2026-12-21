// English UI strings — the reference dictionary. Every other locale's
// dictionary is typed as `UiStrings` (derived from this object), so a
// missing key fails typechecking, and `i18n/index.ts` re-checks the
// key set at build time so `pnpm build` fails too.
//
// Values are plain strings (no functions) so the `island` and `levels`
// subtrees can be passed to the React island as serializable props.
// Placeholders like `{title}` are filled by `fmt()` in `i18n/index.ts`.
//
// Not in here on purpose: the site name "Pencil Ready" and the motto
// "print → solve → sharpen → repeat" stay English in every locale.

export const en = {
    meta: {
        homeTitle: "Pencil Ready — printable math worksheets",
        /** Meta description: 25–160 characters (checked in Layout). */
        homeDescription:
            "Free printable math worksheets for 1st–6th grade: addition, subtraction, multiplication, long division, fractions and equations. Pick a level, print the PDF.",
        aboutTitle: "About — Pencil Ready",
        aboutDescription:
            "Pencil Ready is a free, ad-free math worksheet generator for primary-school students. Configure a worksheet, download as PDF, print.",
        notFoundTitle: "Not found — Pencil Ready",
        notFoundDescription:
            "The page you're looking for doesn't exist. Head back to the worksheets.",
        worksheetTitle: "{title} — free math worksheet generator | Pencil Ready",
        /** Under the title on the Pinterest pin (`make og-images`). */
        pinSubtitle: "Free math worksheet generator",
        /** Pin title in the Pinterest feed. Topic first, then the word people search. */
        pinTitle: "{title} worksheets",
        /** Pin description in the Pinterest feed, after the kind's summary. */
        pinDescription:
            "Made by a dad in Oslo for his daughter's practice. Free at pencilready.com, no ads or login, new problems every time you print.",
    },
    nav: {
        about: "About",
        /** Header search button; the label is hidden on narrow screens. */
        worksheets: "Worksheets",
        menu: "Menu",
        /** ☰ menu row that opens the language and paper menu. */
        languageAndPaper: "Language and paper",
    },
    search: {
        /** Search button `aria-label` and the panel's accessible name. */
        label: "Search worksheets",
        placeholder: "Search worksheets…",
        noMatches: "No matching worksheets",
    },
    footer: {
        madeWith: "made with",
        inOslo: "in Oslo",
        licensed: "worksheets licensed",
    },
    home: {
        heading: "Printable math worksheets",
        intro: [
            "Master math the old-fashioned way: with handwritten drills. No need for an iPad or AI. Just print the problems you want to practice and pick up a pencil.",
            "Customize any worksheet to meet the math category, grade level, or difficulty you need. Generate new worksheets with new problems as many times as you need them.",
        ],
        sections: {
            arithmetic: "Arithmetic",
            drills: "Fact drills",
            longForm: "Long-form",
            factors: "Factors and multiples",
            fractions: "Fractions",
            decimals: "Decimals",
            percent: "Percent",
            statistics: "Statistics",
            geometry: "Geometry",
            preAlgebra: "Pre-algebra",
            binary: "Binary numbers",
        },
    },
    worksheet: {
        allWorksheets: "All worksheets",
        breadcrumbLabel: "Breadcrumb",
        aboutThis: "About this worksheet",
        knowBefore: "Know before you start",
        withMastery: "With mastery, the student can",
        /** JSON-LD `LearningResource.name`. */
        resourceName: "{title} worksheet",
    },
    notFound: {
        heading: "Page not found",
        body: "Nothing lives at this URL. Check the link, or head back to pick a worksheet.",
        back: "← Back to worksheets",
        pencilTitle: "Broken pencil",
        pencilDesc: "A pixelated number two pencil snapped in half.",
    },
    about: {
        heading: "About Pencil Ready",
        subtitle: "Free, printable math worksheets for 1st–6th grade.",
        onThisPage: "On this page",
        sections: {
            why: "Why this exists",
            using: "Using the worksheets",
            inside: "What's inside",
            openSource: "Open source",
            next: "What's next",
            credits: "Credits",
        },
        back: "← Back to worksheets",
    },
    selector: {
        heading: "Language",
        /** Button `aria-label`, naming this (the current) language. */
        buttonLabel: "Language and paper: English",
        close: "Close",
        suggested: "Suggested",
        all: "All languages",
        filter: "Search languages",
        noMatches: "No matching languages",
        paper: "Paper",
        paperA4: "A4",
        paperA4Detail: "210 × 297 mm",
        paperLetter: "US Letter",
        paperLetterDetail: "8.5 × 11 in",
    },
    /** Each language's name in this UI language, keyed by locale id. */
    languageNames: {
        en: "English",
        no: "Norwegian",
    },
    island: {
        rendering: "Rendering…",
        errorNotFound: "This worksheet isn't available right now.",
        errorServer: "The worksheet generator hit an error.",
        errorGeneric: "Couldn't generate this worksheet.",
        errorUnreachable: "Couldn't reach the worksheet generator.",
        errorHint: "Check back in a moment, or refresh the page.",
        download: "Download",
        preparing: "Preparing…",
        print: "Print",
        seed: "Worksheet code",
        seedPlaceholder: "random",
        newProblems: "New problems",
        advanced: "Advanced",
        solveFirst: "Solve first problem",
        answerKey: "Answer key",
        pdfOnly: "(PDF only)",
        personalize: "Personalize",
        studentName: "Student name",
        studentNamePlaceholder: "e.g. Math Hippo",
        format: "Format",
        digits: "Digits (e.g. 2,2 or 3,2)",
        grid: "Answer grid",
        maxQuotient: "Max quotient",
        multiplicand: "Multiplicand (e.g. 2,3 or 1-10)",
        multiplier: "Multiplier",
        divisor: "Divisor",
        denominators: "Denominators",
        unitOnly: "Unit fractions only",
        maxNumerator: "Max numerator",
        properOnly: "Proper fractions only",
        allowWhole: "Allow whole-number answers",
        workingOut: "Working out",
        printStack: "Print the addition stack",
        placeValues: "Place values under the number (8 4 2 1)",
        printScaffold: "Print the scaffold",
        factorBlanks: "A blank for each factor",
        exactPairRows: "Only as many rows as pairs",
        families: "Families",
        squares: "Squares (x²)",
        roots: "Square roots (√x)",
        divisionLayout: "Layout",
        divisionOneLine: "One line",
        divisionBracket: "Bracket",
        divisionStacked: "Stacked",
        level: "Level {n}",
        example: "e.g. {example}",
        custom: "Custom",
        base: "Base",
        exponent: "Exponent",
    },
    /**
     * Level picker copy, one entry per level in `lib/levels.ts` (same
     * order, same count — checked at build time). Examples use this
     * locale's notation (decimal separator, × / ÷ glyphs).
     */
    levels: {
        add: [
            { label: "2-digit, no carry", example: "23 + 45" },
            { label: "2-digit with carry", example: "47 + 38" },
            { label: "3-digit, mixed", example: "346 + 278" },
        ],
        subtract: [
            { label: "2-digit, no borrow", example: "67 − 24" },
            { label: "2-digit with borrow", example: "73 − 48" },
            { label: "3-digit, mixed", example: "624 − 287" },
            { label: "3-digit, ripple borrow", example: "403 − 178" },
        ],
        "fraction-add": [
            { label: "Same denominator", example: "3/8 + 1/8" },
            {
                label: "One denominator divides the other",
                example: "1/2 + 1/4",
            },
            { label: "Different denominators", example: "2/3 + 3/4" },
            { label: "Mixed review", example: "5/6 + 3/8" },
        ],
        "fraction-subtract": [
            { label: "Same denominator", example: "5/8 − 3/8" },
            {
                label: "One denominator divides the other",
                example: "3/4 − 1/2",
            },
            { label: "Different denominators", example: "3/4 − 2/3" },
            { label: "Mixed review", example: "5/6 − 3/8" },
        ],
        "fraction-decimal-percent": [
            { label: "Tenths and hundredths", example: "7/100 = 0.07 = 7%" },
            {
                label: "Halves, quarters and fifths",
                example: "3/4 = 0.75 = 75%",
            },
            {
                label: "Eighths, and numbers above 1",
                example: "1 3/8 = 1.375 = 137.5%",
            },
        ],
        "percent-of": [
            { label: "10% and 50%", example: "10% of 240 = 24" },
            { label: "20%, 25% and 75%", example: "25% of 84 = 21" },
            {
                label: "Any percent, decimal answers",
                example: "37% of 48 = 17.76",
            },
        ],
        "factor-pairs": [
            { label: "Numbers 10 to 30", example: "24 = 1 × 24 = 2 × 12 …" },
            { label: "Numbers 20 to 60", example: "48 = 1 × 48 = 2 × 24 …" },
            {
                label: "Numbers 33 to 100, with primes",
                example: "37 = 1 × 37",
            },
        ],
        "prime-factors": [
            { label: "Numbers 10 to 30", example: "24 = 2 × 2 × 2 × 3" },
            { label: "Numbers 20 to 60", example: "45 = 3 × 3 × 5" },
            {
                label: "Numbers 33 to 100",
                example: "96 = 2 × 2 × 2 × 2 × 2 × 3",
            },
        ],
        gcf: [
            { label: "Numbers up to 30", example: "GCF(12, 18) = 6" },
            { label: "Numbers up to 60", example: "GCF(24, 40) = 8" },
            {
                label: "Up to 100, some already simplest",
                example: "GCF(8, 15) = 1",
            },
        ],
        "decimal-add": [
            { label: "Tenths", example: "12.5 + 34.7" },
            { label: "Hundredths", example: "12.34 + 56.78" },
        ],
        "decimal-subtract": [
            { label: "Tenths", example: "34.7 − 12.5" },
            { label: "Hundredths", example: "56.78 − 12.34" },
        ],
        "long-divide": [
            { label: "2-digit dividends", example: "84 ÷ 6" },
            { label: "3-digit dividends", example: "432 ÷ 4" },
            { label: "4-digit, with remainders", example: "5432 ÷ 7" },
        ],
        "algebra-two-step": [
            { label: "Smaller values", example: "4x + 7 = 31" },
            { label: "Larger values", example: "8x + 37 = 109" },
        ],
        "algebra-one-step": [
            { label: "Plus & minus", example: "x + 7 = 12" },
            { label: "Times & divide", example: "5 · x = 30" },
            { label: "All four", example: "x + 47 = 73" },
        ],
        "decimal-multiply": [
            { label: "Tenths × whole", example: "2.5 × 3" },
            { label: "Hundredths × whole", example: "1.23 × 4" },
            { label: "Decimal × decimal", example: "2.5 × 0.3" },
        ],
        "order-of-ops": [
            { label: "Two operations", example: "5 + 6 × 2" },
            { label: "Three operations", example: "5 + 6 × 2 − 3" },
            { label: "Parentheses first", example: "(5 + 6) × 2" },
        ],
        "binary-to-decimal": [
            { label: "4 digits", example: "1011 = 11" },
            { label: "8 digits", example: "00101101 = 45" },
        ],
        powers: [
            { label: "Writing powers out", example: "3⁴ = 3 × 3 × 3 × 3" },
            { label: "Zero exponents", example: "5⁰ = 1" },
        ],
        "line-angles": [
            { label: "One angle given", example: "35°, x = 145°" },
            { label: "Two angles given", example: "100°, 35°, x = 45°" },
        ],
        "triangle-angles": [
            { label: "Right triangles", example: "90°, 35°, x = 55°" },
            { label: "Any triangle", example: "115°, 40°, x = 25°" },
            { label: "Any whole degrees", example: "73°, 48°, x = 59°" },
        ],
        mean: [
            { label: "Small numbers", example: "23, 39, 35, 23" },
            { label: "Three-digit numbers", example: "163, 172, 145" },
            {
                label: "Eight numbers, tenths",
                example: "66.8, 63.0, 62.1, 35.6, …",
            },
        ],
    },
};

export type UiStrings = typeof en;
