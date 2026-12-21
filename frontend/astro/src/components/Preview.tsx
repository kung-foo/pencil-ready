import type { IslandStrings } from "@/i18n";
import type { PreviewImages, PreviewState } from "@/lib/useWorksheetImage";
import { paperAspect, type Paper } from "@/lib/paper";

/**
 * Pure renderer for the worksheet preview; the parent owns the load
 * state (`useWorksheetImage`). The page-shaped shell is always rendered
 * so loading / error / content states all occupy the same box — no
 * layout shift when the image arrives.
 *
 * The preview is always the first page as an image, whatever the
 * download format: Download and Print fetch their PDF (or chosen
 * format) on click.
 */
export function Preview({
    state,
    ui,
    paper,
    alt,
}: {
    state: PreviewState;
    ui: IslandStrings;
    paper: Paper;
    /** Describes the worksheet, e.g. "Addition worksheet". */
    alt: string;
}) {
    const aspect = paperAspect(paper);
    return (
        <div
            className="w-full h-full flex items-start justify-center"
            style={{ containerType: "size" }}
        >
            {/* data-print-area flags this subtree as the only thing to print
          when the browser falls back to page-level printing (iOS Share
          → Print, desktop Cmd/Ctrl+P). CSS in index.css does the rest. */}
            <div
                data-print-area
                className="bg-white rounded-sm ring-1 ring-black/5 shadow-[0_4px_16px_rgba(0,0,0,0.08),0_1px_3px_rgba(0,0,0,0.06)] overflow-hidden"
                style={{
                    // Width is the smaller of (container width) and the width the
                    // page would need to fill the container height — whichever binds
                    // first. Height derives from aspect-ratio (A4 or US Letter).
                    width: `min(100cqw, calc(100cqh * ${aspect}))`,
                    aspectRatio: String(aspect),
                }}
            >
                <Body state={state} ui={ui} alt={alt} />
            </div>
        </div>
    );
}

function Body({
    state,
    ui,
    alt,
}: {
    state: PreviewState;
    ui: IslandStrings;
    alt: string;
}) {
    if (state.error) {
        return (
            <div className="w-full h-full flex items-center justify-center p-8 text-center">
                <div className="max-w-xs space-y-2">
                    <p className="text-sm font-medium text-foreground">
                        {state.error}
                    </p>
                    <p className="text-xs text-muted-foreground">
                        {ui.errorHint}
                    </p>
                </div>
            </div>
        );
    }
    const { images, shown } = state;
    const stale = shown !== undefined && shown.svg !== images.svg;
    return (
        <div className="relative w-full h-full">
            {/* Behind the sheet: visible only until the first image paints. */}
            {!shown && (
                <div className="absolute inset-0 flex items-center justify-center text-muted-foreground text-sm">
                    {ui.rendering}
                </div>
            )}
            {/* The current config's image, in the DOM from the first render
                (crawlers' renderers never load it; see useWorksheetImage).
                Keyed by URL so a late load event can't mark a newer config
                as shown. */}
            <Sheet
                key={`${images.svg}#${state.attempt}`}
                images={images}
                alt={alt}
                onLoad={state.onLoad}
                onError={state.onError}
                priority
            />
            {/* While it loads, the previous image covers it, faded. */}
            {stale && (
                <div className="absolute inset-0 opacity-60 pointer-events-none">
                    <Sheet images={shown} alt="" />
                </div>
            )}
        </div>
    );
}

/**
 * Browsers take the SVG `<source>`: crisp at any zoom and in page-level
 * printing, and fast to render. The PNG in `<img src>` is what search
 * engines read (Google indexes the `src` of an `<img>`, including inside
 * `<picture>`), so the worksheet can show up in image search.
 * `text-transparent` keeps the alt text from flashing while it loads.
 */
function Sheet({
    images,
    alt,
    onLoad,
    onError,
    priority,
}: {
    images: PreviewImages;
    alt: string;
    onLoad?: () => void;
    onError?: () => void;
    /** The page's main image: fetch it ahead of other images. */
    priority?: boolean;
}) {
    return (
        <picture>
            <source type="image/svg+xml" srcSet={images.svg} />
            <img
                src={images.png}
                alt={alt}
                onLoad={onLoad}
                onError={onError}
                // Lowercase: React 18 doesn't know `fetchPriority` yet and
                // passes unknown lowercase attributes straight through.
                {...(priority ? { fetchpriority: "high" } : {})}
                className="relative w-full h-full object-contain text-transparent"
            />
        </picture>
    );
}
