//! ImageEditor: agentui's `src/components/image-editor.tsx`, written by hand
//!: an image to look at
//! closely and to mark areas of. Fitted at first (a small one at its size),
//! zoomed by a click (Alt+click out), Ctrl or Alt with the wheel, a pinch,
//! its buttons or + − 0 1; moved by scrolling or dragging. With `has_mark`
//! the reader brushes, circles or frames areas in the image's own pixels and
//! sends them by the button beside them (the `Mark` event, awaited).
//!
//! agentui scrolls the zoomed image both ways in one `overflow-auto` div;
//! nsh's scroll views scroll one way, so a vertical scroll holds a
//! horizontal one, as MediaViewer's. The pointer is the touch responder of
//! the content (the mouse's too); the marks are an SVG of agentui's
//! `Sketch` markup, its strokes as thin at any zoom by their widths divided
//! by the scale (nsh's SVG takes no `vector-effect`).
// tsx2rs-override: src/components/image-editor.tsx#ImageEditor
// source-sha256: cc6f889da965ac08db53ebbb3b5179b4416e5ef7543c8870b6aa850deba9a59b
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    Cursor, LineHeight, PointerType, PressEvent, TouchEvent, TouchPhase, WheelDelta,
    element::StyleRefinement,
    element::{Idiom, ImageSrc, ResizeMode},
    keymap::When,
    prelude::*,
};

use super::viewer::{ViewerEditDocked, ViewerEditSlot, viewer_edit_label};
use crate::scroll::scroll;
use crate::{
    func::Func,
    node::Node,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        empty::{empty, empty_content, empty_description, empty_header, empty_media, empty_title},
        icon::{IconName, glyph_stroked},
        spinner::spinner,
        toggle::{ToggleSize, toggle},
        toggle_group::{toggle_group, toggle_group_item},
        tooltip::tooltip,
    },
    viewers::zoom::{ZOOM_STEPS, next_zoom},
};

/// A point on the image, in its own pixels (agentui's `ImagePoint`).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct ImagePoint {
    /// Across.
    pub x: f64,
    /// Down.
    pub y: f64,
}

/// An image's size, in its own pixels (agentui's `ImageSize`).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct ImageSize {
    /// Across.
    pub width: f64,
    /// Down.
    pub height: f64,
}

/// How an area is marked (agentui's `ImageMarkTool`, a mark's `kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ImageMarkTool {
    /// Brushed, as wide as the brush.
    #[default]
    Brush,
    /// Circled with the lasso.
    Lasso,
    /// A rectangle.
    Rect,
}

/// An area marked on an image, in its own pixels (agentui's `ImageMark`, a
/// union by `kind`: a rectangle's `x`, `y`, `width`, `height`; a lasso's
/// `points`; a brush's `points` and `size`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ImageMark {
    /// Which it is.
    pub kind: ImageMarkTool,
    /// A rectangle's left.
    #[prop(skip_none)]
    pub x: Option<f64>,
    /// A rectangle's top.
    #[prop(skip_none)]
    pub y: Option<f64>,
    /// A rectangle's width.
    #[prop(skip_none)]
    pub width: Option<f64>,
    /// A rectangle's height.
    #[prop(skip_none)]
    pub height: Option<f64>,
    /// A lasso's or a brush's line.
    #[prop(skip_none)]
    pub points: Option<Vec<ImagePoint>>,
    /// A brush's width.
    #[prop(skip_none)]
    pub size: Option<f64>,
}

impl ImageMark {
    /// A rectangle.
    pub fn rect(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            kind: ImageMarkTool::Rect,
            x: Some(x),
            y: Some(y),
            width: Some(width),
            height: Some(height),
            ..Self::default()
        }
    }

    /// Circled along `points`.
    pub fn lasso(points: Vec<ImagePoint>) -> Self {
        Self {
            kind: ImageMarkTool::Lasso,
            points: Some(points),
            ..Self::default()
        }
    }

    /// Brushed along `points`, `size` wide.
    pub fn brush(points: Vec<ImagePoint>, size: f64) -> Self {
        Self {
            kind: ImageMarkTool::Brush,
            points: Some(points),
            size: Some(size),
            ..Self::default()
        }
    }

    fn points(&self) -> &[ImagePoint] {
        self.points.as_deref().unwrap_or(&[])
    }

    fn rect_of(&self) -> (f64, f64, f64, f64) {
        (
            self.x.unwrap_or(0.0),
            self.y.unwrap_or(0.0),
            self.width.unwrap_or(0.0),
            self.height.unwrap_or(0.0),
        )
    }
}

// A viewer's steps, on to 2000% for the pixels.
fn min_scale() -> f64 {
    ZOOM_STEPS[0]
}
fn max_scale() -> f64 {
    ZOOM_STEPS[ZOOM_STEPS.len() - 1]
}
// Room around the image: none in a viewer, fitted to its edges.
const PAD_OWN: f64 = 12.0;
// A press that moves less is a click.
const SLOP: f64 = 4.0;
// Brush widths on the screen; on the image, as it is zoomed.
const BRUSHES: [f64; 3] = [12.0, 28.0, 56.0];
// A mark smaller on the screen is a slip.
const SMALLEST: f64 = 6.0;
// From this zoom on, the image's pixels show as blocks (agentui's
// `imageRendering: pixelated`).
const PIXELATED: f64 = 3.0;
// A new point of a line no nearer, on the screen.
const STEP: f64 = 2.0;

fn clamp_scale(scale: f64) -> f64 {
    scale.clamp(min_scale(), max_scale())
}
fn zoom_in(scale: f64) -> f64 {
    next_zoom(scale, 1.0, min_scale(), max_scale())
}
fn zoom_out(scale: f64) -> f64 {
    next_zoom(scale, -1.0, min_scale(), max_scale())
}

/// agentui's `wheelFactor`: a pinch, or a wheel with Ctrl or Alt, in step
/// with how far it moves.
pub fn wheel_factor(delta_y: f64, lines: bool) -> f64 {
    let pixels = if lines { delta_y * 16.0 } else { delta_y };
    (-pixels.clamp(-12.0, 12.0) / 100.0).exp()
}

/// agentui's `fitScale`: to fit the frame; a small image is not made larger.
pub fn fit_in(image: ImageSize, frame: ImageSize, pad: f64) -> f64 {
    if image.width <= 0.0 || image.height <= 0.0 {
        return 1.0;
    }
    1f64.min((frame.width - 2.0 * pad).max(0.0) / image.width)
        .min((frame.height - 2.0 * pad).max(0.0) / image.height)
}

/// Where the image starts: centred if smaller than the frame.
fn offset(frame: f64, image: f64, pad: f64) -> f64 {
    pad.max((frame - image) / 2.0)
}

fn clamp_to(value: f64, max: f64) -> f64 {
    value.max(0.0).min(max)
}

/// agentui's `rectBetween`: the rectangle between two points, in the image,
/// in whole pixels.
pub fn rect_between(a: ImagePoint, b: ImagePoint, size: ImageSize) -> ImageMark {
    // JavaScript's Math.round: halves up.
    let round = |v: f64| (v + 0.5).floor();
    let x1 = round(clamp_to(a.x.min(b.x), size.width));
    let y1 = round(clamp_to(a.y.min(b.y), size.height));
    let x2 = round(clamp_to(a.x.max(b.x), size.width));
    let y2 = round(clamp_to(a.y.max(b.y), size.height));
    ImageMark::rect(x1, y1, x2 - x1, y2 - y1)
}

/// agentui's `markBounds`: the rectangle around marks, in the image, a
/// brush's width included.
pub fn mark_bounds(marks: &[ImageMark], size: ImageSize) -> ImageMark {
    let (mut x1, mut y1, mut x2, mut y2) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    let mut take = |x: f64, y: f64, r: f64| {
        x1 = x1.min(x - r);
        y1 = y1.min(y - r);
        x2 = x2.max(x + r);
        y2 = y2.max(y + r);
    };
    for mark in marks {
        if mark.kind == ImageMarkTool::Rect {
            let (x, y, w, h) = mark.rect_of();
            take(x, y, 0.0);
            take(x + w, y + h, 0.0);
        } else {
            let r = if mark.kind == ImageMarkTool::Brush {
                mark.size.unwrap_or(0.0) / 2.0
            } else {
                0.0
            };
            for p in mark.points() {
                take(p.x, p.y, r);
            }
        }
    }
    rect_between(
        ImagePoint { x: x1, y: y1 },
        ImagePoint { x: x2, y: y2 },
        size,
    )
}

/// agentui's `large`: large enough on the screen not to be a slip.
fn large(mark: &ImageMark, scale: f64) -> bool {
    match mark.kind {
        ImageMarkTool::Brush => true,
        ImageMarkTool::Rect => {
            let (_, _, w, h) = mark.rect_of();
            w * scale >= SMALLEST && h * scale >= SMALLEST
        }
        ImageMarkTool::Lasso => {
            let p = mark.points();
            if p.len() < 3 {
                return false;
            }
            let span = |f: fn(&ImagePoint) -> f64| {
                let (lo, hi) = p
                    .iter()
                    .map(f)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
                        (l.min(v), h.max(v))
                    });
                hi - lo
            };
            span(|p| p.x) * scale >= SMALLEST && span(|p| p.y) * scale >= SMALLEST
        }
    }
}

