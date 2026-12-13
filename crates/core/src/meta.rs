//! Human-readable title and filename-safe slug for a worksheet.
//!
//! Kept deliberately minimal: title is the operation name plus "(worked
//! example)" when the worksheet is solve-first; slug is the operation in
//! kebab-case plus `-solved` and `-seed{N}` suffixes so filenames stay
//! unique and deterministic. Digit counts, carry/borrow modes, max
//! quotients, and similar knobs are *not* in the title or slug — they're
//! already in the URL, and surfacing them in filenames buys noise.
//!
//! The only "variant" modifier that affects the name is `binary` for
//! addition, since the page looks fundamentally different.

use crate::{Locale, WorksheetParams, WorksheetType};

impl WorksheetType {
    /// Title in the given locale's language.
    pub fn title(&self, locale: Locale) -> String {
        match locale {
            Locale::Us => base_name(self, Form::Title),
            Locale::No => title_nb(self),
        }
        .to_string()
    }

    /// Kind-only slug, no solved/seed suffixes — suitable for PDF
    /// metadata keywords that shouldn't drift per generation.
    pub fn kind_slug(&self) -> &'static str {
        base_name(self, Form::Slug)
    }

    /// Default instruction text rendered in the worksheet header
    /// banner. One short imperative sentence per worksheet kind, kept
    /// under ~120 characters so it wraps to at most two lines at 11pt
    /// in the chrome's instructions slot. Returns `None` for worksheet
    /// kinds that don't need an instruction sentence (e.g. drills, where
    /// the layout speaks for itself); the chrome then drops the
    /// instructions section entirely and the body grid reclaims that
    /// vertical space. Callers can override via
    /// `WorksheetParams.instructions`.
    pub fn instructions(&self, locale: Locale) -> Option<&'static str> {
        match locale {
            Locale::Us => instructions_en(self),
            Locale::No => instructions_nb(self),
        }
    }
}

fn instructions_en(ws: &WorksheetType) -> Option<&'static str> {
    match ws {
        WorksheetType::Add { binary: true, .. } => Some("Add each pair of binary numbers."),
        WorksheetType::Add { .. } => Some("Add each pair of numbers."),
        WorksheetType::Subtract { .. } => Some("Subtract the bottom number from the top."),
        WorksheetType::Multiply { .. } => Some("Multiply each pair of numbers."),
        WorksheetType::SimpleDivision { .. } => Some("Divide each pair of numbers."),
        WorksheetType::LongDivision { .. } => Some("Solve each problem using long division."),
        // The worksheet is whole × n/d, not n/d × n/d — earlier
        // copy ("each pair of fractions") was inaccurate.
        WorksheetType::FractionMultiply { .. } => {
            Some("Multiply each whole number by the fraction.")
        }
        WorksheetType::FractionSimplify { .. } => Some("Simplify each fraction."),
        WorksheetType::FractionAdd { .. } => {
            Some("Add the fractions. Write each answer in simplest form.")
        }
        WorksheetType::FractionDecimalPercent { .. } => {
            Some("Fill in the blanks so each line shows one number as a fraction, a decimal and a percent.")
        }
        WorksheetType::PercentOf { .. } => Some("Find each percent of the number."),
        WorksheetType::Gcf { .. } => {
            Some("List the factors of each number, circle the common ones, and write the greatest.")
        }
        WorksheetType::FactorPairs { .. } => {
            Some("Find every pair of numbers that multiply to make each number. Start with 1.")
        }
        WorksheetType::PrimeFactors { .. } => {
            Some("Draw a factor tree until every branch ends in a prime. Write the number as a product of primes.")
        }
        WorksheetType::FractionSubtract { .. } => {
            Some("Subtract the fractions. Write each answer in simplest form.")
        }
        WorksheetType::FractionEquiv { .. } => {
            Some("Fill in the missing number to make the fractions equivalent.")
        }
        // All three algebra worksheets ask the same question of
        // the student — solve for the variable. The form on the
        // page (one-step / two-step / square / square-root)
        // differentiates the practice; the instruction does not.
        WorksheetType::AlgebraOneStep { .. }
        | WorksheetType::AlgebraTwoStep { .. }
        | WorksheetType::AlgebraSquareRoot { .. } => Some("Solve each equation for the variable."),
        WorksheetType::DecimalAdd { .. } => Some("Add each pair of decimal numbers."),
        WorksheetType::DecimalSubtract { .. } => Some("Subtract the bottom number from the top."),
        WorksheetType::DecimalMultiply { .. } => Some("Multiply each pair of decimal numbers."),
        WorksheetType::OrderOfOperations {
            use_parens: true, ..
        } => Some(
            "Solve each expression. Do the work inside parentheses first, then multiply and divide, then add and subtract.",
        ),
        WorksheetType::OrderOfOperations { .. } => {
            Some("Solve each expression. Multiply and divide before adding or subtracting.")
        }
        // "Mean" is the curriculum word; "average" is the word a
        // parent helping at the table will use, so the instruction
        // carries both. The count is deliberately not named — the
        // student has to see how many numbers each set holds.
        WorksheetType::Mean { .. } => Some(
            "Find the mean (average) of each set: add the numbers, then divide by how many there are.",
        ),
        WorksheetType::Powers { .. } => Some("Write each power as a multiplication, then multiply."),
        WorksheetType::BinaryToDecimal { .. } => {
            Some("Multiply each digit by its power of 2, then add the values.")
        }
        WorksheetType::LineAngles { rays: 1 } => {
            Some("Angles on a straight line add up to 180°. Subtract the angle you know from 180° to find x.")
        }
        WorksheetType::LineAngles { .. } => Some(
            "Angles on a straight line add up to 180°. Add the angles you know, then subtract the sum from 180° to find x.",
        ),
        WorksheetType::TriangleAngles { .. } => Some(
            "The angles in a triangle add up to 180°. Add the two angles you know, then subtract the sum from 180° to find x.",
        ),
        // Drills are visually self-explanatory — no instruction
        // sentence. The chrome drops the instructions section.
        WorksheetType::MultiplicationDrill { .. } | WorksheetType::DivisionDrill { .. } => None,
    }
}

