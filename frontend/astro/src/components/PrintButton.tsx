import { useState } from "react";
import { Printer } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { WorksheetKind } from "@/lib/api";
import { fetchWorksheet } from "@/lib/fetchWorksheet";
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
 * desktop the PDF is fetched and checked first, then printed from a
 * hidden iframe — the print dialog uses the PDF's native page size. A
 * failed render reports its message through `onFailure` instead of
 * printing the error text. On iOS the PDF opens in a new tab straight
 * from the click: Safari blocks a tab opened after an `await`, and an
 * error there shows as readable text in the tab. iOS's PDF viewer +
 * share sheet is the user's only practical path to AirPrint. Disabled
 * while the preview shows an error, since the same config would fail
 * here too.
 */
export function PrintButton({
    pdfUrl,
    disabled,
    kind,
    locale,
    ui,
    onFailure,
}: {
    pdfUrl: string;
    disabled: boolean;
    kind: WorksheetKind;
    locale: Locale;
    ui: IslandStrings;
    /** Called with the message on failure, `undefined` on a new attempt. */
    onFailure: (message: string | undefined) => void;
}) {
    const [busy, setBusy] = useState(false);

    const onPrint = async () => {
        if (disabled || busy) return;
        window.umami?.track("print", { kind, locale });
        onFailure(undefined);
        if (isIOS()) {
            window.open(pdfUrl, "_blank");
            return;
        }
        setBusy(true);
        const file = await fetchWorksheet(pdfUrl, ui);
        setBusy(false);
        if (!file.ok) {
            onFailure(file.message);
            return;
        }
        const src = URL.createObjectURL(file.blob);
        const iframe = document.createElement("iframe");
        Object.assign(iframe.style, {
            position: "fixed",
            right: "0",
            bottom: "0",
            width: "0",
            height: "0",
            border: "0",
        });
        iframe.src = src;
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
        setTimeout(() => {
            iframe.remove();
            URL.revokeObjectURL(src);
        }, 60_000);
    };

    return (
        <Button
            type="button"
            variant="outline"
            className="w-full"
            onClick={onPrint}
            disabled={disabled || busy}
        >
            <Printer className="size-4" /> {ui.print}
        </Button>
    );
}
