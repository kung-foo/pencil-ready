import { Printer } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { WorksheetKind } from "@/lib/api";
import type { IslandStrings } from "@/i18n";
import type { Locale } from "@/i18n/locales";

// iOS/iPadOS (all browsers, since every browser on iOS uses WebKit) does
// not honor iframe.contentWindow.print() — it either no-ops or falls
// through to printing the whole page. Detect it and route those users
// through the native PDF viewer in a new tab, where Share → Print works
// correctly. Modern iPad reports "MacIntel" from platform; the
// maxTouchPoints check disambiguates.
function isIOS() {
    if (typeof navigator === "undefined") return false;
    return (
        /iPad|iPhone|iPod/.test(navigator.userAgent) ||
        (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1)
    );
}

/**
 * Print the worksheet PDF (not the whole web page), fetched on click. On
 * desktop browsers a hidden iframe pointed at the PDF URL handles it
 * cleanly — the print dialog uses the PDF's native page size. On iOS we
 * instead open the PDF in a new tab, straight from the click so no popup
 * blocker steps in; iOS's PDF viewer + share sheet is the user's only
 * practical path to AirPrint. Disabled while the preview shows an error,
 * since the same config would fail here too.
 */
export function PrintButton({
    pdfUrl,
    disabled,
    kind,
    locale,
    ui,
}: {
    pdfUrl: string;
    disabled: boolean;
    kind: WorksheetKind;
    locale: Locale;
    ui: IslandStrings;
}) {
    const onPrint = () => {
        if (disabled) return;
        window.umami?.track("print", { kind, locale });
        if (isIOS()) {
            window.open(pdfUrl, "_blank");
            return;
        }
        const iframe = document.createElement("iframe");
        Object.assign(iframe.style, {
            position: "fixed",
            right: "0",
            bottom: "0",
            width: "0",
            height: "0",
            border: "0",
        });
        iframe.src = pdfUrl;
        iframe.onload = () => {
            requestAnimationFrame(() => {
                try {
                    iframe.contentWindow?.focus();
                    iframe.contentWindow?.print();
                } catch {
                    // Some browsers throw on cross-document access; ignore.
                }
            });
        };
        document.body.appendChild(iframe);
        // `afterprint` doesn't fire reliably for iframe print() in all
        // browsers; a generous timeout is the simplest correct cleanup.
        setTimeout(() => iframe.remove(), 60_000);
    };

    return (
        <Button
            type="button"
            variant="outline"
            className="w-full"
            onClick={onPrint}
            disabled={disabled}
        >
            <Printer className="size-4" /> {ui.print}
        </Button>
    );
}