/// Norwegian Bokmål instructions. Same constraints as `instructions_en`
/// (≤ two lines at 11pt), same `None` for drills. Drafted, pending
/// native review.
fn instructions_nb(ws: &WorksheetType) -> Option<&'static str> {
    match ws {
        WorksheetType::Add { binary: true, .. } => Some("Legg sammen binærtallene."),
        WorksheetType::Add { .. } => Some("Legg sammen tallene."),
        WorksheetType::Subtract { .. } | WorksheetType::DecimalSubtract { .. } => {
            Some("Trekk det nederste tallet fra det øverste.")
        }
        WorksheetType::Multiply { .. } => Some("Gang sammen tallene."),
        WorksheetType::SimpleDivision { .. } => Some("Regn ut hvert divisjonsstykke."),
        WorksheetType::LongDivision { .. } => Some("Løs hvert stykke med lang divisjon."),
        WorksheetType::FractionMultiply { .. } => Some("Gang hvert heltall med brøken."),
        WorksheetType::FractionSimplify { .. } => Some("Forkort hver brøk."),
        WorksheetType::FractionAdd { .. } => {
            Some("Legg sammen brøkene. Skriv svaret på enklest mulig form.")
        }
        WorksheetType::FractionDecimalPercent { .. } => {
            Some("Fyll inn slik at hver linje viser samme tall som brøk, desimaltall og prosent.")
        }
        WorksheetType::PercentOf { .. } => Some("Regn ut hvor mye prosenten er av tallet."),
        WorksheetType::Gcf { .. } => {
            Some("Skriv opp faktorene til hvert tall, ring rundt de felles, og skriv den største.")
        }
        WorksheetType::FactorPairs { .. } => {
            Some("Finn alle tallpar som ganget blir tallet. Begynn med 1.")
        }
        WorksheetType::PrimeFactors { .. } => {
            Some("Tegn et faktortre til hver gren ender i et primtall. Skriv tallet som et produkt av primtall.")
        }
        WorksheetType::FractionSubtract { .. } => {
            Some("Trekk fra brøkene. Skriv svaret på enklest mulig form.")
        }
        WorksheetType::FractionEquiv { .. } => {
            Some("Fyll inn tallet som mangler, slik at brøkene blir like store.")
        }
        WorksheetType::AlgebraOneStep { .. }
        | WorksheetType::AlgebraTwoStep { .. }
        | WorksheetType::AlgebraSquareRoot { .. } => Some("Løs hver likning."),
        WorksheetType::DecimalAdd { .. } => Some("Legg sammen desimaltallene."),
        WorksheetType::DecimalMultiply { .. } => Some("Gang sammen desimaltallene."),
        WorksheetType::OrderOfOperations {
            use_parens: true, ..
        } => Some(
            "Regn ut hvert uttrykk. Regn ut parentesene først, så ganging og deling, så pluss og minus.",
        ),
        WorksheetType::OrderOfOperations { .. } => {
            Some("Regn ut hvert uttrykk. Gang og del før du legger sammen eller trekker fra.")
        }
        WorksheetType::Mean { .. } => Some(
            "Finn gjennomsnittet av hver tallrekke: legg sammen tallene, og del på hvor mange tall det er.",
        ),
        WorksheetType::Powers { .. } => Some("Skriv hver potens som et gangestykke, og regn ut."),
        WorksheetType::BinaryToDecimal { .. } => {
            Some("Gang hvert siffer med sin potens av 2, og legg sammen verdiene.")
        }
        WorksheetType::LineAngles { rays: 1 } => {
            Some("Nabovinkler er til sammen 180°. Trekk vinkelen du kjenner fra 180° for å finne x.")
        }
        // Three angles are not a pair of nabovinkler, so name the rule
        // itself.
        WorksheetType::LineAngles { .. } => Some(
            "Vinklene langs en rett linje er til sammen 180°. Legg sammen vinklene du kjenner, og trekk summen fra 180° for å finne x.",
        ),
        WorksheetType::TriangleAngles { .. } => Some(
            "Vinkelsummen i en trekant er 180°. Legg sammen de to vinklene du kjenner, og trekk summen fra 180° for å finne x.",
        ),
        WorksheetType::MultiplicationDrill { .. } | WorksheetType::DivisionDrill { .. } => None,
    }
}

