import { Download } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { Format, WorksheetKind } from "@/lib/api";
import type { IslandStrings } from "@/i18n";
import type { Locale } from "@/i18n/locales";

/**
 * A plain link to the worksheet in the chosen format: the browser
 * fetches it only when clicked. The empty `download` attribute keeps
 * the server's filename (`Content-Disposition`). Disabled while the
 * preview shows an error, since the same config would fail here too.
 */
export function DownloadButton({
    href,
    disabled,
    kind,
    format,
    locale,
    ui,
}: {
    href: string;
    disabled: boolean;
    kind: WorksheetKind;
    format: Format;
    locale: Locale;
    ui: IslandStrings;
}) {
    if (disabled) {
        return (
            <Button disabled className="w-full">
                <Download className="size-4" /> {ui.download}
            </Button>
        );
    }
    return (
        <Button asChild className="w-full">
            <a
                href={href}
                download=""
                onClick={() =>
                    window.umami?.track("download", { kind, format, locale })
                }
            >
                <Download className="size-4" /> {ui.download}
            </a>
        </Button>
    );
}