fn points_of(points: &[ImagePoint]) -> String {
    points
        .iter()
        .map(|p| format!("{},{}", p.x, p.y))
        .collect::<Vec<_>>()
        .join(" ")
}

/// agentui's `Sketch` as SVG markup, in the image's pixels (its `viewBox`):
/// the brushes' halos, the fills at one opacity, the outlines on a white
/// halo and the brush's outline at `cursor`. `ink` is the text colour
/// (agentui's `text-neutral-900`); outlines are `1.5` and `4` screen points
/// wide at `scale` (agentui's `vector-effect: non-scaling-stroke`).
pub fn sketch_markup(
    marks: &[ImageMark],
    drawing: Option<usize>,
    cursor: Option<(ImagePoint, f64)>,
    size: ImageSize,
    scale: f64,
    ink: &str,
) -> String {
    let k = 1.0 / scale.max(1e-6);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" overflow=\"visible\">",
        size.width,
        size.height,
        size.width * scale,
        size.height * scale
    );
    // Under a brush's stroke, wider: its halo.
    s.push_str("<g opacity=\"0.5\" fill=\"none\" stroke=\"white\" stroke-linecap=\"round\" stroke-linejoin=\"round\">");
    for m in marks.iter().filter(|m| m.kind == ImageMarkTool::Brush) {
        let size = m.size.unwrap_or(0.0);
        match m.points() {
            [p] => s.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"white\" stroke=\"none\"/>",
                p.x,
                p.y,
                size / 2.0 + 2.0 * k
            )),
            points => s.push_str(&format!(
                "<polyline points=\"{}\" stroke-width=\"{}\"/>",
                points_of(points),
                size + 4.0 * k
            )),
        }
    }
    s.push_str("</g>");
    // One opacity for them all: over each other, no darker.
    s.push_str(&format!(
        "<g opacity=\"0.35\" fill=\"{ink}\" stroke=\"{ink}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">"
    ));
    for m in marks {
        match m.kind {
            ImageMarkTool::Rect => {
                let (x, y, w, h) = m.rect_of();
                if w > 0.0 && h > 0.0 {
                    s.push_str(&format!(
                        "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" stroke=\"none\"/>"
                    ));
                }
            }
            ImageMarkTool::Lasso => {
                if m.points().len() >= 2 {
                    s.push_str(&format!(
                        "<polygon points=\"{}\" stroke=\"none\"/>",
                        points_of(m.points())
                    ));
                }
            }
            ImageMarkTool::Brush => match m.points() {
                [p] => s.push_str(&format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" stroke=\"none\"/>",
                    p.x,
                    p.y,
                    m.size.unwrap_or(0.0) / 2.0
                )),
                points if points.len() >= 2 => s.push_str(&format!(
                    "<polyline points=\"{}\" fill=\"none\" stroke-width=\"{}\"/>",
                    points_of(points),
                    m.size.unwrap_or(0.0)
                )),
                _ => {}
            },
        }
    }
    s.push_str("</g>");
    // Outlined, as thin at any zoom, on a white halo.
    let outline = |s: &mut String, stroke: &str| {
        for (i, m) in marks.iter().enumerate() {
            match m.kind {
                ImageMarkTool::Rect => {
                    let (x, y, w, h) = m.rect_of();
                    if w > 0.0 && h > 0.0 {
                        s.push_str(&format!(
                            "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"/>"
                        ));
                    }
                }
                ImageMarkTool::Lasso => {
                    let mut p = m.points().to_vec();
                    if Some(i) != drawing
                        && let Some(first) = p.first().copied()
                    {
                        p.push(first);
                    }
                    if p.len() >= 2 {
                        s.push_str(&format!("<polyline points=\"{}\"/>", points_of(&p)));
                    }
                }
                ImageMarkTool::Brush => {}
            }
        }
        let _ = stroke;
    };
    s.push_str(&format!(
        "<g fill=\"none\" stroke=\"white\" stroke-opacity=\"0.8\" stroke-width=\"{}\" stroke-linejoin=\"round\">",
        4.0 * k
    ));
    outline(&mut s, "white");
    if let Some((p, size)) = cursor {
        s.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
            p.x,
            p.y,
            size / 2.0
        ));
    }
    s.push_str("</g>");
    s.push_str(&format!(
        "<g fill=\"none\" stroke=\"{ink}\" stroke-width=\"{}\">",
        1.5 * k
    ));
    outline(&mut s, ink);
    if let Some((p, size)) = cursor {
        s.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
            p.x,
            p.y,
            size / 2.0
        ));
    }
    s.push_str("</g></svg>");
    s
}

/// The zoom button's label, by the zoom percent and whether the image is fitted.
type ZoomLabel = Func<dyn Fn(&str, bool) -> SharedString>;

/// agentui's `ImageEditorLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ImageEditorLabels {
    /// How the image is zoomed, for a screen reader.
    #[prop(default = ImageEditorLabels::default().zoom_hint)]
    pub zoom_hint: SharedString,
    /// Its toolbar.
    #[prop(default = ImageEditorLabels::default().toolbar)]
    pub toolbar: SharedString,
    /// `zoomIn`.
    #[prop(default = ImageEditorLabels::default().zoom_in)]
    pub zoom_in: SharedString,
    /// `zoomOut`.
    #[prop(default = ImageEditorLabels::default().zoom_out)]
    pub zoom_out: SharedString,
    /// The zoom button: to the actual size, and back to fit.
    #[prop(default = ImageEditorLabels::default().zoom)]
    pub zoom: ZoomLabel,
    /// `fit`.
    #[prop(default = ImageEditorLabels::default().fit)]
    pub fit: SharedString,
    /// `actualSize`.
    #[prop(default = ImageEditorLabels::default().actual_size)]
    pub actual_size: SharedString,
    /// The button to mark areas: its word, short.
    #[prop(default = ImageEditorLabels::default().mark)]
    pub mark: SharedString,
    /// Its tooltip: what it does, whole.
    #[prop(default = ImageEditorLabels::default().mark_hint)]
    pub mark_hint: SharedString,
    /// The marking tools.
    #[prop(default = ImageEditorLabels::default().tools)]
    pub tools: SharedString,
    /// `brush`.
    #[prop(default = ImageEditorLabels::default().brush)]
    pub brush: SharedString,
    /// `lasso`.
    #[prop(default = ImageEditorLabels::default().lasso)]
    pub lasso: SharedString,
    /// `rect`.
    #[prop(default = ImageEditorLabels::default().rect)]
    pub rect: SharedString,
    /// `undo`.
    #[prop(default = ImageEditorLabels::default().undo)]
    pub undo: SharedString,
    /// `clear`.
    #[prop(default = ImageEditorLabels::default().clear)]
    pub clear: SharedString,
    /// The app's action on the marks, beside them.
    #[prop(default = ImageEditorLabels::default().send)]
    pub send: SharedString,
    /// `sending`.
    #[prop(default = ImageEditorLabels::default().sending)]
    pub sending: SharedString,
    /// When the app's action fails without saying why.
    #[prop(default = ImageEditorLabels::default().send_failed)]
    pub send_failed: SharedString,
    /// `failed`.
    #[prop(default = ImageEditorLabels::default().failed)]
    pub failed: SharedString,
}

impl Default for ImageEditorLabels {
    fn default() -> Self {
        Self {
            zoom_hint: "Click to zoom in, Alt+click to zoom out; + and − zoom, 0 fits, 1 is the actual size".into(),
            toolbar: "Image".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            zoom: Func(Rc::new(|percent: &str, fitted: bool| {
                if fitted {
                    format!("Fit · {percent}").into()
                } else {
                    SharedString::from(percent.to_owned())
                }
            })),
            fit: "Fit to the frame".into(),
            actual_size: "Actual size".into(),
            mark: "Mark".into(),
            mark_hint: "Mark an area to edit".into(),
            tools: "Marking".into(),
            brush: "Brush ([ and ] change its width)".into(),
            lasso: "Lasso".into(),
            rect: "Rectangle".into(),
            undo: "Undo".into(),
            clear: "Clear marks".into(),
            send: "Edit this".into(),
            sending: "Preparing…".into(),
            send_failed: "Could not prepare the edit. Try again.".into(),
            failed: "This image cannot be shown".into(),
        }
    }
}

