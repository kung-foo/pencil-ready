import { defineCollection, z } from "astro:content";
import { glob } from "astro/loaders";

// Per-worksheet help text, one markdown file per kind per language under
// `src/content/worksheets/<bcp47>/` (`en/add.md`, `nb/add.md`). The
// folder is the locale's language tag from `LOCALES`; the filename must
// match the kind slug in `WORKSHEET_KINDS`. `lib/worksheet-content.ts`
// checks that every kind has a file in every locale at build time, so a
// new worksheet — or a missing translation — fails the build rather than
// shipping a page with no explanation on it.
//
// Everything lives in frontmatter because it is structured: the page
// renders the summary, the prerequisites, and the learning goals into
// three separate styled sections, and `lib/worksheet-links.ts` matches
// worksheet names inside the prerequisite strings. The markdown body is
// unused for now and available if a kind ever wants longer prose.
//
// House style, enforced by review rather than by the schema:
//
//   summary        One sentence, imperative, verb first. What the
//                  student does, plus the constraint that defines the
//                  sheet. Aim for 10-18 words.
//   prerequisites  1-3 noun phrases naming a skill, so they read as a
//                  list under "Know before you start". Name other
//                  worksheets by their real names — the linker turns
//                  them into links.
//   learning       1-3 bare verb phrases, each completing "After this,
//                  the student can ...".
//   English prose  US spelling, Oxford comma on, no em-dashes.
//
// Norwegian (nb/) follows the same shape in natural school Bokmål:
//
//   title          Matches `title_nb()` in crates/core/src/meta.rs.
//   summary        One sentence, imperative ("Legg sammen …", "Finn …").
//   prerequisites  1-3 noun phrases ("Gangetabellen opp til 10 · 10.").
//                  Name other worksheets by their Norwegian titles so
//                  the linker picks them up.
//   learning       1-3 infinitive phrases without "å", each completing
//                  "Når dette sitter, kan eleven ...".
//   Notation       Decimal comma, `·` and `:` for times and divide —
//                  the same glyphs the Norwegian PDFs print. Primary-
//                  school terms: addisjon, subtraksjon, multiplikasjon,
//                  divisjon, brøk, desimaltall, likninger, mente, låne.
const worksheets = defineCollection({
    loader: glob({ pattern: "**/*.md", base: "./src/content/worksheets" }),
    schema: z.object({
        /** Title in the file's language. Sentence case. Matches the server's `title()`. */
        title: z.string().min(1),
        /** One-sentence description of what the worksheet drills. */
        summary: z.string().min(1),
        /** What the student should already be comfortable with. */
        prerequisites: z.array(z.string().min(1)).min(1).max(3),
        /** What the student can do after practicing this worksheet. */
        learning: z.array(z.string().min(1)).min(1).max(3),
        /**
         * When the kind entered this language's Pinterest feed: the
         * item's `pubDate`. Set once, never changed by later edits
         * (pins can't be updated, and a moved date risks a duplicate
         * pin). Required for every kind in a language that has a feed
         * (`pages/feeds/pinterest.xml.ts` fails the build without it).
         */
        published: z.coerce.date().optional(),
    }),
});

export const collections = { worksheets };
