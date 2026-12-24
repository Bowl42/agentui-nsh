//! agentui's `lib/zoom.ts`: the zoom steps viewers and the image editor
//! share, and the next step in or out from a zoom (1 is its own size).

/// The zoom steps viewers and the image editor share: 1 is its own size.
pub const ZOOM_STEPS: [f64; 15] = [
    0.1, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0,
];

/// A step nearer than this, by its ratio, is passed over: from a fitted
/// 72%, 75% would hardly change it, only push its edges out of sight.
const LEAST: f64 = 1.2;

/// The steps from `min` to `max`, in order.
pub fn zoom_steps(min: f64, max: f64) -> Vec<f64> {
    ZOOM_STEPS
        .iter()
        .copied()
        .filter(|step| *step >= min - 1e-6 && *step <= max + 1e-6)
        .collect()
}

/// The next zoom step in (`direction` 1) or out (-1) from `zoom`, at least
/// a fifth larger or smaller, from `min` to `max` (a viewer's: 10% to 800%).
pub fn next_zoom(zoom: f64, direction: f64, min: f64, max: f64) -> f64 {
    let mut steps = zoom_steps(min, max);
    if direction < 0.0 {
        steps.reverse();
    }
    steps
        .iter()
        .copied()
        .find(|step| {
            if direction > 0.0 {
                *step >= zoom * LEAST - 1e-6
            } else {
                *step <= zoom / LEAST + 1e-6
            }
        })
        .or_else(|| steps.last().copied())
        .unwrap_or(zoom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_pass_over_a_near_one_as_agentuis_do() {
        // From a fitted 72%, in goes past 75% to 100%; out from 100% to 75%.
        assert_eq!(next_zoom(0.72, 1.0, 0.1, 8.0), 1.0);
        assert_eq!(next_zoom(1.0, -1.0, 0.1, 8.0), 0.75);
        // Past the ends: the last step there is.
        assert_eq!(next_zoom(8.0, 1.0, 0.1, 8.0), 8.0);
        assert_eq!(next_zoom(0.1, -1.0, 0.1, 8.0), 0.1);
        assert_eq!(zoom_steps(0.1, 8.0).len(), 12);
    }
}
