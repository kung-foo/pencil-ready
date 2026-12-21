//! XMP metadata for worksheet images (PNG and SVG).
//!
//! Google Images shows an image's creator, credit line, copyright notice
//! and license ("About this image") from IPTC fields embedded in the
//! file. A PNG carries them as an XMP packet in an `iTXt` chunk; an SVG
//! in its `<metadata>` element. The preview Google indexes is the live
//! `<img>` with a per-render seed, so the metadata has to travel inside
//! every image the server renders rather than in the page's structured
//! data (which would need the exact URL).
//!
//! Besides the IPTC fields, each image records how to regenerate it: the
//! seed (`pr:Seed`) and a clean source URL (`dc:source`) — the image
//! route with the request's parameters, always seeded, and without the
//! student's name or the QR share link.

/// Where the source URL points. Matches the share-URL origin the server
/// accepts for QR codes.
const ORIGIN: &str = "https://pencilready.com";

/// Query keys left out of the source URL: the student's name (personal
/// data), the QR code's share link and its switch (a self-link that can
/// carry arbitrary text), and `format` (the path's extension implies it).
const DROPPED_KEYS: &[&str] = &["student_name", "share_url", "qr", "format"];

/// The URL that regenerates this image:
/// `https://pencilready.com/images/worksheets/{kind}.{ext}?{query}` for
/// a request to `/api/worksheets/{kind}?{query}`, minus `DROPPED_KEYS`,
/// with `seed` added when the request had none. `None` for any other
/// path.
pub fn source_url(path: &str, query: Option<&str>, seed: u64, ext: &str) -> Option<String> {
    let kind = kind_of(path)?;
    let mut has_seed = false;
    let mut pairs: Vec<String> = Vec::new();
    for kv in query.unwrap_or("").split('&').filter(|kv| !kv.is_empty()) {
        let key = crate::decode_pair(kv).map(|(k, _)| k);
        match key.as_deref() {
            Some(k) if DROPPED_KEYS.contains(&k) => continue,
            Some("seed") => has_seed = true,
            _ => {}
        }
        pairs.push(kv.to_string());
    }
    if !has_seed {
        pairs.insert(0, format!("seed={seed}"));
    }
    let query = pairs.join("&");
    let sep = if query.is_empty() { "" } else { "?" };
    Some(format!("{ORIGIN}/images/worksheets/{kind}.{ext}{sep}{query}"))
}

/// The worksheet's page on the site, for the licensor link (where Google
/// Images sends someone who wants the image):
/// `https://pencilready.com/{locale/}worksheets/{kind}/`. The API's
/// `locale` value doubles as the site's path prefix for the non-default
/// locales (`LOCALE_PREFIXES`: `no`); anything else is the root site.
pub fn page_url(path: &str, query: Option<&str>) -> Option<String> {
    let kind = kind_of(path)?;
    let locale = query
        .unwrap_or("")
        .split('&')
        .filter_map(crate::decode_pair)
        .find(|(k, _)| k == "locale")
        .map(|(_, v)| v);
    let prefix = match locale {
        Some(l) if crate::LOCALE_PREFIXES.contains(&l.as_str()) => format!("/{l}"),
        _ => String::new(),
    };
    Some(format!("{ORIGIN}{prefix}/worksheets/{kind}/"))
}