/// The props of [`ImageEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImageEditorProps {
    /// agentui's `src`.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What it shows, for those who do not see it.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// The app's buttons in its toolbar: e.g. copy, download.
    pub actions: Prop<Option<Slot>>,
    /// Whether the app takes marks (agentui's `onMark` given; the `Mark`
    /// event): with none, nothing can be marked.
    #[prop(default)]
    pub has_mark: Prop<bool>,
    /// Port-only: the app answers a `Mark` by the methods (`mark_done`,
    /// `mark_failed`), not its reply (a TSX handler, which cannot answer
    /// one; the face sets it).
    #[prop(default)]
    pub answers_by_methods: Prop<bool>,
    /// Marks to show while not marking, e.g. those sent.
    pub marks: Prop<Option<Vec<ImageMark>>>,
    /// A mask of what changed (transparent where it did): the rest dims,
    /// then clears, as the image opens.
    pub highlight: Prop<Option<SharedString>>,
    /// Its zoom is the app's (agentui's `zoom` given): `zoom`, `None` fits.
    #[prop(default)]
    pub zoom_controlled: Prop<bool>,
    /// The app's zoom while `zoom_controlled`: a scale (1 its own size);
    /// `None`, fitted.
    pub zoom: Prop<Option<f64>>,
    /// In a viewer (MediaViewer's): no bar of its own, its marking tools in
    /// the viewer's bar of edits, drawn to the frame's edges.
    #[prop(default)]
    pub viewer: Prop<bool>,
    /// Drawn on a checkerboard, for its transparent parts.
    #[prop(default = true)]
    pub checkered: Prop<bool>,
    /// Its size in its own pixels, if the app knows it: laid out at it
    /// while it loads.
    pub width: Prop<Option<f64>>,
    /// See `width`.
    pub height: Prop<Option<f64>>,
    /// A smaller copy of it, shown at its size till it has loaded.
    pub thumbnail: Prop<Option<SharedString>>,
    /// A tiny stand-in under the thumbnail.
    pub placeholder: Prop<Option<SharedString>>,
    /// The mark button's icon, the app's; else an image with AI's sparkle.
    pub mark_icon: Prop<Option<Slot>>,
    /// What a Rust caller gives its slots as nodes, made where they are placed.
    #[prop(default)]
    pub slot_nodes: Prop<crate::node::Nodes>,
    /// Port-only, Rust: the viewer's bar of edits its tools fill, given by
    /// the viewer that holds it (nsh's contexts are what builds an element,
    /// so the frame's own does not reach a view its caller made).
    pub edit_slot: Prop<Option<crate::node::Target>>,
    /// Port-only, Rust: that bar is docked on the viewer's island (agentui's
    /// `ViewerEditDocked`).
    #[prop(default)]
    pub edit_docked: Prop<bool>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<ImageEditorLabels>,
    /// Port-only: the zoom button's words from TSX, `\u{1}` its percent
    /// (agentui's `labels.zoom(percent, false)`).
    pub zoom_template: Prop<Option<SharedString>>,
    /// The same, fitted (`labels.zoom(percent, true)`).
    pub zoom_fit_template: Prop<Option<SharedString>>,
}

/// The events of an [`ImageEditor`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageEditorEvent {
    /// The reader sends the marks (`onMark`): the button waits for the
    /// `reply` (crate::answer); a failure's message shows, else the marks
    /// are cleared and marking ends.
    Mark {
        /// The marks, in the image's pixels.
        marks: Vec<ImageMark>,
        /// The image's size.
        size: ImageSize,
        /// The answer it awaits.
        reply: crate::answer::Reply<()>,
    },
    /// Its zoom changed (`onZoomChange`): a scale, `None` fitted.
    #[args(zoom)]
    ZoomChange(Option<f64>),
    /// The scale it is drawn at, and the one that fits (`onScaleChange`).
    ScaleChange {
        /// Drawn at.
        scale: f64,
        /// Fitted at.
        fit: f64,
    },
}

/// An [`ImageEditor`]'s methods: the answers of a TSX app's `onMark`.
pub struct ImageEditorMethods {
    outcome: Signal<Option<Result<(), SharedString>>>,
}

#[methods]
impl ImageEditorMethods {
    /// The app's work on the marks is done: they are cleared.
    pub fn mark_done(&self) {
        self.outcome.set(Some(Ok(())));
    }

    /// The app's work failed with `message` (empty: the editor's own words).
    pub fn mark_failed(&self, message: SharedString) {
        self.outcome.set(Some(Err(message)));
    }
}

fn icon(name: IconName, size: f32) -> nsh_core::element::Image {
    glyph_stroked(move || name, None, "2").size(px(size))
}

/// The marks being made and those before each change, to undo it.
#[derive(Debug, Clone, PartialEq, Default)]
struct Edit {
    marks: Vec<ImageMark>,
    past: Vec<Vec<ImageMark>>,
}

/// Optional remote image-size bridge provided via context by `MediaViewer`
/// under `answers_by_methods` so a TSX face can route size queries through JS's
/// `Image.getSize`. Pure Rust callers leave this absent and use nsh-core's
/// native `image_size` directly.
#[derive(Clone)]
pub(crate) struct ImageSizeBridge(
    pub(crate) std::rc::Rc<dyn Fn(SharedString) -> crate::answer::Replied<(f64, f64)>>,
);