/// Norwegian Bokmål titles. Drafted, pending native review.
fn title_nb(ws: &WorksheetType) -> &'static str {
    match ws {
        WorksheetType::Add { binary: true, .. } => "Binær addisjon",
        WorksheetType::Add { .. } => "Addisjon",
        WorksheetType::Subtract { .. } => "Subtraksjon",
        WorksheetType::Multiply { .. } => "Multiplikasjon",
        WorksheetType::SimpleDivision { .. } => "Divisjon",
        WorksheetType::LongDivision { .. } => "Lang divisjon",
        WorksheetType::MultiplicationDrill { .. } => "Gangetrening",
        WorksheetType::DivisionDrill { .. } => "Divisjonstrening",
        WorksheetType::FractionMultiply { .. } => "Brøk ganger heltall",
        WorksheetType::FractionSimplify { .. } => "Forkorting av brøk",
        WorksheetType::FractionAdd { .. } => "Addisjon med brøk",
        WorksheetType::FractionDecimalPercent { .. } => "Brøk, desimaltall og prosent",
        WorksheetType::PercentOf { .. } => "Prosent av et tall",
        WorksheetType::Gcf { .. } => "Største felles faktor",
        WorksheetType::FactorPairs { .. } => "Faktorpar",
        WorksheetType::PrimeFactors { .. } => "Primtallsfaktorisering",
        WorksheetType::FractionSubtract { .. } => "Subtraksjon med brøk",
        WorksheetType::AlgebraTwoStep { .. } => "Likninger i to steg",
        WorksheetType::AlgebraOneStep { .. } => "Likninger i ett steg",
        WorksheetType::FractionEquiv { .. } => "Likeverdige brøker",
        WorksheetType::AlgebraSquareRoot { .. } => "Kvadrattall og kvadratrøtter",
        WorksheetType::DecimalAdd { .. } => "Addisjon med desimaltall",
        WorksheetType::DecimalSubtract { .. } => "Subtraksjon med desimaltall",
        WorksheetType::DecimalMultiply { .. } => "Multiplikasjon med desimaltall",
        WorksheetType::OrderOfOperations { .. } => "Regnerekkefølge",
        WorksheetType::Mean { .. } => "Gjennomsnitt",
        WorksheetType::TriangleAngles { .. } => "Vinkler i en trekant",
        WorksheetType::LineAngles { .. } => "Nabovinkler",
        WorksheetType::Powers { .. } => "Potenser",
        WorksheetType::BinaryToDecimal { .. } => "Fra binærtall til titallsystemet",
    }
}

