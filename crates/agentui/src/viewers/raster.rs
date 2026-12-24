//! agentui's image-editor rasters (`markImages`, `paintMarks`, and the
//! `imageRendering: pixelated` of an image zoomed to 300% and more), on
//! the rasterizer nsh already carries (`nsh_core::svg`: resvg, whose
//! `<image>` decodes PNG, JPEG, GIF and WebP from a `data:` address).
//! What a canvas paints is an SVG of the same shapes here; no crate is
//! added but `png` to encode, which is in nsh's tree.
//!
//! Memory is bounded by nsh's raster limits (8192 pixels a side, 2^24 in
//! all): an image larger than that is drawn smaller,
//! keeping its shape.

use std::fmt::Write as _;

use nsh_core::element::ImageSrc;
use nsh_core::geometry::{Size, px};

use crate::components::image_editor::{ImageMark, ImageMarkTool, ImagePoint};

/// nsh's raster limits (`svg::MAX_SIDE`, `svg::MAX_PIXELS`), which nsh-core
/// exports only with its `svg` feature on (an app's host turns it on;
/// without it nothing is drawn here and the functions say so).
const MAX_SIDE: u64 = 8192;
const MAX_PIXELS: u64 = 1 << 24;

/// Why marks' images could not be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkImagesError {
    /// The bytes are no image nsh can draw.
    NotAnImage,
    /// The image could not be drawn (nsh's rasterizer refused it).
    Raster(String),
    /// A PNG could not be written.
    Encode(String),
}

impl std::fmt::Display for MarkImagesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAnImage => f.write_str("No image made"),
            Self::Raster(e) | Self::Encode(e) => f.write_str(e),
        }
    }
}

/// agentui's `markImages` options.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkImagesOptions {
    /// The annotated image's longest side, at most (agentui's `edge`, 2048).
    pub edge: u32,
    /// How much the marks cover the image under them (`tint`, 0.45).
    pub tint: f32,
    /// Their color, a CSS color (`color`, `"red"`).
    pub color: String,
}

impl Default for MarkImagesOptions {
    fn default() -> Self {
        Self {
            edge: 2048,
            tint: 0.45,
            color: "red".into(),
        }
    }
}

/// What `markImages` makes, as PNG bytes (agentui's Blobs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkedImages {
    /// The image with the marks tinted over it, at most `edge` long.
    pub annotated: Vec<u8>,
    /// As large as the image: transparent where marked, black elsewhere,
    /// as image models take for an edit.
    pub mask: Vec<u8>,
    /// The image's size in pixels.
    pub width: u32,
    /// The image's height in pixels.
    pub height: u32,
}

