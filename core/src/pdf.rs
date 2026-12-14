//! A tiny, dependency-free PDF writer: one page of an exact physical size with
//! one JPEG filling it. Printing a PDF at "Actual size" keeps photos exact.

/// Builds a one-page PDF; `jpeg` is shown edge to edge on a page of `w_mm` × `h_mm`.
pub fn single_image(
    jpeg: &[u8],
    px_w: u32,
    px_h: u32,
    w_mm: f32,
    h_mm: f32,
    title: &str,
) -> Vec<u8> {
    let pt = |mm: f32| mm / 25.4 * 72.0;
    let (w, h) = (pt(w_mm), pt(h_mm));
    let content = format!("q\n{w:.3} 0 0 {h:.3} 0 0 cm\n/Im0 Do\nQ\n");
    let safe_title: String = title
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .filter(|c| !matches!(c, '(' | ')' | '\\'))
        .collect();
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    let mut obj = |out: &mut Vec<u8>, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", offsets.len()).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
    obj(&mut out, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    obj(
        &mut out,
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.3} {h:.3}] \
             /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>"
        )
        .as_bytes(),
    );
    let mut img = format!(
        "<< /Type /XObject /Subtype /Image /Width {px_w} /Height {px_h} \
         /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
        jpeg.len()
    )
    .into_bytes();
    img.extend_from_slice(jpeg);
    img.extend_from_slice(b"\nendstream");
    obj(&mut out, &img);
    let mut c = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    c.extend_from_slice(content.as_bytes());
    c.extend_from_slice(b"endstream");
    obj(&mut out, &c);
    obj(
        &mut out,
        format!("<< /Title ({safe_title}) /Producer (Pasukaba by KoolHippo LLC) >>").as_bytes(),
    );
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes(),
    );
    for o in &offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info {} 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            offsets.len() + 1,
            offsets.len()
        )
        .as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_has_exact_mediabox_and_valid_xref() {
        let pdf = single_image(
            b"\xFF\xD8fakejpeg\xFF\xD9",
            10,
            15,
            101.6,
            152.4,
            "Test (x)",
        );
        let s = String::from_utf8_lossy(&pdf);
        assert!(s.starts_with("%PDF-1.4"));
        assert!(s.contains("/MediaBox [0 0 288.000 432.000]"));
        assert!(s.contains("/Title (Test x)"));
        // Every xref offset (byte position) points at "N 0 obj".
        let tail = String::from_utf8_lossy(&pdf[pdf.len() - 40..]).to_string();
        let xref_at: usize = tail
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let table = String::from_utf8_lossy(&pdf[xref_at..]).to_string();
        assert!(table.starts_with("xref"));
        for (i, line) in table.lines().skip(3).take(6).enumerate() {
            let off: usize = line[..10].parse().unwrap();
            assert!(
                pdf[off..].starts_with(format!("{} 0 obj", i + 1).as_bytes()),
                "obj {}",
                i + 1
            );
        }
    }
}