impl WorksheetParams {
    /// Title in the params' locale, suitable for page headers or UI labels.
    pub fn title(&self) -> String {
        self.worksheet.title(self.locale)
    }

    /// Filename-safe slug. Callers prefix (e.g. "pencil-ready-") and append
    /// the extension.
    pub fn slug(&self) -> String {
        let mut s = base_name(&self.worksheet, Form::Slug).to_string();
        if self.solve_first {
            s.push_str("-solved");
        }
        if let Some(seed) = self.seed {
            s.push_str(&format!("-seed{seed}"));
        }
        s
    }

    /// Kind-only slug, no solved/seed suffixes — suitable for PDF
    /// metadata keywords that shouldn't drift per generation.
    pub fn kind_slug(&self) -> &'static str {
        self.worksheet.kind_slug()
    }
}

#[derive(Clone, Copy)]
enum Form {
    Title,
    Slug,
}

fn base_name(ws: &WorksheetType, form: Form) -> &'static str {
    match (ws, form) {
        (WorksheetType::Add { binary: true, .. }, Form::Title) => "Binary addition",
        (WorksheetType::Add { binary: true, .. }, Form::Slug) => "binary-addition",
        (WorksheetType::Add { .. }, Form::Title) => "Addition",
        (WorksheetType::Add { .. }, Form::Slug) => "addition",
        (WorksheetType::Subtract { .. }, Form::Title) => "Subtraction",
        (WorksheetType::Subtract { .. }, Form::Slug) => "subtraction",
        (WorksheetType::Multiply { .. }, Form::Title) => "Multiplication",
        (WorksheetType::Multiply { .. }, Form::Slug) => "multiplication",
        (WorksheetType::SimpleDivision { .. }, Form::Title) => "Division",
        (WorksheetType::SimpleDivision { .. }, Form::Slug) => "division",
        (WorksheetType::LongDivision { .. }, Form::Title) => "Long division",
        (WorksheetType::LongDivision { .. }, Form::Slug) => "long-division",
        (WorksheetType::MultiplicationDrill { .. }, Form::Title) => "Multiplication drill",
        (WorksheetType::MultiplicationDrill { .. }, Form::Slug) => "multiplication-drill",
        (WorksheetType::DivisionDrill { .. }, Form::Title) => "Division drill",
        (WorksheetType::DivisionDrill { .. }, Form::Slug) => "division-drill",
        (WorksheetType::FractionMultiply { .. }, Form::Title) => "Fraction multiplication",
        (WorksheetType::FractionMultiply { .. }, Form::Slug) => "fraction-multiplication",
        (WorksheetType::FractionSimplify { .. }, Form::Title) => "Fraction simplification",
        (WorksheetType::FractionSimplify { .. }, Form::Slug) => "fraction-simplification",
        (WorksheetType::FractionDecimalPercent { .. }, Form::Title) => {
            "Fractions, decimals and percents"
        }
        (WorksheetType::FractionDecimalPercent { .. }, Form::Slug) => "fractions-decimals-percents",
        (WorksheetType::PercentOf { .. }, Form::Title) => "Percent of a number",
        (WorksheetType::PercentOf { .. }, Form::Slug) => "percent-of-a-number",
        (WorksheetType::Gcf { .. }, Form::Title) => "Greatest common factor",
        (WorksheetType::Gcf { .. }, Form::Slug) => "greatest-common-factor",
        (WorksheetType::FactorPairs { .. }, Form::Title) => "Factor pairs",
        (WorksheetType::FactorPairs { .. }, Form::Slug) => "factor-pairs",
        (WorksheetType::PrimeFactors { .. }, Form::Title) => "Prime factorization",
        (WorksheetType::PrimeFactors { .. }, Form::Slug) => "prime-factorization",
        (WorksheetType::FractionAdd { .. }, Form::Title) => "Fraction addition",
        (WorksheetType::FractionAdd { .. }, Form::Slug) => "fraction-addition",
        (WorksheetType::FractionSubtract { .. }, Form::Title) => "Fraction subtraction",
        (WorksheetType::FractionSubtract { .. }, Form::Slug) => "fraction-subtraction",
        (WorksheetType::AlgebraTwoStep { .. }, Form::Title) => "Two-step equations",
        (WorksheetType::AlgebraTwoStep { .. }, Form::Slug) => "two-step-equations",
        (WorksheetType::AlgebraOneStep { .. }, Form::Title) => "One-step equations",
        (WorksheetType::AlgebraOneStep { .. }, Form::Slug) => "one-step-equations",
        (WorksheetType::FractionEquiv { .. }, Form::Title) => "Equivalent fractions",
        (WorksheetType::FractionEquiv { .. }, Form::Slug) => "equivalent-fractions",
        (WorksheetType::AlgebraSquareRoot { .. }, Form::Title) => "Squares and Square Roots",
        (WorksheetType::AlgebraSquareRoot { .. }, Form::Slug) => "squares-and-square-roots",
        (WorksheetType::DecimalAdd { .. }, Form::Title) => "Decimal addition",
        (WorksheetType::DecimalAdd { .. }, Form::Slug) => "decimal-addition",
        (WorksheetType::DecimalSubtract { .. }, Form::Title) => "Decimal subtraction",
        (WorksheetType::DecimalSubtract { .. }, Form::Slug) => "decimal-subtraction",
        (WorksheetType::DecimalMultiply { .. }, Form::Title) => "Decimal multiplication",
        (WorksheetType::DecimalMultiply { .. }, Form::Slug) => "decimal-multiplication",
        (WorksheetType::OrderOfOperations { .. }, Form::Title) => "Order of operations",
        (WorksheetType::OrderOfOperations { .. }, Form::Slug) => "order-of-operations",
        (WorksheetType::Mean { .. }, Form::Title) => "Mean",
        (WorksheetType::Mean { .. }, Form::Slug) => "mean",
        (WorksheetType::TriangleAngles { .. }, Form::Title) => "Angles in a triangle",
        (WorksheetType::TriangleAngles { .. }, Form::Slug) => "angles-in-a-triangle",
        (WorksheetType::LineAngles { .. }, Form::Title) => "Angles on a straight line",
        (WorksheetType::LineAngles { .. }, Form::Slug) => "angles-on-a-straight-line",
        (WorksheetType::Powers { .. }, Form::Title) => "Powers",
        (WorksheetType::Powers { .. }, Form::Slug) => "powers",
        (WorksheetType::BinaryToDecimal { .. }, Form::Title) => "Binary to decimal",
        (WorksheetType::BinaryToDecimal { .. }, Form::Slug) => "binary-to-decimal",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CarryMode, DigitRange, Locale};

    fn params(ws: WorksheetType) -> WorksheetParams {
        WorksheetParams {
            worksheet: ws,
            num_problems: 12,
            cols: 4,
            paper: crate::Paper::A4,
            debug: false,
            seed: None,
            symbol: None,
            locale: Locale::Us,
            solve_first: false,
            grid: false,
            include_answers: false,
            student_name: None,
            instructions: None,
            share_url: None,
        }
    }

    #[test]
    fn plain_titles_and_slugs() {
        let p = params(WorksheetType::Add {
            digits: vec![DigitRange::fixed(2), DigitRange::fixed(2)],
            carry: CarryMode::Any,
            binary: false,
        });
        assert_eq!(p.title(), "Addition");
        assert_eq!(p.slug(), "addition");
    }

    #[test]
    fn binary_addition_is_distinct() {
        let p = params(WorksheetType::Add {
            digits: vec![DigitRange::fixed(4), DigitRange::fixed(4)],
            carry: CarryMode::Any,
            binary: true,
        });
        assert_eq!(p.title(), "Binary addition");
        assert_eq!(p.slug(), "binary-addition");
    }

    #[test]
    fn solve_first_and_seed_suffixes() {
        let mut p = params(WorksheetType::Multiply {
            digits: vec![DigitRange::fixed(3), DigitRange::fixed(2)],
        });
        p.solve_first = true;
        p.seed = Some(42);
        // Title is unaffected by solve-first; the slug still gets the
        // -solved suffix so a downloaded worked-example file is named
        // distinctly from the regular worksheet.
        assert_eq!(p.title(), "Multiplication");
        assert_eq!(p.slug(), "multiplication-solved-seed42");
    }
}