/// agentui's `paintMarks`: the marks as SVG shapes, `scale` times their
/// size, painted in `color` (a rectangle and a lasso filled, a brush's
/// line stroked with round ends and joins, a brush's dot a filled circle).
pub fn paint_marks(marks: &[ImageMark], scale: f64, color: &str) -> String {
    let color = attr(color);
    let mut out = String::new();
    let at = |p: &ImagePoint| (p.x * scale, p.y * scale);
    for mark in marks {
        let points = mark.points.as_deref().unwrap_or(&[]);
        match mark.kind {
            ImageMarkTool::Rect => {
                let (x, y) = (mark.x.unwrap_or(0.0), mark.y.unwrap_or(0.0));
                let (w, h) = (mark.width.unwrap_or(0.0), mark.height.unwrap_or(0.0));
                let _ = write!(
                    out,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{color}"/>"#,
                    x * scale,
                    y * scale,
                    w * scale,
                    h * scale
                );
            }
            ImageMarkTool::Lasso if !points.is_empty() => {
                let _ = write!(out, r#"<path fill="{color}" d=""#);
                for (i, p) in points.iter().enumerate() {
                    let (x, y) = at(p);
                    let _ = write!(out, "{}{x} {y}", if i == 0 { "M" } else { " L" });
                }
                out.push_str(r#" Z"/>"#);
            }
            ImageMarkTool::Brush if points.len() == 1 => {
                let (x, y) = at(&points[0]);
                let r = mark.size.unwrap_or(0.0) * scale / 2.0;
                let _ = write!(out, r#"<circle cx="{x}" cy="{y}" r="{r}" fill="{color}"/>"#);
            }
            ImageMarkTool::Brush if !points.is_empty() => {
                let _ = write!(
                    out,
                    r#"<path fill="none" stroke="{color}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round" d=""#,
                    mark.size.unwrap_or(0.0) * scale
                );
                for (i, p) in points.iter().enumerate() {
                    let (x, y) = at(p);
                    let _ = write!(out, "{}{x} {y}", if i == 0 { "M" } else { " L" });
                }
                out.push_str(r#""/>"#);
            }
            _ => {}
        }
    }
    out
}

/// agentui's `markImages`: from the image's bytes, the annotated image
/// (the marks tinted over it, painted solid and laid over at once, so
/// marks over each other are no darker) and the mask (black, the marks
/// cut out), as PNGs.
pub fn mark_images(
    image: &[u8],
    marks: &[ImageMark],
    options: &MarkImagesOptions,
) -> Result<MarkedImages, MarkImagesError> {
    let (embedded, width, height) = embeddable(image)?;
    let (w, h) = (f64::from(width), f64::from(height));
    let k = (f64::from(options.edge) / w.max(h)).min(1.0);
    let (aw, ah) = ((w * k).round().max(1.0), (h * k).round().max(1.0));
    let annotated = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{aw}" height="{ah}" viewBox="0 0 {aw} {ah}"><image href="{embedded}" x="0" y="0" width="{aw}" height="{ah}" preserveAspectRatio="none"/><g opacity="{}">{}</g></svg>"#,
        options.tint.clamp(0.0, 1.0),
        paint_marks(marks, aw / w, &options.color)
    );
    let mask = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs><mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}"><rect width="{w}" height="{h}" fill="white"/>{}</mask></defs><rect width="{w}" height="{h}" fill="black" mask="url(#m)"/></svg>"#,
        paint_marks(marks, 1.0, "black")
    );
    let annotated = draw(&annotated, aw.max(ah) as u32)?;
    let mask = draw(&mask, width.max(height))?;
    Ok(MarkedImages {
        annotated: png(&annotated)?,
        mask: png(&mask)?,
        width,
        height,
    })
}

/// The image drawn with each of its pixels a block (agentui's
/// `imageRendering: pixelated`, from 300%): its pixels enlarged `factor`
/// times with no smoothing (resvg's nearest `image-rendering`), so a view
/// scaling it further blurs only the blocks' edges. `None` for no raster
/// image, or one too large to enlarge within nsh's limits.
pub fn pixelated(image: &[u8], factor: u32) -> Option<ImageSrc> {
    let (w, h, pixels, width, height) = enlarged(image, factor)?;
    Some(ImageSrc::rgba(w, h, pixels).size(Size::new(px(width as f32), px(height as f32))))
}

/// The enlarged pixels ([`pixelated`]'s), with the image's own size.
fn enlarged(image: &[u8], factor: u32) -> Option<(u32, u32, Vec<u8>, u32, u32)> {
    if nsh_core::svg::sniff(image) {
        // Drawn at any size, it has no pixels to show.
        return None;
    }
    let (embedded, width, height) = embeddable(image).ok()?;
    let f = enlarge_by(width, height, factor)?;
    let (w, h) = (width * f, height * f);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {width} {height}"><image href="{embedded}" width="{width}" height="{height}" image-rendering="optimizeSpeed" preserveAspectRatio="none"/></svg>"#
    );
    let (rw, rh, pixels) = draw(&svg, w.max(h)).ok()?;
    Some((rw, rh, pixels, width, height))
}

/// The integer enlargement, at most `factor`, that keeps the image within
/// nsh's raster limits; `None` below 2.
pub fn enlarge_by(width: u32, height: u32, factor: u32) -> Option<u32> {
    let mut f = factor.min(8);
    while f >= 2 {
        let (w, h) = (
            u64::from(width) * u64::from(f),
            u64::from(height) * u64::from(f),
        );
        if w.max(h) <= MAX_SIDE && w * h <= MAX_PIXELS {
            return Some(f);
        }
        f -= 1;
    }
    None
}

/// The image as a `data:` address an SVG's `<image>` draws, with its size
/// in pixels: a raster as it is, an SVG drawn to a PNG at its size first
/// (nsh draws no SVG inside an SVG's `<image>`).
fn embeddable(image: &[u8]) -> Result<(String, u32, u32), MarkImagesError> {
    if nsh_core::svg::sniff(image) {
        let size = nsh_core::svg::size(image).map_err(|_| MarkImagesError::NotAnImage)?;
        let (w, h) = (
            size.width.0.round().max(1.0),
            size.height.0.round().max(1.0),
        );
        let raster = nsh_core::svg::rasterize(image, w.max(h) as u32)
            .map_err(|e| MarkImagesError::Raster(format!("{e:?}")))?;
        let bytes = png(&(raster.width, raster.height, straight(raster.pixels)))?;
        return Ok((data_uri("image/png", &bytes), raster.width, raster.height));
    }
    let mime = nsh_core::picker::sniff(image).ok_or(MarkImagesError::NotAnImage)?;
    if !matches!(
        mime,
        "image/png" | "image/jpeg" | "image/gif" | "image/webp"
    ) {
        return Err(MarkImagesError::NotAnImage);
    }
    let size = nsh_core::picker::image_size(image).ok_or(MarkImagesError::NotAnImage)?;
    let (w, h) = (size.width.0.max(1) as u32, size.height.0.max(1) as u32);
    Ok((data_uri(mime, image), w, h))
}

/// Check the alpha channel of a small rendering of the image.
pub(crate) fn has_transparency(image: &[u8]) -> Option<bool> {
    let pixels = if nsh_core::svg::sniff(image) {
        nsh_core::svg::rasterize(image, 32).ok()?.pixels
    } else {
        let (embedded, _, _) = embeddable(image).ok()?;
        let sample = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><image href="{embedded}" width="32" height="32" preserveAspectRatio="none"/></svg>"#
        );
        draw(&sample, 32).ok()?.2
    };
    Some(pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] < 255))
}

