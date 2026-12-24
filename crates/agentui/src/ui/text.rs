//! Text on the type scale (TSX `src/ui/text.tsx`). Sizes are number tokens
//! of the theme (`text-sm`, `leading-sm`), so reading text can scale while
//! the app runs.

use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

use crate::theme::{color, number};

/// A size on the type scale: a font size and its line height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TextSize {
    /// 11/16: marks only.
    #[prop(rename = "2xs")]
    Xs2,
    /// 12/16.
    Xs,
    /// 13/20.
    #[prop(rename = "2sm")]
    Sm2,
    /// 14/20, the default.
    #[default]
    Sm,
    /// 15/24.
    Md,
    /// 16/24.
    Base,
    /// 18/28.
    Lg,
    /// The display size.
    Display,
    /// The readout size.
    Readout,
}

impl TextSize {
    /// Its font size in points, from the theme (reading it subscribes).
    pub fn font_size(self) -> f32 {
        match self {
            TextSize::Xs2 => number::text_2xs(),
            TextSize::Xs => number::text_xs(),
            TextSize::Sm2 => number::text_2sm(),
            TextSize::Sm => number::text_sm(),
            TextSize::Md => number::text_md(),
            TextSize::Base => number::text_base(),
            TextSize::Lg => number::text_lg(),
            TextSize::Display => number::text_display(),
            TextSize::Readout => number::text_readout(),
        }
    }

    /// Its line height in points, from the theme.
    pub fn line_height(self) -> f32 {
        match self {
            TextSize::Xs2 => number::leading_2xs(),
            TextSize::Xs => number::leading_xs(),
            TextSize::Sm2 => number::leading_2sm(),
            TextSize::Sm => number::leading_sm(),
            TextSize::Md => number::leading_md(),
            TextSize::Base => number::leading_base(),
            TextSize::Lg => number::leading_lg(),
            TextSize::Display => number::leading_display(),
            TextSize::Readout => number::leading_readout(),
        }
    }
}

/// The color of text: the text tones, or the color of what it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TextTone {
    /// `foreground`.
    #[default]
    Default,
    /// `muted-foreground`.
    Muted,
    /// `subtle-foreground`.
    Subtle,
    /// `destructive`.
    Destructive,
    /// `success`.
    Success,
    /// `warning`.
    Warning,
    /// `info`.
    Info,
    /// No color of its own: the parent text's, or the one the caller sets.
    Inherit,
}

impl TextTone {
    /// Its color, `None` for [`TextTone::Inherit`] (TSX `textTone`).
    pub fn color(self) -> Option<AdaptiveColor> {
        Some(match self {
            TextTone::Default => color::foreground(),
            TextTone::Muted => color::muted_foreground(),
            TextTone::Subtle => color::subtle_foreground(),
            TextTone::Destructive => color::destructive(),
            TextTone::Success => color::success(),
            TextTone::Warning => color::warning(),
            TextTone::Info => color::info(),
            TextTone::Inherit => return None,
        })
    }

    /// Its color on an inverted surface (a tooltip): the default tone is
    /// `background`, muted and subtle are `background` at 80%, the others
    /// keep their own.
    pub fn inverted_color(self) -> Option<AdaptiveColor> {
        match self {
            TextTone::Default => Some(color::background()),
            TextTone::Muted | TextTone::Subtle => Some(color::background().opacity(0.8)),
            tone => tone.color(),
        }
    }
}

/// A text's weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TextWeight {
    /// The font's regular weight (sets none: a span takes its parent's).
    #[default]
    Normal,
    /// 500.
    Medium,
    /// 600.
    Semibold,
}

impl TextWeight {
    /// Its font weight; `None` for normal, which sets none.
    pub fn font_weight(self) -> Option<FontWeight> {
        match self {
            TextWeight::Normal => None,
            TextWeight::Medium => Some(FontWeight::MEDIUM),
            TextWeight::Semibold => Some(FontWeight::SEMIBOLD),
        }
    }
}

/// Text inside it is on an inverted surface (TSX `InvertedTextContext`): a
/// tooltip's. Provided with [`provide_context`], or inferred inside a
/// `tooltip-content` slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InvertedText(pub bool);

impl InvertedText {
    /// Whether the current component sits on an inverted surface (an explicit
    /// [`InvertedText`] context or a `tooltip-content` slot).
    pub fn is_active() -> bool {
        use_context::<Self>().is_some_and(|i| i.0) || crate::slot::inside("tooltip-content")
    }
}

/// The props of [`Text`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// Its size on the type scale (default `"sm"`).
    #[prop(default)]
    pub size: Prop<TextSize>,
    /// Its color (default `"default"`, the foreground).
    #[prop(default)]
    pub tone: Prop<TextTone>,
    /// Its weight (default `"normal"`).
    #[prop(default)]
    pub weight: Prop<TextWeight>,
    /// Set in the monospaced font.
    #[prop(default)]
    pub mono: Prop<bool>,
    /// What it is for screen readers (`"header"`, `"alert"`); none by
    /// default.
    #[prop(default)]
    pub role: Prop<AccessibilityRole>,
    /// What it says: strings and spans.
    pub children: Prop<Children>,
}

/// Text on the type scale, in a tone and weight. `class` takes layout only
/// (flex, margin, width, alignment, truncation).
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let inverted = InvertedText::is_active();
    // One binding for its whole look: a binding per style costs every text of a list.
    nsh_core::prelude::text("")
        .style_with(move |s| {
            let size = props.size.get();
            text_look(
                s.text_size(px(size.font_size()))
                    .line_height(LineHeight::Points(px(size.line_height()))),
                props.tone.get(),
                props.weight.get(),
                props.mono.get(),
                inverted,
            )
        })
        .role(props.role)
        .child(props.children)
}

/// The tone, weight and family classes of a [`Text`].
fn text_look(
    s: StyleRefinement,
    tone: TextTone,
    weight: TextWeight,
    mono: bool,
    inverted: bool,
) -> StyleRefinement {
    let ink = if inverted {
        tone.inverted_color()
    } else {
        tone.color()
    };
    let s = match ink {
        Some(ink) => s.text_color(ink),
        None => s,
    };
    let s = match weight.font_weight() {
        Some(weight) => s.font_weight(weight),
        None => s,
    };
    if mono {
        s.font_family(mono_family())
    } else {
        s
    }
}

/// A bare nsh text with [`Text`]'s look and no component around it: for
/// many rows of one kind (a list's cells, a code block's lines), where a
/// component per text costs about 7µs more to mount than this (2000 texts:
/// 19ms against 5.5ms, `tests/cost.rs`). It does not read
/// [`InvertedText`]; pass `inverted` where it applies.
pub fn plain_text(
    content: impl IntoReactive<SharedString>,
    size: TextSize,
    tone: TextTone,
    weight: TextWeight,
    inverted: bool,
) -> nsh_core::prelude::Text {
    nsh_core::prelude::text(content)
        .text_size(move || px(size.font_size()))
        .line_height(move || LineHeight::Points(px(size.line_height())))
        .style_with(move |s| text_look(s, tone, weight, false, inverted))
}

/// The theme's monospaced family, as `font-mono` resolves it.
pub(crate) fn mono_family() -> SharedString {
    nsh_base::theme()
        .font_mono
        .clone()
        .unwrap_or_else(|| "monospace".into())
}