/// `{kind}` of an `/api/worksheets/{kind}` path.
fn kind_of(path: &str) -> Option<&str> {
    let kind = path.strip_prefix("/api/worksheets/")?;
    (!kind.is_empty() && !kind.contains('/')).then_some(kind)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The XMP packet: IPTC creator, credit line, copyright notice, web
/// statement of rights (the license) and licensor URL (the worksheet's
/// page), plus the seed and source URL.
pub fn xmp_packet(source: &str, seed: u64, licensor: &str) -> String {
    let source = xml_escape(source);
    let licensor = xml_escape(licensor);
    format!(
        r#"<?xpacket begin="{bom}" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:dc="http://purl.org/dc/elements/1.1/"
    xmlns:photoshop="http://ns.adobe.com/photoshop/1.0/"
    xmlns:xmpRights="http://ns.adobe.com/xap/1.0/rights/"
    xmlns:plus="http://ns.useplus.org/ldf/xmp/1.0/"
    xmlns:pr="https://pencilready.com/ns/xmp/1.0/"
    photoshop:Credit="Pencil Ready"
    xmpRights:WebStatement="https://creativecommons.org/licenses/by/4.0/"
    dc:source="{source}"
    pr:Seed="{seed}">
   <dc:creator><rdf:Seq><rdf:li>Pencil Ready</rdf:li></rdf:Seq></dc:creator>
   <dc:rights><rdf:Alt><rdf:li xml:lang="x-default">© Pencil Ready, CC BY 4.0</rdf:li></rdf:Alt></dc:rights>
   <plus:Licensor><rdf:Seq><rdf:li rdf:parseType="Resource"><plus:LicensorURL>{licensor}</plus:LicensorURL></rdf:li></rdf:Seq></plus:Licensor>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="r"?>"#,
        bom = '\u{FEFF}',
    )
}

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Insert `xmp` as an `iTXt` chunk (keyword `XML:com.adobe.xmp`,
/// uncompressed) right after `IHDR`. `None` if `png` isn't a PNG that
/// starts with an `IHDR` chunk; the caller then serves it unchanged.
pub fn png_with_xmp(png: &[u8], xmp: &str) -> Option<Vec<u8>> {
    let after_sig = png.strip_prefix(PNG_SIGNATURE)?;
    let ihdr_len = u32::from_be_bytes(after_sig.get(0..4)?.try_into().ok()?) as usize;
    if after_sig.get(4..8)? != b"IHDR" {
        return None;
    }
    // length + type + data + crc
    let ihdr_end = PNG_SIGNATURE.len() + 4 + 4 + ihdr_len + 4;
    if png.len() < ihdr_end {
        return None;
    }

    let mut data = Vec::with_capacity(xmp.len() + 24);
    data.extend_from_slice(b"XML:com.adobe.xmp");
    data.push(0); // keyword terminator
    data.push(0); // compression flag: uncompressed
    data.push(0); // compression method
    data.push(0); // language tag: empty
    data.push(0); // translated keyword: empty
    data.extend_from_slice(xmp.as_bytes());

    let mut crc = crc32fast::Hasher::new();
    crc.update(b"iTXt");
    crc.update(&data);

    let mut out = Vec::with_capacity(png.len() + data.len() + 12);
    out.extend_from_slice(&png[..ihdr_end]);
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(b"iTXt");
    out.extend_from_slice(&data);
    out.extend_from_slice(&crc.finalize().to_be_bytes());
    out.extend_from_slice(&png[ihdr_end..]);
    Some(out)
}

/// Insert `xmp` in a `<metadata>` element as the first child of the root
/// `<svg>` (SVG's place for RDF/XMP). `None` if `svg` has no root `<svg …>`
/// start tag; the caller then serves it unchanged.
pub fn svg_with_xmp(svg: &[u8], xmp: &str) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(svg).ok()?;
    let root = text.find("<svg")?;
    let open_end = root + text[root..].find('>')? + 1;
    if text[..open_end].ends_with("/>") {
        return None; // an empty `<svg/>`: nothing to put metadata in
    }
    let mut out = String::with_capacity(text.len() + xmp.len() + 24);
    out.push_str(&text[..open_end]);
    out.push_str("<metadata>");
    out.push_str(xmp);
    out.push_str("</metadata>");
    out.push_str(&text[open_end..]);
    Some(out.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_url_is_clean_and_seeded() {
        assert_eq!(
            source_url(
                "/api/worksheets/add",
                Some("seed=42&digits=2%2C2&student_name=Ada&qr=true&share_url=https%3A%2F%2Fpencilready.com%2F&format=png"),
                42,
                "png",
            )
            .as_deref(),
            Some("https://pencilready.com/images/worksheets/add.png?seed=42&digits=2%2C2")
        );
        // Unseeded request: the resolved seed is added.
        assert_eq!(
            source_url("/api/worksheets/mean", Some("locale=no&format=svg"), 7, "svg").as_deref(),
            Some("https://pencilready.com/images/worksheets/mean.svg?seed=7&locale=no")
        );
        assert_eq!(
            source_url("/api/worksheets/mean", None, 7, "png").as_deref(),
            Some("https://pencilready.com/images/worksheets/mean.png?seed=7")
        );
        // Encoded keys are matched decoded: the name can't sneak through.
        assert_eq!(
            source_url("/api/worksheets/add", Some("seed=1&student%5Fname=Ada"), 1, "png").as_deref(),
            Some("https://pencilready.com/images/worksheets/add.png?seed=1")
        );
        assert_eq!(source_url("/openapi.json", None, 1, "png"), None);
    }

    #[test]
    fn page_url_follows_the_locale() {
        assert_eq!(
            page_url("/api/worksheets/add", Some("seed=1")).as_deref(),
            Some("https://pencilready.com/worksheets/add/")
        );
        assert_eq!(
            page_url("/api/worksheets/long-divide", Some("seed=1&locale=no")).as_deref(),
            Some("https://pencilready.com/no/worksheets/long-divide/")
        );
        // `us` is the API's name for the root (English) site's notation.
        assert_eq!(
            page_url("/api/worksheets/add", Some("locale=us")).as_deref(),
            Some("https://pencilready.com/worksheets/add/")
        );
        assert_eq!(page_url("/openapi.json", None), None);
    }

    #[test]
    fn xmp_escapes_the_source() {
        let x = xmp_packet(
            "https://pencilready.com/x.png?a=1&b=\"2\"",
            5,
            "https://pencilready.com/worksheets/add/",
        );
        assert!(x.contains(r#"dc:source="https://pencilready.com/x.png?a=1&amp;b=&quot;2&quot;""#));
        assert!(x.contains(r#"pr:Seed="5""#));
        assert!(x.contains(
            "<plus:LicensorURL>https://pencilready.com/worksheets/add/</plus:LicensorURL>"
        ));
    }

    #[test]
    fn with_xmp_inserts_an_itxt_chunk_after_ihdr() {
        // Minimal PNG: signature, IHDR (13 bytes), IEND.
        let mut png = PNG_SIGNATURE.to_vec();
        png.extend_from_slice(&13u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&[0; 13]);
        png.extend_from_slice(&[0; 4]);
        png.extend_from_slice(&0u32.to_be_bytes());
        png.extend_from_slice(b"IEND");
        png.extend_from_slice(&[0; 4]);

        let out = png_with_xmp(&png, "<x/>").unwrap();
        let chunk = &out[33..];
        let len = u32::from_be_bytes(chunk[0..4].try_into().unwrap()) as usize;
        assert_eq!(&chunk[4..8], b"iTXt");
        assert!(chunk[8..8 + len].starts_with(b"XML:com.adobe.xmp\0\0\0\0\0<x/>"));
        // Everything after the new chunk is the original tail, unchanged.
        assert_eq!(&chunk[8 + len + 4..], &png[33..]);

        assert_eq!(png_with_xmp(b"not a png", "<x/>"), None);
    }

    #[test]
    fn svg_with_xmp_puts_metadata_first_in_the_root() {
        let svg = br#"<?xml version="1.0"?><svg viewBox="0 0 1 1" xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>"#;
        let out = String::from_utf8(svg_with_xmp(svg, "<x/>").unwrap()).unwrap();
        assert_eq!(
            out,
            r#"<?xml version="1.0"?><svg viewBox="0 0 1 1" xmlns="http://www.w3.org/2000/svg"><metadata><x/></metadata><path d="M0 0"/></svg>"#
        );
        assert_eq!(svg_with_xmp(b"<svg/>", "<x/>"), None);
        assert_eq!(svg_with_xmp(b"<html></html>", "<x/>"), None);
    }
}
