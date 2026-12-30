//! Where the widgets on the desktop go. Not in the original: see `CUSTOM.md`.

/// A screen as left, top, width and height, in pixels of the desktop.
pub type Screen = (i32, i32, i32, i32);

/// The top right corner, below what is `above` already.
pub fn default_at((x, y, w, _): Screen, (width, _): (i32, i32), above: i32, margin: i32) -> [i32; 2] {
    [x + w - width - margin, y + margin + above]
}
/// As close to that place as the screen allows. One that is larger than the screen begins where it does.
pub fn keep_inside([x, y]: [i32; 2], (w, h): (i32, i32), (left, top, width, height): Screen) -> [i32; 2] {
    [x.min(left + width - w).max(left), y.min(top + height - h).max(top)]
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: Screen = (0, 0, 2880, 1800);

    #[test]
    fn widgets_start_at_the_top_right_one_under_the_other() {
        assert_eq!(default_at(S, (768, 900), 0, 40), [2072, 40]);
        assert_eq!(default_at(S, (768, 300), 940, 40), [2072, 980]);
    }
    #[test]
    fn a_widget_stays_on_the_screen() {
        assert_eq!(keep_inside([100, 100], (768, 900), S), [100, 100]);
        assert_eq!(keep_inside([5000, -50], (768, 900), S), [2112, 0]);
        assert_eq!(keep_inside([0, 0], (768, 900), (-1920, 0, 1920, 1080)), [-768, 0]);
        assert_eq!(keep_inside([50, 50], (3000, 2000), S), [0, 0]);
    }
}