/// An SVG drawn with its longest side `longest` pixels: straight RGBA.
fn draw(svg: &str, longest: u32) -> Result<(u32, u32, Vec<u8>), MarkImagesError> {
    let raster = nsh_core::svg::rasterize(svg.as_bytes(), longest.max(1))
        .map_err(|e| MarkImagesError::Raster(format!("{e:?}")))?;
    Ok((raster.width, raster.height, straight(raster.pixels)))
}

/// Premultiplied RGBA made straight.
fn straight(mut pixels: Vec<u8>) -> Vec<u8> {
    for px in pixels.as_chunks_mut::<4>().0 {
        let a = u32::from(px[3]);
        if a != 0 && a != 255 {
            for c in &mut px[..3] {
                *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    pixels
}

/// Straight RGBA as a PNG.
fn png(raster: &(u32, u32, Vec<u8>)) -> Result<Vec<u8>, MarkImagesError> {
    let (w, h, pixels) = raster;
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, *w, *h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| MarkImagesError::Encode(e.to_string()))?;
        writer
            .write_image_data(pixels)
            .map_err(|e| MarkImagesError::Encode(e.to_string()))?;
    }
    Ok(out)
}

/// A `data:` address of `bytes`, base64.
pub(crate) fn data_uri(mime: &str, bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(mime.len() + 13 + bytes.len().div_ceil(3) * 4);
    out.push_str("data:");
    out.push_str(mime);
    out.push_str(";base64,");
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        let digits = [18, 12, 6, 0].map(|s| ABC[((n >> s) & 63) as usize] as char);
        out.push(digits[0]);
        out.push(digits[1]);
        out.push(if chunk.len() > 1 { digits[2] } else { '=' });
        out.push(if chunk.len() > 2 { digits[3] } else { '=' });
    }
    out
}

