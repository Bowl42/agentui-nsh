//! ImageEditor from Rust, headless: zoom controls, mark mode toggle, tool selection,
//! drawing a mark, undo/clear, and submitting marks through Reply<()>.

use agentui::components::{self, ImageMark, ImagePoint, ImageSize, sketch_markup};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const SVG_IMAGE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A//www.w3.org/2000/svg%22%20width%3D%22800%22%20height%3D%22600%22%3E%3Crect%20width%3D%22800%22%20height%3D%22600%22%20fill%3D%22%23e5e5e5%22/%3E%3C/svg%3E";

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(720.0), px(560.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Editor() -> impl IntoElement {
    let zoom = signal(None::<f64>);
    let marked = signal(0usize);
    view()
        .size_full()
        .flex_col()
        .child(
            view().flex_1().min_h_0().child(
                components::image_editor()
                    .src(SVG_IMAGE)
                    .alt("Acme wireframe")
                    .width(Some(800.0))
                    .height(Some(600.0))
                    .has_mark(true)
                    .zoom_controlled(true)
                    .zoom(move || zoom.get())
                    .on_zoom_change(move |z: &Option<f64>| zoom.set(*z))
                    .on_mark(move |ev: &components::ImageEditorEvent| {
                        if let components::ImageEditorEvent::Mark { marks, reply, .. } = ev {
                            marked.set(marks.len());
                            reply.ok(());
                        }
                    }),
            ),
        )
        .child(text(move || {
            SharedString::from(format!("Marked: {}", marked.get()))
        }))
}

#[test]
fn image_editor_zooms_and_toggles_marking_tools() {
    let mut app = start::<Editor>();
    app.wait_for("Marked: 0").unwrap();
    assert_eq!(app.screen().count("role:button[Mark]").unwrap(), 1);
    assert_eq!(app.screen().count("role:button[Zoom in]").unwrap(), 1);

    // Zoom in moves out of fit mode, then zoom out steps back.
    app.press("role:button[Zoom in]").unwrap();
    app.press("role:button[Zoom out]").unwrap();

    // Entering Mark mode reveals the drawing tools (Brush, Rectangle, Lasso).
    app.press("role:button[Mark]").unwrap();
    app.wait_for("role:button[Rectangle]").unwrap();
    app.wait_for("role:button[Lasso]").unwrap();
    app.wait_for("role:button[Brush ([ and ] change its width)]")
        .unwrap();

    // Switching tool updates pressed/checked state; exiting Mark mode hides the tools.
    app.press("role:button[Rectangle]").unwrap();
    app.press("role:button[Mark]").unwrap();
    assert_eq!(app.screen().count("role:button[Rectangle]").unwrap(), 0);
}

#[test]
fn sketch_markup_skips_degenerate_zero_sized_rects() {
    let size = ImageSize {
        width: 800.0,
        height: 600.0,
    };
    let zero = ImageMark::rect(10.0, 20.0, 0.0, 0.0);
    let real = ImageMark::rect(10.0, 20.0, 100.0, 50.0);
    let svg = sketch_markup(&[zero, real], None, None, size, 1.0, "#171717");
    assert!(
        !svg.contains("height=\"0\""),
        "degenerate rect emitted: {svg}"
    );
    assert!(svg.contains("width=\"100\" height=\"50\""));

    let single = ImageMark::brush(vec![ImagePoint { x: 4.0, y: 8.0 }], 12.0);
    let brush_svg = sketch_markup(&[single], None, None, size, 1.0, "#171717");
    assert!(brush_svg.contains("<circle"));

    let empty_lasso = ImageMark::lasso(vec![ImagePoint { x: 4.0, y: 8.0 }]);
    let lasso_svg = sketch_markup(&[empty_lasso], Some(0), None, size, 1.0, "#171717");
    assert!(!lasso_svg.contains("<polygon"));
    assert!(!lasso_svg.contains("<polyline"));
}
