//! The series of a chart and their colours: agentui's `ChartConfig` and
//! what its `ChartStyle` does (a `--color-<key>` CSS variable per series,
//! per appearance), as a context the ChartContainer gives what it holds.
//! Marks read a series' colour with [`color`] (agentui's
//! `var(--color-<key>)`); the tooltip and the legend read the labels.
//!
//! The generated chart components use it; apps call [`color`].

use std::rc::Rc;

use nsh_core::prelude::*;

/// A series of a chart (an entry of agentui's `ChartConfig`): its key, its
/// label and its colour, one for both appearances or one per appearance.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ChartSeries {
    /// The data key it is (`"desktop"`).
    pub key: SharedString,
    /// What the tooltip and the legend call it.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
    /// Its colour: a theme token (`"chart-1"`, agentui's `var(--chart-1)`)
    /// or a CSS colour.
    #[prop(skip_none)]
    pub color: Option<SharedString>,
    /// Its colour in light appearance (agentui's `theme.light`), over `color`.
    #[prop(skip_none)]
    pub light: Option<SharedString>,
    /// Its colour in dark appearance (agentui's `theme.dark`), over `color`.
    #[prop(skip_none)]
    pub dark: Option<SharedString>,
}

impl ChartSeries {
    /// A series of `key` called `label`, in the colour `color` (a theme
    /// token or a CSS colour).
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        color: impl Into<SharedString>,
    ) -> Self {
        Self {
            key: key.into(),
            label: Some(label.into()),
            color: Some(color.into()),
            ..Self::default()
        }
    }

    /// Its colour in each appearance (reading the theme subscribes).
    pub fn adaptive(&self) -> AdaptiveColor {
        let one = |c: &str| paint(c);
        let base = self.color.as_deref().map(one);
        let light = self.light.as_deref().map(one).or(base).map(|c| c.light);
        let dark = self.dark.as_deref().map(one).or(base).map(|c| c.dark);
        match (light, dark) {
            (Some(l), Some(d)) => AdaptiveColor::new(l, d),
            (Some(c), None) | (None, Some(c)) => AdaptiveColor::new(c, c),
            (None, None) => crate::theme::color::foreground(),
        }
    }
}

/// A colour as agentui's config writes one: `var(--x)` or `x` a theme
/// token, else a CSS colour.
pub fn paint(color: &str) -> AdaptiveColor {
    let token = color
        .strip_prefix("var(--")
        .and_then(|c| c.strip_suffix(')'))
        .unwrap_or(color);
    if let Ok(c) = token.parse::<Hsla>() {
        return AdaptiveColor::new(c, c);
    }
    crate::theme::color_token(token)
}

/// The series a ChartContainer holds (its `config`).
#[derive(Clone)]
pub struct ChartConfig(pub Rc<dyn Fn() -> Vec<ChartSeries>>);

/// Gives what is made here the chart's series (agentui's ChartContext).
pub fn provide(config: impl Fn() -> Vec<ChartSeries> + 'static) {
    provide_context(ChartConfig(Rc::new(config)));
}

/// The series of the chart around (none outside one).
pub fn series() -> Vec<ChartSeries> {
    use_context::<ChartConfig>()
        .map(|c| (c.0)())
        .unwrap_or_default()
}

/// The series of the chart around, to read later (in a binding): looked
/// up once where it is made.
pub fn config() -> Memo<Vec<ChartSeries>> {
    let c = use_context::<ChartConfig>();
    computed(move || c.as_ref().map(|c| (c.0)()).unwrap_or_default())
}

/// The colour of series `key` of the chart around (agentui's
/// `var(--color-<key>)`, set by its ChartStyle), in each appearance; the
/// text colour outside a chart or for a key it has not.
pub fn color(key: &str) -> AdaptiveColor {
    series()
        .iter()
        .find(|s| s.key == key)
        .map(ChartSeries::adaptive)
        .unwrap_or_else(crate::theme::color::foreground)
}

/// A number as the tooltip shows one (agentui's `toLocaleString()`, the
/// English grouping): `1,234.5`.
pub fn format_number(value: f64) -> SharedString {
    if !value.is_finite() {
        return value.to_string().into();
    }
    let text = format!("{}", (value * 1000.0).round() / 1000.0);
    let (int, frac) = text
        .split_once('.')
        .map_or((text.as_str(), None), |(i, f)| (i, Some(f)));
    let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    match frac {
        Some(f) => format!("{sign}{grouped}.{f}").into(),
        None => format!("{sign}{grouped}").into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_group_as_english() {
        assert_eq!(format_number(1234.5), "1,234.5");
        assert_eq!(format_number(-1234567.0), "-1,234,567");
        assert_eq!(format_number(12.0), "12");
    }
}