/// agentui's `ImageEditor`.
#[component(methods = ImageEditorMethods)]
pub fn ImageEditor(props: ImageEditorProps, cx: Scope<ImageEditorEvent>) -> impl IntoElement {
    let outcome = signal(None::<Result<(), SharedString>>);
    cx.methods(ImageEditorMethods { outcome });
    let labels = move || props.labels.get();
    let context_slot = use_context::<ViewerEditSlot>().and_then(|c| c.0.get_untracked());
    let context_docked = use_context::<ViewerEditDocked>().map(|c| c.0);
    let docked = move || props.edit_docked.get() || context_docked.is_some_and(|d| d.get());
    let tools_slot = move || {
        if props.viewer.get() {
            props.edit_slot.get().or(context_slot)
        } else {
            None
        }
    };
    let embedded = move || props.viewer.get() || tools_slot().is_some();
    let pad = move || if embedded() { 0.0 } else { PAD_OWN };

    // Its load: loading, failed, or ready at its size.
    let natural = signal(None::<ImageSize>);
    let failed = signal(false);
    let size_bridge = stored(use_context::<ImageSizeBridge>());
    let bridge_pending = stored(false);
    let bridged_load = stored(None::<(SharedString, ImageSize)>);
    effect(move || {
        let src = props.src.get();
        untracked(|| {
            natural.set(None);
            failed.set(false);
            bridge_pending.replace(false);
            bridged_load.replace(None);
            if let Some((w, h)) = super::image_comparison::inline_svg_size(&src) {
                natural.set(Some(ImageSize {
                    width: w,
                    height: h,
                }));
                return;
            }
            if src.is_empty() {
                failed.set(true);
                return;
            }
            // Its bytes in its address: read here, as a browser decodes
            // them; bytes that are no image fail, as `<img>` does.
            if src.starts_with("data:") {
                match nsh_core::image::decode_data_uri(&src)
                    .ok()
                    .and_then(|(_, bytes)| nsh_core::picker::image_size(&bytes))
                {
                    Some(size) => natural.set(Some(ImageSize {
                        width: f64::from(size.width.0),
                        height: f64::from(size.height.0),
                    })),
                    None => failed.set(true),
                }
                return;
            }
            if let Some(bridge) = size_bridge.get() {
                bridge_pending.replace(true);
                let replied = (bridge.0)(src.clone());
                spawn(async move {
                    let answer = replied.await;
                    if props.src.get_untracked() != src {
                        return;
                    }
                    bridge_pending.replace(false);
                    match answer {
                        Ok((w, h)) if w > 0.0 && h > 0.0 => {
                            natural.set(Some(ImageSize {
                                width: w,
                                height: h,
                            }));
                        }
                        _ => {
                            if let Some((from, size)) = bridged_load.replace(None)
                                && from == src
                                && natural.get_untracked().is_none()
                            {
                                natural.set(Some(size));
                            }
                        }
                    }
                });
                return;
            }
            let answer = image_size(src.to_string());
            spawn(async move {
                match answer.await {
                    Ok(size) if props.src.get_untracked() == src => natural.set(Some(ImageSize {
                        width: f64::from(size.width.0),
                        height: f64::from(size.height.0),
                    })),
                    // Not read (a host may read no files): the image's own
                    // load or error says.
                    _ => {}
                }
            });
        });
    });
    let loaded = move || natural.get().is_some();
    let size = computed(move || {
        natural
            .get()
            .or_else(|| match (props.width.get(), props.height.get()) {
                (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Some(ImageSize {
                    width: w,
                    height: h,
                }),
                _ => None,
            })
    });
    let view_size = signal(None::<ImageSize>);
    let room = signal(Size::<Points>::default());
    let ready = move || size.with(Option::is_some) && view_size.with(Option::is_some);
    let fit = computed(move || match (size.get(), view_size.get()) {
        (Some(s), Some(v)) => fit_in(s, v, pad()),
        _ => 1.0,
    });
    let own_zoom = signal(None::<f64>);
    let zoom = computed(move || {
        if props.zoom_controlled.get() {
            props.zoom.get()
        } else {
            own_zoom.get()
        }
    });
    let scale = computed(move || zoom.get().unwrap_or_else(|| fit.get()));
    let drawn = move || {
        size.get().map_or((0.0, 0.0), |s| {
            (s.width * scale.get(), s.height * scale.get())
        })
    };
    let origin = computed(move || match view_size.get() {
        Some(v) if size.with(Option::is_some) => {
            let (w, h) = drawn();
            (offset(v.width, w, pad()), offset(v.height, h, pad()))
        }
        _ => (0.0, 0.0),
    });
    let content = computed(move || match view_size.get() {
        Some(v) => {
            let (w, h) = drawn();
            (v.width.max(w + 2.0 * pad()), v.height.max(h + 2.0 * pad()))
        }
        None => (0.0, 0.0),
    });

    // The scrolls, where they are.
    let down = element_ref();
    let across = element_ref();
    let scrolled = stored((0.0f64, 0.0f64));
    let scroll_to = move |x: f64, y: f64| {
        let (x, y) = (x.max(0.0), y.max(0.0));
        scrolled.replace((x, y));
        across.scroll_to(point(px(x as f32), px(0.0)), false);
        down.scroll_to(point(px(0.0), px(y as f32)), false);
    };
    // The point under the pointer stays under it as the scale changes; the
    // middle, where the app changes it.
    let anchor = stored(None::<(f64, f64, f64)>);
    let set_zoom = move |next: Option<f64>| {
        own_zoom.set(next);
        cx.emit(ImageEditorEvent::ZoomChange(next));
    };
    let zoom_to = move |next: Option<f64>, pointer: Option<(f64, f64)>| {
        if !ready() {
            return;
        }
        let v = view_size.get_untracked().unwrap_or_default();
        let (x, y) = pointer.unwrap_or((v.width / 2.0, v.height / 2.0));
        anchor.replace(Some((x, y, scale.get_untracked())));
        set_zoom(next.map(clamp_scale));
    };
    let drawn_scale = stored(None::<f64>);
    effect(move || {
        let now = scale.get();
        let (Some(v), Some(s)) = (view_size.get(), size.get()) else {
            return;
        };
        untracked(|| {
            let before = drawn_scale.replace(Some(now));
            let pending = anchor.replace(None).or_else(|| match before {
                Some(b) if b != now && props.zoom_controlled.get() => {
                    Some((v.width / 2.0, v.height / 2.0, b))
                }
                _ => None,
            });
            let Some((px_, py_, from)) = pending else {
                return;
            };
            let pad = pad();
            let axis = |scroll: f64, pointer: f64, frame: f64, natural: f64| {
                let before = offset(frame, natural * from, pad);
                let on = (scroll + pointer - before) / from;
                (on * now + offset(frame, natural * now, pad) - pointer).max(0.0)
            };
            let (sx, sy) = scrolled.get();
            scroll_to(
                axis(sx, px_, v.width, s.width),
                axis(sy, py_, v.height, s.height),
            );
        });
    });
    effect(move || {
        if ready() {
            let (s, f) = (scale.get(), fit.get());
            untracked(|| cx.emit(ImageEditorEvent::ScaleChange { scale: s, fit: f }));
        }
    });

    // Marking.
    let marking = signal(false);
    let tool = signal(ImageMarkTool::Brush);
    let brush = signal(1usize);
    let edit = signal(Edit::default());
    let change = move |next: &dyn Fn(&Vec<ImageMark>) -> Option<Vec<ImageMark>>| {
        let now = edit.get_untracked();
        if let Some(value) = next(&now.marks) {
            let mut past = now.past;
            past.push(now.marks);
            edit.set(Edit { marks: value, past });
        }
    };
    let add_mark = move |mark: ImageMark| {
        change(&|m| {
            let mut v = m.clone();
            v.push(mark.clone());
            Some(v)
        })
    };
    let clear_marks = move || change(&|m| (!m.is_empty()).then(Vec::new));
    let undo = move || {
        let now = edit.get_untracked();
        if let Some(last) = now.past.last().cloned() {
            let mut past = now.past;
            past.pop();
            edit.set(Edit { marks: last, past });
        }
    };
    let drawing = signal(None::<ImageMark>);
    let hover = signal(None::<ImagePoint>);
    let start = stored(None::<ImagePoint>);
    let brush_size = move || BRUSHES[brush.get()] / scale.get();
    let exit_marking = move || {
        marking.set(false);
        edit.set(Edit::default());
        drawing.set(None);
        hover.set(None);
        start.replace(None);
    };

    // The app's action on the marks: busy while it runs, its problem said.
    let busy = signal(false);
    let problem = signal(SharedString::default());
    let send = move || {
        let Some(s) = size.get_untracked() else {
            return;
        };
        busy.set(true);
        problem.set(SharedString::default());
        outcome.set(None);
        let marks = edit.get_untracked().marks;
        let (reply, replied) = crate::answer::reply::<()>();
        cx.emit(ImageEditorEvent::Mark {
            marks,
            size: s,
            reply,
        });
        if !props.answers_by_methods.get_untracked() {
            spawn(async move {
                let answer = replied.await;
                outcome.set(Some(answer.map(|_| ())));
            });
        }
    };
    effect(move || {
        let Some(answer) = outcome.get() else { return };
        untracked(|| {
            outcome.set(None);
            match answer {
                Ok(()) => {
                    busy.set(false);
                    exit_marking();
                }
                Err(message) => {
                    problem.set(if message.is_empty() {
                        labels().send_failed
                    } else {
                        message
                    });
                    busy.set(false);
                }
            }
        });
    });

    // Where a content point is on the image.
    let on_image = move |x: f64, y: f64| {
        let (l, t) = origin.get_untracked();
        let s = scale.get_untracked();
        ImagePoint {
            x: (x - l) / s,
            y: (y - t) / s,
        }
    };
    let zooming_out = signal(false);
    let grabbing = signal(false);
    // A press that pans: where the scrolls were, and whether it moved.
    let drag = stored(None::<(f64, f64, bool)>);
    let phone = matches!(crate::platform::idiom(), Idiom::Phone);
    let desktop = crate::platform::is_desktop();

    // Its keys while the frame has the focus.
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions::default();
            let always = KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            };
            for key in ["mod+z", "ctrl+z"] {
                on_key_with(key, always, move |_| {
                    if marking.get_untracked() {
                        undo();
                    }
                });
            }
            on_key_with("[", keys, move |_| {
                if marking.get_untracked() {
                    brush.set(brush.get_untracked().saturating_sub(1));
                }
            });
            on_key_with("]", keys, move |_| {
                if marking.get_untracked() {
                    brush.set((brush.get_untracked() + 1).min(BRUSHES.len() - 1));
                }
            });
            on_key_with("escape", keys, move |_| {
                if marking.get_untracked() {
                    if edit.with_untracked(|e| e.marks.is_empty()) {
                        exit_marking();
                    } else {
                        clear_marks();
                    }
                } else if zoom.get_untracked().is_some() {
                    zoom_to(None, None);
                }
            });
            for key in ["plus", "shift+plus"] {
                on_key_with(key, keys, move |_| {
                    zoom_to(Some(zoom_in(scale.get_untracked())), None)
                });
            }
            for key in ["minus", "shift+minus"] {
                on_key_with(key, keys, move |_| {
                    zoom_to(Some(zoom_out(scale.get_untracked())), None)
                });
            }
            on_key_with("0", keys, move |_| zoom_to(None, None));
            on_key_with("1", keys, move |_| zoom_to(Some(1.0), None));
        });
    });

    // The marks' buttons by them, in the content, while they show.
    let actions_box = stored(None::<(f64, f64, f64, f64)>);
    // A click zooms in there (Alt: out): by the responder's release or the
    // press, whichever comes first (a press with no drag may be either).
    let clicked = stored(f64::NEG_INFINITY);
    let click = move |alt: bool, at: (f64, f64)| {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
        if now - clicked.replace(now) < 300.0 {
            return;
        }
        let s = scale.get_untracked();
        zoom_to(Some(if alt { zoom_out(s) } else { zoom_in(s) }), Some(at));
    };
    let frame_ref = element_ref();
    // Where the frame is on the page (touches' `page`), to place a finger
    // in it whatever view it landed on.
    let frame_page = stored((0.0f64, 0.0f64));
    let measure_frame = move || {
        let answer = frame_ref.measure();
        spawn(async move {
            if let Some(m) = answer.await {
                frame_page.replace((f64::from(m.page.x.0), f64::from(m.page.y.0)));
            }
        });
    };
    let in_frame = move |page: Point<Points>| {
        let (x, y) = frame_page.get();
        (f64::from(page.x.0) - x, f64::from(page.y.0) - y)
    };
    // Fingers, while not marking: a pinch zooms about its middle, a double
    // tap fits it or zooms in to 200% there. One finger scrolls it.
    let pinch = stored(None::<(f64, f64)>);
    let tap = stored(None::<(f64, f64, f64)>);
    let finger_down = stored(None::<(f64, f64, f64)>);
    // A finger on it, not the mouse (agentui's `pointerType === "touch"`):
    // it scrolls, and is no click to zoom nor a drag of the image.
    let finger = stored(false);
    let on_touch = move |t: &TouchEvent| {
        if t.phase == TouchPhase::Start {
            finger.replace(
                t.points
                    .iter()
                    .any(|p| p.pointer_type == PointerType::Touch),
            );
        }
        if marking.get_untracked() {
            return;
        }
        let all: Vec<(f64, f64, bool)> = t
            .points
            .iter()
            .map(|p| (f64::from(p.page.x.0), f64::from(p.page.y.0), p.changed))
            .collect();
        match t.phase {
            TouchPhase::Start => {
                if all.len() == 2 {
                    let d = (all[0].0 - all[1].0).hypot(all[0].1 - all[1].1).max(1.0);
                    pinch.replace(Some((d, scale.get_untracked())));
                    finger_down.replace(None);
                    tap.replace(None);
                } else if all.len() == 1 && pinch.get().is_none() {
                    finger_down.replace(Some((all[0].0, all[0].1, t.timestamp)));
                } else {
                    finger_down.replace(None);
                }
            }
            TouchPhase::Move => {
                let Some((d0, s0)) = pinch.get() else { return };
                if all.len() < 2 {
                    return;
                }
                let d = (all[0].0 - all[1].0).hypot(all[0].1 - all[1].1);
                let (ax, ay) = in_frame(t.points[0].page);
                let (bx, by) = in_frame(t.points[1].page);
                zoom_to(Some(s0 * d / d0), Some(((ax + bx) / 2.0, (ay + by) / 2.0)));
            }
            TouchPhase::End => {
                let left = all.iter().filter(|p| !p.2).count();
                if pinch.get().is_some() {
                    if left < 2 {
                        pinch.replace(None);
                    }
                    return;
                }
                let Some(f) = t.points.iter().find(|p| p.changed) else {
                    return;
                };
                let Some((x0, y0, t0)) = finger_down.replace(None) else {
                    return;
                };
                if left > 0 {
                    return;
                }
                let (fx, fy) = (f64::from(f.page.x.0), f64::from(f.page.y.0));
                if (fx - x0).hypot(fy - y0) >= 10.0 || t.timestamp - t0 >= 300.0 {
                    return;
                }
                let again = tap.get().is_some_and(|(tx, ty, tt)| {
                    t.timestamp - tt < 300.0 && (fx - tx).hypot(fy - ty) < 30.0
                });
                tap.replace((!again).then_some((fx, fy, t.timestamp)));
                if again {
                    let at = in_frame(f.page);
                    let next = if zoom.get_untracked().is_none() {
                        Some(2.0)
                    } else {
                        None
                    };
                    zoom_to(next, Some(at));
                }
            }
            TouchPhase::Cancel => {
                pinch.replace(None);
                finger_down.replace(None);
            }
        }
    };

    let ink = || "#171717";
    let shown_marks = move || {
        if marking.get() {
            let mut m = edit.with(|e| e.marks.clone());
            let drawing_at = drawing.with(|d| d.as_ref().map(|_| m.len()));
            if let Some(d) = drawing.get() {
                m.push(d);
            }
            (m, drawing_at)
        } else {
            (props.marks.get().unwrap_or_default(), None)
        }
    };
    let sketch = computed(move || {
        let s = size.get()?;
        let (marks, drawing_at) = shown_marks();
        let cursor = (marking.get() && tool.get() == ImageMarkTool::Brush)
            .then(|| hover.get().map(|p| (p, brush_size())))
            .flatten();
        if marks.is_empty() && cursor.is_none() {
            return None;
        }
        Some(SharedString::from(sketch_markup(
            &marks,
            drawing_at,
            cursor,
            s,
            scale.get(),
            ink(),
        )))
    });

    // The mark button, a toggle with its tooltip.
    let mark_toggle = move || {
        toggle()
            .size(ToggleSize::Sm)
            .accessibility_label(move || Some(labels().mark))
            .pressed(move || Some(marking.get()))
            .on_pressed_change(move |pressed: &bool| {
                if *pressed {
                    marking.set(true);
                } else {
                    exit_marking();
                }
            })
            .tooltip(tooltip().child(text(move || labels().mark_hint)))
            .map(|t| {
                if props.viewer.get_untracked() {
                    t
                } else {
                    t.style_with(|s| s.w_7().px_0())
                }
            })
            // Wrap the placed slot in a plain view so `Toggle`'s `join_nested`
            // treats it as a child rather than routing the slot holder to a
            // slot on `Toggle` (`nsh-core/src/core/components.rs:4727`), and
            // keeps `Toggle`'s `children_each` child list stable when `markIcon`
            // appears or disappears.
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .child(crate::node::place(
                        props.mark_icon,
                        props.slot_nodes,
                        "markIcon",
                    ))
                    .child(when(
                        move || !crate::node::given(props.mark_icon, props.slot_nodes, "markIcon"),
                        move || icon(IconName::AiImageEdit, 16.0),
                    )),
            )
            .child(when(
                move || props.viewer.get(),
                move || viewer_edit_label().child(text(move || labels().mark)),
            ))
    };
    let touch = if crate::platform::is_desktop() {
        0.0
    } else {
        8.0
    };
    let icon_button = move |label: Rc<dyn Fn() -> SharedString>, name: IconName| {
        let tip = label.clone();
        button()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .hit_slop(touch)
            .accessibility_label(move || Some(label()))
            .tooltip(tooltip().child(text(move || tip())))
            .child(icon(name, 16.0))
    };
    let mark_actions = move |inline: bool| {
        let clear = icon_button(Rc::new(move || labels().clear), IconName::Cancel01)
            .test_id("image-editor-clear")
            .rounded_full()
            .disabled(move || {
                busy.get()
                    || (inline
                        && (edit.with(|e| e.marks.is_empty()) || drawing.with(Option::is_some)))
            })
            .on_press(clear_marks);
        let send_button = button()
            .size(ButtonSize::Sm)
            .hit_slop(touch)
            .rounded_full()
            .disabled(move || {
                busy.get()
                    || (inline
                        && (edit.with(|e| e.marks.is_empty()) || drawing.with(Option::is_some)))
            })
            .on_press(send)
            .child(when(move || busy.get(), spinner))
            .child(text(move || {
                if busy.get() {
                    labels().sending
                } else {
                    labels().send
                }
            }));
        let problem_text = when(
            move || !problem.with(|p| p.is_empty()),
            move || {
                text(move || problem.get())
                    .role(AccessibilityRole::Alert)
                    .number_of_lines(3)
                    .max_w(px(224.0))
                    .my_1()
                    .pr_2()
                    .style_with(|s| {
                        s.text_size(px(number::text_sm()))
                            .line_height(LineHeight::Points(px(20.0)))
                            .text_color(color::destructive())
                    })
            },
        );
        let row = view()
            .test_id("image-editor-mark-actions")
            .flex_row()
            .items_center();
        if inline {
            row.gap_0p5()
                .child(clear)
                .child(send_button)
                .child(problem_text)
                .into_element()
        } else {
            row.gap_1()
                .p_1()
                .rounded(px(number::radius_2xl()))
                .style_with(move |s| {
                    let s = s
                        .bg(color::popover())
                        .text_color(color::popover_foreground())
                        .shadow(crate::theme::shadow::FLOAT.layers());
                    if problem.with(|p| p.is_empty()) {
                        s.rounded_full()
                    } else {
                        s
                    }
                })
                .child(send_button)
                .child(clear)
                .child(problem_text)
                .into_element()
        }
    };
    let mark_tools = move || {
        view()
            .role(AccessibilityRole::Group)
            .label(move || labels().tools)
            .flex_row()
            .items_center()
            .gap_0p5()
            .child(when(docked, mark_toggle))
            .child(when(
                move || marking.get(),
                move || {
                    let item = move |value: ImageMarkTool, name: IconName| {
                        let label = move || match value {
                            ImageMarkTool::Brush => labels().brush,
                            ImageMarkTool::Lasso => labels().lasso,
                            ImageMarkTool::Rect => labels().rect,
                        };
                        toggle_group_item()
                            .value(match value {
                                ImageMarkTool::Brush => "brush",
                                ImageMarkTool::Lasso => "lasso",
                                ImageMarkTool::Rect => "rect",
                            })
                            .accessibility_label(move || Some(label()))
                            .tooltip(tooltip().child(text(label)))
                            .style_with(|s| s.w_7().px_0())
                            .child(icon(name, 16.0))
                    };
                    [
                        toggle_group()
                            .value(move || {
                                Some(vec![SharedString::from(match tool.get() {
                                    ImageMarkTool::Brush => "brush",
                                    ImageMarkTool::Lasso => "lasso",
                                    ImageMarkTool::Rect => "rect",
                                })])
                            })
                            .on_value_change(move |v: &Vec<SharedString>| {
                                match v.first().map(SharedString::as_str) {
                                    Some("brush") => tool.set(ImageMarkTool::Brush),
                                    Some("lasso") => tool.set(ImageMarkTool::Lasso),
                                    Some("rect") => tool.set(ImageMarkTool::Rect),
                                    _ => {}
                                }
                            })
                            .size(Some(ToggleSize::Sm))
                            .spacing(0.5)
                            .child(item(ImageMarkTool::Brush, IconName::PaintBrush01))
                            .child(item(ImageMarkTool::Lasso, IconName::LassoTool01))
                            .child(item(ImageMarkTool::Rect, IconName::Square))
                            .into_element(),
                        icon_button(Rc::new(move || labels().undo), IconName::Undo02)
                            .disabled(move || edit.with(|e| e.past.is_empty()))
                            .on_press(undo)
                            .into_element(),
                        when(docked, move || mark_actions(true)).into_element(),
                    ]
                },
            ))
            .child(when(move || !docked(), mark_toggle))
    };
    let has_tools = move || props.has_mark.get() && loaded();
    // In a viewer, its tools in the viewer's bar of edits (agentui's portal).
    effect(move || {
        let Some(target) = tools_slot() else { return };
        if has_tools() {
            untracked(|| target.fill(Node::new(mark_tools)));
        }
    });

    // Zoomed to 300% and more, a raster image's pixels as blocks: its
    // bytes enlarged once per source without smoothing (crate::viewers::
    // raster). Supports `data:` URIs synchronously, local file paths, and
    // remote `http(s)://` / `asset:/` addresses fetched asynchronously via
    // `nsh_core::prelude::fetch`.
    let pixelated = computed(move || scale.get() >= PIXELATED);
    let blocks = signal(None::<(SharedString, Option<ImageSrc>)>);
    let fetching_blocks = stored(None::<SharedString>);
    effect(move || {
        if !pixelated.get() {
            return;
        }
        let src = props.src.get();
        if src.is_empty() {
            return;
        }
        let already = blocks.with_untracked(|b| b.as_ref().is_some_and(|(of, _)| *of == src));
        if already {
            return;
        }
        if src.starts_with("data:") {
            let made = nsh_core::image::decode_data_uri(&src)
                .ok()
                .and_then(|(_, bytes)| crate::viewers::raster::pixelated(&bytes, 8));
            blocks.set(Some((src, made)));
            return;
        }
        if src.starts_with("http://") || src.starts_with("https://") || src.starts_with("asset:/") {
            let inflight = fetching_blocks.with(|f| f.as_ref() == Some(&src));
            if inflight {
                return;
            }
            fetching_blocks.replace(Some(src.clone()));
            let url = src.clone();
            spawn(async move {
                let made = match fetch(url.as_str()).await {
                    Ok(resp) if resp.ok() => crate::viewers::raster::pixelated(&resp.body, 8),
                    _ => None,
                };
                if props.src.with_untracked(|cur| *cur == url) {
                    blocks.set(Some((url, made)));
                }
            });
            return;
        }
        let path = src.strip_prefix("file://").unwrap_or(&src);
        let made = std::fs::read(path)
            .ok()
            .and_then(|bytes| crate::viewers::raster::pixelated(&bytes, 8));
        blocks.set(Some((src, made)));
    });
    let enlarged = move || -> Option<ImageSrc> {
        let src = props.src.get();
        blocks.with(|b| {
            b.as_ref()
                .filter(|(of, _)| *of == src)
                .and_then(|(_, made)| made.clone())
        })
    };
    let stage = move || {
        let (l, t) = (move || origin.get().0, move || origin.get().1);
        let sized = move |s: StyleRefinement| {
            let (w, h) = drawn();
            s.left(px(l() as f32))
                .top(px(t() as f32))
                .w(px(w as f32))
                .h(px(h as f32))
        };
        // Port-only ids by layer: the placeholder's first, as the TSX library's.
        let stand_in_id = move |thumbnail: bool| {
            let at = usize::from(thumbnail && props.placeholder.with(Option::is_some));
            format!("image-editor-stand-in:{at}")
        };
        let stand_in = move |of: Prop<Option<SharedString>>, thumbnail: bool| {
            when(
                move || !loaded() && ready() && of.with(Option::is_some),
                move || {
                    image(move || ImageSrc::from(of.get().unwrap_or_default()))
                        .test_id(&stand_in_id(thumbnail))
                        .accessible(false)
                        .object_fit(ResizeMode::Cover)
                        .absolute()
                        .pointer_events(PointerEvents::None)
                        .style_with(sized)
                },
            )
        };
        let surface = view()
            .test_id("image-editor-content")
            .absolute()
            .inset_0()
            .child(when(
                move || {
                    !loaded()
                        && !(ready()
                            && (props.thumbnail.with(Option::is_some)
                                || props.placeholder.with(Option::is_some)))
                },
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .style_with(|s| s.text_color(color::muted_foreground()))
                        .child(spinner())
                },
            ))
            .child(stand_in(props.placeholder, false))
            .child(stand_in(props.thumbnail, true))
            .child(
                image(move || {
                    if pixelated.get()
                        && let Some(blocks) = enlarged()
                    {
                        return blocks;
                    }
                    ImageSrc::from(props.src.get())
                })
                .test_id("image-editor-image")
                .label(move || props.alt.get())
                .absolute()
                .object_fit(ResizeMode::Contain)
                .pointer_events(PointerEvents::None)
                .style_with(move |s| {
                    let s = if ready() { sized(s) } else { s.opacity(0.0) };
                    if !embedded() && props.checkered.get() {
                        s.bg(color::background())
                    } else {
                        s
                    }
                })
                .on_load(move |sz: &Size<DevicePixels>| {
                    if sz.width.0 > 0 && sz.height.0 > 0 && natural.get_untracked().is_none() {
                        let size = ImageSize {
                            width: f64::from(sz.width.0),
                            height: f64::from(sz.height.0),
                        };
                        if bridge_pending.get() {
                            bridged_load.replace(Some((props.src.get_untracked(), size)));
                        } else {
                            natural.set(Some(size));
                        }
                    }
                })
                .on_error(move |_: &str| failed.set(true)),
            )
            .child(when(
                move || loaded() && props.highlight.with(Option::is_some) && !marking.get(),
                move || highlight(props.highlight, sized),
            ))
            .child(dynamic(move || match sketch.get() {
                Some(markup) => svg(ImageSrc::svg_markup(&markup))
                    .test_id("image-editor-marks")
                    .accessible(false)
                    .absolute()
                    .pointer_events(PointerEvents::None)
                    .style_with(sized)
                    .into_element(),
                None => view().hidden().into_element(),
            }));
        // The marks' action, by them: below, or above where there is no room.
        let float_actions = when(
            move || {
                ready()
                    && marking.get()
                    && props.has_mark.get()
                    && !docked()
                    && !edit.with(|e| e.marks.is_empty())
                    && drawing.with(Option::is_none)
            },
            move || {
                cleanup(move || {
                    actions_box.replace(None);
                });
                view()
                    .absolute()
                    .style_with(move |s| {
                        let Some(sz) = size.get() else { return s };
                        let b = edit.with(|e| mark_bounds(&e.marks, sz));
                        let (bx, by, _, bh) = b.rect_of();
                        let sc = scale.get();
                        let (l, t) = origin.get();
                        let top = t + by * sc;
                        let below = top + bh * sc + 6.0;
                        let height = content.get().1;
                        let s = s.left(px((l + bx * sc) as f32));
                        if below + 36.0 > height {
                            s.bottom(px((height - 36f64.max(top - 6.0)) as f32))
                        } else {
                            s.top(px(below as f32))
                        }
                    })
                    .on_layout(move |b: &Bounds<Points>| {
                        actions_box.replace(Some((
                            f64::from(b.origin.x.0),
                            f64::from(b.origin.y.0),
                            f64::from(b.size.width.0),
                            f64::from(b.size.height.0),
                        )));
                    })
                    .child(mark_actions(false))
            },
        );
        view()
            .test_id("image-editor-frame")
            .element_ref(&frame_ref)
            .relative()
            .min_h(px(128.0))
            .flex_1()
            .overflow_hidden()
            .role(AccessibilityRole::Group)
            .label(move || props.alt.get())
            .accessibility_description(move || labels().zoom_hint)
            .focusable(true)
            .outline_none()
            .focus_visible(crate::style::focus_ring_only)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_press(move |e: &PressEvent| {
                frame_ref.focus();
                // A finger's tap on a touch screen scrolls, no click (a
                // desktop's touches are its mouse's).
                if marking.get_untracked()
                    || (finger.get() && !desktop)
                    || e.modifiers.ctrl
                    || e.modifiers.cmd
                    || grabbing.get_untracked()
                {
                    return;
                }
                click(
                    e.modifiers.alt,
                    (f64::from(e.position.x.0), f64::from(e.position.y.0)),
                );
            })
            .on_touch(on_touch)
            .on_mouse_move(move |e: &MouseEvent| {
                zooming_out.set(e.modifiers.alt);
                if marking.get_untracked() {
                    // Its position in the frame, the scrolls' offsets in.
                    let (sx, sy) = scrolled.get();
                    hover.set(Some(on_image(
                        f64::from(e.position.x.0) + sx,
                        f64::from(e.position.y.0) + sy,
                    )));
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| hover.set(None))
            .claim_touches(TouchClaim::on_start().ask(move |req: &ClaimRequest| {
                // Not on the marks' buttons (agentui's
                // `closest("[data-slot=image-editor-mark-actions]")`).
                let (fx, fy) = in_frame(req.event.page);
                let (sx, sy) = scrolled.get();
                let (x, y) = (fx + sx, fy + sy);
                if actions_box
                    .get()
                    .is_some_and(|(l, t, w, h)| x >= l && x <= l + w && y >= t && y <= t + h)
                {
                    return;
                }
                // A finger scrolls it while not marking (agentui's touch
                // pointers leave it to the page).
                if marking.get_untracked() || !(phone || finger.get()) {
                    req.claim();
                }
            }))
            .on_responder_grant(move |e: &ResponderEvent| {
                frame_ref.focus();
                measure_frame();
                let (fx, fy) = in_frame(e.page);
                let (sx0, sy0) = scrolled.get();
                let (x, y) = (fx + sx0, fy + sy0);
                if marking.get_untracked() {
                    let Some(s) = size.get_untracked() else {
                        return;
                    };
                    let p = on_image(x, y);
                    start.replace(Some(p));
                    drawing.set(Some(match tool.get_untracked() {
                        ImageMarkTool::Rect => rect_between(p, p, s),
                        ImageMarkTool::Lasso => ImageMark::lasso(vec![p]),
                        ImageMarkTool::Brush => ImageMark::brush(vec![p], untracked(brush_size)),
                    }));
                    return;
                }
                if e.modifiers.ctrl || e.modifiers.cmd {
                    drag.replace(None);
                    return;
                }
                let (sx, sy) = scrolled.get();
                drag.replace(Some((sx, sy, false)));
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let (dx, dy) = (
                    f64::from(e.gesture.delta.x.0),
                    f64::from(e.gesture.delta.y.0),
                );
                if marking.get_untracked() {
                    let (Some(from), Some(s)) = (start.get(), size.get_untracked()) else {
                        return;
                    };
                    let (ox, oy) = (
                        f64::from(e.gesture.origin.x.0),
                        f64::from(e.gesture.origin.y.0),
                    );
                    let _ = (ox, oy);
                    // The finger's point now: where it went down, moved.
                    let sc = scale.get_untracked();
                    let p = ImagePoint {
                        x: from.x + dx / sc,
                        y: from.y + dy / sc,
                    };
                    hover.set(Some(p));
                    let Some(mark) = drawing.get_untracked() else {
                        return;
                    };
                    if mark.kind == ImageMarkTool::Rect {
                        drawing.set(Some(rect_between(from, p, s)));
                        return;
                    }
                    let last = mark.points().last().copied().unwrap_or(from);
                    if (p.x - last.x).hypot(p.y - last.y) * sc < STEP {
                        return;
                    }
                    let mut next = mark;
                    if let Some(points) = next.points.as_mut() {
                        points.push(p);
                    }
                    drawing.set(Some(next));
                    return;
                }
                let Some((sx, sy, moved)) = drag.get() else {
                    return;
                };
                if !moved && dx.hypot(dy) < SLOP {
                    return;
                }
                if !moved {
                    grabbing.set(true);
                }
                drag.replace(Some((sx, sy, true)));
                scroll_to(sx - dx, sy - dy);
            })
            .on_responder_release(move |e: &ResponderEvent| {
                if marking.get_untracked() {
                    if start.replace(None).is_none() {
                        return;
                    }
                    if let Some(mark) = drawing.get_untracked()
                        && large(&mark, scale.get_untracked())
                    {
                        add_mark(mark);
                    }
                    drawing.set(None);
                    return;
                }
                let current = drag.replace(None);
                grabbing.set(false);
                let Some((sx, sy, moved)) = current else {
                    return;
                };
                if moved || finger.get() {
                    return;
                }
                let _ = (sx, sy);
                click(e.modifiers.alt, in_frame(e.page));
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                drag.replace(None);
                start.replace(None);
                drawing.set(None);
                grabbing.set(false);
            })
            .style_with(move |s| {
                s.cursor({
                    if marking.get() {
                        if tool.get() == ImageMarkTool::Brush {
                            Cursor::None
                        } else {
                            Cursor::Crosshair
                        }
                    } else if grabbing.get() {
                        Cursor::Grabbing
                    } else if !(if zooming_out.get() {
                        scale.get() > min_scale()
                    } else {
                        scale.get() < max_scale()
                    }) {
                        Cursor::Default
                    } else if zooming_out.get() {
                        Cursor::ZoomOut
                    } else {
                        Cursor::ZoomIn
                    }
                })
            })
            .on_layout(move |b: &Bounds<Points>| {
                room.set(b.size);
                measure_frame();
                let next = ImageSize {
                    width: f64::from(b.size.width.0),
                    height: f64::from(b.size.height.0),
                };
                if view_size.get_untracked() != Some(next) {
                    view_size.set(Some(next));
                }
            })
            // Ctrl or Alt with the wheel (a pinch on a trackpad) zooms there.
            .on_wheel(move |e: &WheelEvent| {
                if !e.modifiers.ctrl && !e.modifiers.alt {
                    return;
                }
                let (dy, lines) = match e.delta {
                    WheelDelta::Points(p) => (f64::from(p.y.0), false),
                    WheelDelta::Lines(p) => (f64::from(p.y), true),
                };
                if dy == 0.0 {
                    return;
                }
                let at = (f64::from(e.position.x.0), f64::from(e.position.y.0));
                zoom_to(
                    Some(scale.get_untracked() * wheel_factor(dy, lines)),
                    Some(at),
                );
            })
            .on_pinch(move |e: &PinchEvent| {
                if marking.get_untracked() {
                    return;
                }
                zoom_to(
                    Some(scale.get_untracked() * (1.0 + f64::from(e.delta.0))),
                    None,
                );
            })
            .style_with(move |s| {
                if embedded() && props.checkered.get() {
                    s.bg(color::background())
                } else {
                    s
                }
            })
            .child(when(
                move || embedded() && props.checkered.get(),
                move || super::media_viewer::checkerboard(room),
            ))
            .child(
                scroll()
                    .element_ref(&down)
                    .absolute()
                    .inset_0()
                    .on_scroll(move |e: &ScrollEvent| {
                        scrolled.with(|o| o.1 = f64::from(e.offset.y.0))
                    })
                    .child(
                        scroll()
                            .horizontal()
                            .element_ref(&across)
                            .on_scroll(move |e: &ScrollEvent| {
                                scrolled.with(|o| o.0 = f64::from(e.offset.x.0))
                            })
                            .child(
                                view()
                                    .relative()
                                    .style_with(move |s| {
                                        let (w, h) = content.get();
                                        s.w(px(w as f32)).h(px(h as f32))
                                    })
                                    .child(surface)
                                    .child(float_actions),
                            ),
                    ),
            )
    };

    // Its own bar under the image (not in a viewer).
    let toolbar_width = signal(f64::INFINITY);
    let narrow_marking = move || marking.get() && toolbar_width.get() < 384.0;
    let percent = move || format!("{}%", (scale.get() * 100.0).round());
    let zoom_label = move || {
        let fitted = zoom.get().is_none() && fit.get() < 1.0;
        let p = percent();
        let template = if fitted {
            props.zoom_fit_template.get()
        } else {
            props.zoom_template.get()
        };
        match template {
            Some(t) => SharedString::from(t.replace('\u{1}', &p)),
            None => (labels().zoom)(&p, fitted),
        }
    };
    let toolbar = move || {
        view()
            .flex_row()
            .flex_shrink_0()
            .justify_center()
            .px_3()
            .py_2()
            .on_layout(move |b: &Bounds<Points>| toolbar_width.set(f64::from(b.size.width.0)))
            .child(
                view()
                    .role(AccessibilityRole::Group)
                    .label(move || labels().toolbar)
                    .test_id("image-editor-toolbar")
                    .flex_row()
                    .flex_wrap()
                    .max_w(relative(1.0))
                    .items_center()
                    .justify_center()
                    .gap_x(px(8.0))
                    .gap_y(px(4.0))
                    .rounded(px(number::radius_xl()))
                    .p_1()
                    .style_with(|s| {
                        s.bg(color::popover())
                            .text_color(color::popover_foreground())
                            .shadow(crate::theme::shadow::FLOAT.layers())
                    })
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_0p5()
                            .child(when(
                                move || !narrow_marking(),
                                move || {
                                    icon_button(
                                        Rc::new(move || labels().zoom_out),
                                        IconName::ZoomOutArea,
                                    )
                                    .disabled(move || scale.get() <= min_scale())
                                    .on_press(move || {
                                        zoom_to(Some(zoom_out(scale.get_untracked())), None)
                                    })
                                },
                            ))
                            .child(
                                button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .hit_slop(touch)
                                    .min_w(px(64.0))
                                    .accessibility_label(move || {
                                        Some(if zoom.get().is_none() {
                                            labels().actual_size
                                        } else {
                                            labels().fit
                                        })
                                    })
                                    .tooltip(tooltip().child(text(move || {
                                        if zoom.get().is_none() {
                                            labels().actual_size
                                        } else {
                                            labels().fit
                                        }
                                    })))
                                    .disabled(move || zoom.get().is_none() && fit.get() >= 1.0)
                                    .on_press(move || {
                                        zoom_to(
                                            if zoom.get_untracked().is_none() {
                                                Some(1.0)
                                            } else {
                                                None
                                            },
                                            None,
                                        )
                                    })
                                    .child(text(zoom_label).style_with(|s| s.tabular_nums())),
                            )
                            .child(when(
                                move || !narrow_marking(),
                                move || {
                                    icon_button(
                                        Rc::new(move || labels().zoom_in),
                                        IconName::ZoomInArea,
                                    )
                                    .disabled(move || scale.get() >= max_scale())
                                    .on_press(move || {
                                        zoom_to(Some(zoom_in(scale.get_untracked())), None)
                                    })
                                },
                            )),
                    )
                    .child(when(
                        move || props.actions.with(Option::is_some),
                        move || {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_0p5()
                                .child(props.actions.place(|e| e))
                        },
                    ))
                    .child(when(has_tools, mark_tools)),
            )
    };
    // In a viewer with no bar of edits: its tools in a floating bar under it.
    let floating = move || {
        view()
            .flex_row()
            .flex_shrink_0()
            .justify_center()
            .px_3()
            .py_2()
            .child(
                view()
                    .max_w(relative(1.0))
                    .rounded(px(number::radius_xl()))
                    .p_1()
                    .style_with(|s| {
                        s.bg(color::popover())
                            .text_color(color::popover_foreground())
                            .shadow(crate::theme::shadow::FLOAT.layers())
                    })
                    .child(mark_tools()),
            )
    };

    let failed_view = move || {
        empty()
            .test_id("image-editor")
            .h_full()
            .min_h(px(128.0))
            .rounded(px(0.0))
            .child(
                empty_header()
                    .child(
                        empty_media()
                            .variant(crate::ui::empty::EmptyMediaVariant::Icon)
                            .child(icon(IconName::ImageNotFound01, 16.0)),
                    )
                    .child(empty_title().child(text(move || labels().failed)))
                    .child(empty_description().child(text(move || props.alt.get()))),
            )
            .child(when(
                move || props.actions.with(Option::is_some),
                move || {
                    empty_content().child(
                        view()
                            .role(AccessibilityRole::Group)
                            .label(move || labels().toolbar)
                            .test_id("image-editor-toolbar")
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_1()
                            .child(props.actions.place(|e| e)),
                    )
                },
            ))
    };

    dynamic(move || {
        if failed.get() {
            return failed_view().into_element();
        }
        view()
            .test_id("image-editor")
            .flex_col()
            .h_full()
            .min_h_0()
            .child(stage())
            .child(when(
                move || ready() && embedded() && tools_slot().is_none() && has_tools(),
                floating,
            ))
            .child(when(move || ready() && !embedded(), toolbar))
            .into_element()
    })
}

