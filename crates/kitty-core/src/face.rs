//! Signal bars and the faces cat wears.

pub const MAX_BARS: u8 = 5;

/// Bars from a latency sample in milliseconds. Lower is better.
pub fn bars_for_ms(ms: f64) -> u8 {
    match ms {
        m if m < 40.0 => 5,
        m if m < 90.0 => 4,
        m if m < 180.0 => 3,
        m if m < 400.0 => 2,
        m if m < 1000.0 => 1,
        _ => 0,
    }
}

/// Latency from a 1..=100 score.
pub fn bars_for_score(score: u8) -> u8 {
    ((score.min(100) as u16 * MAX_BARS as u16) / 100) as u8
}

pub fn bar_text(bars: u8) -> String {
    let filled = bars.min(MAX_BARS) as usize;
    format!("{}{}", "▮".repeat(filled), "▯".repeat(5 - filled))
}

/// ASCII face scaled by bars, 0..=5. Never wider than 11 columns.
pub fn signal_face(bars: u8) -> &'static str {
    match bars.min(MAX_BARS) {
        0 => "x_x",
        1 => ".:3.",
        2 => ".:<.",
        3 => ":3",
        4 => "(>:3)",
        5 => "=(:3)=",
        _ => ":3",
    }
}

/// The prompt face for the cat's mood.
pub fn mood_face(fed: bool) -> &'static str {
    if fed {
        ":3"
    } else {
        ":<"
    }
}

pub const DEAD_FACE: &str = "x_x";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_faces_are_stable_and_narrow() {
        let faces: Vec<_> = (0..=5).map(signal_face).collect();
        assert_eq!(faces, vec!["x_x", ".:3.", ".:<.", ":3", "(>:3)", "=(:3)="]);
        assert!(faces.iter().all(|f| f.chars().count() <= 11));
    }

    #[test]
    fn bars_scale() {
        assert_eq!(bars_for_ms(10.0), 5);
        assert_eq!(bars_for_ms(250.0), 2);
        assert_eq!(bars_for_ms(5000.0), 0);
        assert_eq!(bars_for_score(1), 0);
        assert_eq!(bars_for_score(100), 5);
    }

    #[test]
    fn mood() {
        assert_eq!(mood_face(true), ":3");
        assert_eq!(mood_face(false), ":<");
    }
}
