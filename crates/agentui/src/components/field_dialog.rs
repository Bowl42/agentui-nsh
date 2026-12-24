//! FieldDialog: agentui's `src/components/field-dialog.tsx`, written by
//! hand: a dialog
//! of a field or two and Save, e.g. a rename. Its `<form>` is crate::form:
//! Return in a one-line field saves (HTML's implicit submission), Save is
//! its submit button. With a mouse, the crate's Dialog, Cancel and Save at
//! its foot, its first field focused as it opens (agentui's `initialFocus`
//! querying its popup's first field: the form's first field). On a
//! touch-first screen no field is focused as it opens; a phone's is a page
//! over the window (the crate's CoverPage), Cancel and Save in its header;
//! a wider one's (a tablet) the dialog, centred above the on-screen
//! keyboard. Registered for TSX through a face (gallery/cover-page-face.tsx)
//! that passes the keyboard and the idiom its JS sees.
// tsx2rs-override: src/components/field-dialog.tsx#FieldDialog
// source-sha256: f2caccfb7d04a366b307f165f82d63ac7799c214b5c3a69549919c9b040e99a8
// source-rev: 00d0a93

use nsh_core::{LineHeight, element::Idiom, prelude::*};

use crate::platform::idiom;

use crate::{
    components::cover_page::{
        cover_page, cover_page_action, cover_page_body, cover_page_close, cover_page_header,
        cover_page_title,
    },
    theme::{color, number},
    ui::{
        button::{ButtonVariant, button},
        dialog::{
            dialog, dialog_body, dialog_close, dialog_description, dialog_footer, dialog_header,
            dialog_title,
        },
    },
};

/// agentui's `FieldDialogLabels`: its words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FieldDialogLabels {
    /// Its `save` (agentui's `"Save"` by default).
    #[prop(default = FieldDialogLabels::default().save)]
    pub save: SharedString,
    /// Its `cancel` (agentui's `"Cancel"` by default).
    #[prop(default = FieldDialogLabels::default().cancel)]
    pub cancel: SharedString,
}

impl Default for FieldDialogLabels {
    fn default() -> Self {
        Self {
            save: "Save".into(),
            cancel: "Cancel".into(),
        }
    }
}

/// The props of [`FieldDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldDialogProps {
    /// Open; the app closes it (`OpenChange`, or after it saves).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Its title, its dialog's name.
    pub title: Prop<SharedString>,
    /// A line under the title.
    pub description: Prop<Option<SharedString>>,
    /// Whether Save is enabled, e.g. not while the name is empty.
    #[prop(default = true)]
    pub can_save: Prop<bool>,
    /// While it saves: Save disabled, the form busy.
    #[prop(default)]
    pub pending: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<FieldDialogLabels>,
    /// The on-screen keyboard's height in points (port-only; unset, nsh's
    /// `keyboard_height()`): the dialog is centred in what it leaves.
    pub keyboard: Prop<Option<f32>>,
    /// The idiom as the app's JS sees it, `"phone"`, `"pad"` or
    /// `"desktop"` (port-only; unset, nsh's `idiom()`): a test's platform
    /// stand-in reaches JS alone, so the face passes it on.
    pub idiom: Prop<Option<SharedString>>,
    /// Its fields, as `Field`s.
    pub children: Prop<Children>,
}

/// The events of a [`FieldDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FieldDialogEvent {
    /// It asks to open or close (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// Save, or Return in a field, while it can save (`onSave`).
    Save,
}

/// agentui's `FieldDialog`.
#[component]
pub fn FieldDialog(props: FieldDialogProps, cx: Scope<FieldDialogEvent>) -> impl IntoElement {
    // agentui's `useTouchFirst` (a finger, whatever the width) and `useIsMobile` (narrower than
    // 640 points, its media query; a tablet has the desktop's layout).
    crate::popup::KeyboardInset::provide(move || {
        props.keyboard.get().unwrap_or_else(|| keyboard_height().0)
    });
    if let Some(seen) = untracked(|| props.idiom.get()) {
        crate::platform::see_idiom(&seen);
    }
    let touch = !matches!(idiom(), Idiom::Desktop);
    let page = touch && untracked(|| window().width.0 < 640.0);
    let form = crate::form::provide(move || {
        if untracked(|| props.can_save.get() && !props.pending.get()) {
            cx.emit(FieldDialogEvent::Save);
        }
    });
    let fields = move || {
        view()
            .gap_4()
            .accessibility_state(move || AccessibilityState {
                busy: props.pending.get(),
                ..AccessibilityState::default()
            })
            .child(props.children)
    };
    let save = move || {
        button()
            .disabled(move || !props.can_save.get() || props.pending.get())
            .on_press(move || form.submit())
            .child(nsh_core::prelude::text(move || props.labels.get().save))
    };
    if page {
        return cover_page()
            .open(move || Some(props.open.get()))
            .on_open_change(move |open: &bool| cx.emit(FieldDialogEvent::OpenChange(*open)))
            .child(
                cover_page_header()
                    .test_id(Some("cover-page:header".into()))
                    .child(
                        cover_page_action().start(true).child(
                            cover_page_close().render(
                                button().variant(ButtonVariant::Ghost).child(
                                    nsh_core::prelude::text(move || props.labels.get().cancel),
                                ),
                            ),
                        ),
                    )
                    .child(cover_page_title().text(props.title))
                    .child(cover_page_action().child(save())),
            )
            .child(
                cover_page_body().child(
                    view()
                        .gap_4()
                        .p_4()
                        .child(when(
                            move || props.description.with(Option::is_some),
                            move || {
                                nsh_core::prelude::text(move || {
                                    props.description.get().unwrap_or_default()
                                })
                                .style_with(|s| {
                                    s.text_size(px(number::text_sm()))
                                        .line_height(LineHeight::Points(px(number::leading_sm())))
                                        .text_color(color::muted_foreground())
                                })
                            },
                        ))
                        .child(fields()),
                ),
            )
            .into_element();
    }
    dialog()
        .open(move || Some(props.open.get()))
        .show_close_button(false)
        .on_open_change(move |open: &bool| cx.emit(FieldDialogEvent::OpenChange(*open)))
        // The first field with a mouse; on a touch-first screen none (the keyboard comes as
        // the reader taps one).
        .on_open(move || {
            if !touch && let Some(field) = form.first_field() {
                field.focus();
            }
        })
        .child(
            dialog_header()
                .child(dialog_title().text(move || Some(props.title.get())))
                .child(when(
                    move || props.description.with(Option::is_some),
                    move || dialog_description().text(props.description),
                )),
        )
        .child(dialog_body().child(fields()))
        .child(
            dialog_footer()
                .child(
                    dialog_close().render(
                        button()
                            .variant(ButtonVariant::Outline)
                            .child(nsh_core::prelude::text(move || props.labels.get().cancel)),
                    ),
                )
                .child(save()),
        )
        .into_element()
}