/// agentui's `Highlight`: what changed, as the image opens: the rest (the
/// mask's opaque pixels, drawn in the page's colour at 70%) dims, then
/// clears over two seconds.
fn highlight(
    mask: Prop<Option<SharedString>>,
    sized: impl Fn(StyleRefinement) -> StyleRefinement + Copy + 'static,
) -> impl IntoElement {
    let gone = signal(false);
    effect(move || {
        mask.get();
        untracked(|| {
            gone.set(false);
            let reduced = reduce_motion();
            let hold = if reduced { 1980 } else { 800 };
            let t = set_timeout(std::time::Duration::from_millis(hold), move || {
                gone.set(true)
            });
            cleanup(move || t.cancel());
        });
    });
    image(move || ImageSrc::from(mask.get().unwrap_or_default()))
        .test_id("image-editor-highlight")
        .accessible(false)
        .absolute()
        .object_fit(ResizeMode::Stretch)
        .pointer_events(PointerEvents::None)
        .tint_color(color::background())
        .rounded(px(number::radius_md()))
        .style_with(sized)
        .style_with(move |s| {
            let reduced = reduce_motion();
            s.opacity(if gone.get() { 0.0 } else { 0.7 })
                .transition()
                .duration(if reduced { 20.0 } else { 1200.0 })
        })
}