/// A value for an SVG attribute.
fn attr(v: &str) -> String {
    v.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PNG of `w` × `h` of one color, straight RGBA.
    fn solid(w: u32, h: u32, rgba: [u8; 4]) -> Vec<u8> {
        png(&(w, h, rgba.repeat((w * h) as usize))).unwrap()
    }

    fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        buf.truncate(info.buffer_size());
        (info.width, info.height, buf)
    }

    fn at(img: &(u32, u32, Vec<u8>), x: u32, y: u32) -> [u8; 4] {
        let i = ((y * img.0 + x) * 4) as usize;
        [img.2[i], img.2[i + 1], img.2[i + 2], img.2[i + 3]]
    }

    #[test]
    fn checkerboard_uses_pixel_alpha_even_for_wide_images() {
        assert_eq!(
            has_transparency(&solid(64, 32, [0, 0, 0, 255])),
            Some(false)
        );
        assert_eq!(has_transparency(&solid(64, 32, [0, 0, 0, 128])), Some(true));
        assert_eq!(has_transparency(&[]), None);
    }

    #[test]
    fn base64_as_the_web_writes_it() {
        assert_eq!(data_uri("a/b", b"M"), "data:a/b;base64,TQ==");
        assert_eq!(data_uri("a/b", b"Ma"), "data:a/b;base64,TWE=");
        assert_eq!(data_uri("a/b", b"Man"), "data:a/b;base64,TWFu");
    }

    #[test]
    fn the_mask_is_black_with_the_marks_cut_out_and_as_large_as_the_image() {
        let image = solid(40, 20, [255, 255, 255, 255]);
        let marks = [ImageMark::rect(0.0, 0.0, 10.0, 10.0)];
        let made = mark_images(&image, &marks, &MarkImagesOptions::default()).unwrap();
        let mask = decode(&made.mask);
        assert_eq!((mask.0, mask.1), (40, 20));
        assert_eq!(at(&mask, 5, 5)[3], 0, "marked: transparent");
        assert_eq!(at(&mask, 30, 15), [0, 0, 0, 255], "elsewhere: black");
    }

    #[test]
    fn the_annotated_image_tints_the_marks_once_and_fits_the_edge() {
        let image = solid(400, 200, [255, 255, 255, 255]);
        // Two rectangles over each other: no darker where they overlap.
        let marks = [
            ImageMark::rect(0.0, 0.0, 200.0, 200.0),
            ImageMark::rect(100.0, 0.0, 200.0, 200.0),
        ];
        let options = MarkImagesOptions {
            edge: 100,
            ..MarkImagesOptions::default()
        };
        let made = mark_images(&image, &marks, &options).unwrap();
        let shown = decode(&made.annotated);
        assert_eq!((shown.0, shown.1), (100, 50));
        let once = at(&shown, 10, 25);
        let twice = at(&shown, 40, 25);
        assert_eq!(once, twice);
        // 45% red over white.
        assert_eq!(once[0], 255);
        assert!((i32::from(once[1]) - 140).abs() <= 2, "{once:?}");
        assert_eq!(at(&shown, 90, 25), [255, 255, 255, 255]);
    }

    #[test]
    fn a_brush_strokes_round_and_a_dot_is_a_circle() {
        let svg = paint_marks(
            &[
                ImageMark::brush(vec![ImagePoint { x: 1.0, y: 2.0 }], 4.0),
                ImageMark::brush(
                    vec![ImagePoint { x: 0.0, y: 0.0 }, ImagePoint { x: 3.0, y: 4.0 }],
                    2.0,
                ),
            ],
            2.0,
            "red",
        );
        assert!(
            svg.contains(r#"<circle cx="2" cy="4" r="4" fill="red"/>"#),
            "{svg}"
        );
        assert!(
            svg.contains(r#"stroke-width="4" stroke-linecap="round""#),
            "{svg}"
        );
        assert!(svg.contains(r#"d="M0 0 L6 8""#), "{svg}");
    }

    #[test]
    fn pixelated_enlarges_each_pixel_into_a_block_within_the_limits() {
        // Two pixels side by side, black and white.
        let image = png(&(2, 1, [[0, 0, 0, 255], [255, 255, 255, 255]].concat())).unwrap();
        let big = enlarged(&image, 4).unwrap();
        assert_eq!((big.0, big.1, big.3, big.4), (8, 4, 2, 1));
        let px = |x: u32, y: u32| at(&(big.0, big.1, big.2.clone()), x, y);
        // Hard edges: the first four columns black, the rest white.
        assert_eq!(px(0, 0), [0, 0, 0, 255]);
        assert_eq!(px(3, 3), [0, 0, 0, 255]);
        assert_eq!(px(4, 0), [255, 255, 255, 255]);
        assert!(pixelated(&image, 4).is_some());
        assert_eq!(enlarge_by(2, 1, 4), Some(4));
        assert_eq!(enlarge_by(8192, 10, 4), None);
        assert_eq!(enlarge_by(2000, 1000, 8), Some(2));
        assert_eq!(enlarge_by(3000, 2000, 8), None);
        assert!(pixelated(b"not an image", 4).is_none());
    }

    #[test]
    fn not_an_image_says_so() {
        assert_eq!(
            mark_images(b"text", &[], &MarkImagesOptions::default()),
            Err(MarkImagesError::NotAnImage)
        );
    }
}