/// Options passed from JS to `ImageEditor.markImages`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct JsMarkImagesOptions {
    /// Longest side of the annotated image, in pixels (default 2048).
    pub edge: Option<u32>,
    /// Overlay opacity of the marks in `[0, 1]` (default 0.45).
    pub tint: Option<f64>,
    /// CSS color for the marks (default `"red"`).
    pub color: Option<SharedString>,
}

/// PNG data URIs returned by `ImageEditor.markImages`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct JsMarkedImages {
    /// Annotated image as a `data:image/png;base64,...` URI.
    pub annotated: SharedString,
    /// Edit mask as a `data:image/png;base64,...` URI.
    pub mask: SharedString,
    /// Source image width in pixels.
    pub width: u32,
    /// Source image height in pixels.
    pub height: u32,
}

#[module]
impl ImageEditor {
    /// Renders annotated and mask PNGs from a `data:` URI image and `marks`
    /// using Rust's rasterizer (`crate::viewers::raster::mark_images`).
    pub fn mark_images(
        source: String,
        marks: Vec<ImageMark>,
        options: Option<JsMarkImagesOptions>,
    ) -> Result<JsMarkedImages, String> {
        let (_, bytes) = nsh_core::image::decode_data_uri(&source)
            .map_err(|e| format!("Invalid image data URI: {e}"))?;
        let mut opts = crate::viewers::raster::MarkImagesOptions::default();
        if let Some(o) = options {
            if let Some(edge) = o.edge {
                opts.edge = edge.max(1);
            }
            if let Some(tint) = o.tint {
                opts.tint = tint as f32;
            }
            if let Some(color) = o.color
                && !color.is_empty()
            {
                opts.color = color.to_string();
            }
        }
        let made = crate::viewers::raster::mark_images(&bytes, &marks, &opts)
            .map_err(|e| e.to_string())?;
        Ok(JsMarkedImages {
            annotated: SharedString::from(crate::viewers::raster::data_uri(
                "image/png",
                &made.annotated,
            )),
            mask: SharedString::from(crate::viewers::raster::data_uri("image/png", &made.mask)),
            width: made.width,
            height: made.height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_rects_fit_and_slips() {
        // agentui's own test: a brush's radius in, clamped to the image.
        let size = ImageSize {
            width: 400.0,
            height: 200.0,
        };
        let b = mark_bounds(
            &[
                ImageMark::rect(20.0, 20.0, 60.0, 40.0),
                ImageMark::brush(vec![ImagePoint { x: 300.0, y: 150.0 }], 20.0),
            ],
            size,
        );
        assert_eq!(b.rect_of(), (20.0, 20.0, 290.0, 140.0));
        // None: agentui's infinities clamp to the whole image.
        assert_eq!(mark_bounds(&[], size).rect_of(), (0.0, 0.0, 400.0, 200.0));
        let r = rect_between(
            ImagePoint { x: 30.4, y: -5.0 },
            ImagePoint { x: 10.5, y: 500.0 },
            size,
        );
        assert_eq!(r.rect_of(), (11.0, 0.0, 19.0, 200.0));
        let frame = ImageSize {
            width: 824.0,
            height: 474.0,
        };
        let image = ImageSize {
            width: 1600.0,
            height: 900.0,
        };
        assert_eq!(fit_in(image, frame, 12.0), 0.5);
        assert_eq!(
            fit_in(
                ImageSize {
                    width: 10.0,
                    height: 10.0
                },
                frame,
                12.0
            ),
            1.0
        );
        assert!(!large(&ImageMark::rect(0.0, 0.0, 80.0, 1.0), 1.0));
        assert!(large(&ImageMark::rect(0.0, 0.0, 6.0, 6.0), 1.0));
        assert!(!large(
            &ImageMark::lasso(vec![ImagePoint::default(); 2]),
            1.0
        ));
        assert!((wheel_factor(100.0, false) - (-0.12f64).exp()).abs() < 1e-12);
        let l = ImageEditorLabels::default();
        assert_eq!((l.zoom)("50%", true), "Fit · 50%");
        assert_eq!((l.zoom)("100%", false), "100%");
        let m = sketch_markup(
            &[ImageMark::rect(1.0, 2.0, 3.0, 4.0)],
            None,
            None,
            size,
            2.0,
            "#171717",
        );
        assert!(m.contains("<rect x=\"1\" y=\"2\" width=\"3\" height=\"4\" stroke=\"none\"/>"));
        assert!(m.contains("stroke-width=\"0.75\""));
    }
}
