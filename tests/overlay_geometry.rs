use tuiframework::overlays::{calculate_position, get_lines, Position};

#[test]
fn all_nine_anchors_and_independent_axis_clamping() {
    use Position::*;
    assert_eq!(Position::default(), Center);
    for (anchor, code, expected) in [
        (TopLeft, "LT", (0, 0)),
        (TopCenter, "CT", (30, 0)),
        (TopRight, "RT", (60, 0)),
        (CenterLeft, "LC", (0, 15)),
        (Center, "CC", (30, 15)),
        (CenterRight, "RC", (60, 15)),
        (BottomLeft, "LB", (0, 30)),
        (BottomCenter, "CB", (30, 30)),
        (BottomRight, "RB", (60, 30)),
    ] {
        assert_eq!(anchor.code(), code);
        assert_eq!(calculate_position(code, 40, 20, 100, 50), expected);
        assert_eq!(calculate_position(code, 200, 20, 100, 50), (0, expected.1));
        assert_eq!(calculate_position(code, 40, 100, 100, 50), (expected.0, 0));
        assert_eq!(calculate_position(code, 200, 100, 100, 50), (0, 0));
    }
    for malformed in ["", "C", "LTX", "center"] {
        assert_eq!(calculate_position(malformed, 40, 20, 100, 50), (30, 15));
    }
}

#[test]
fn split_lines_preserves_text_and_measures_visible_terminal_cells() {
    for (text, lines, width) in [
        ("abc", vec!["abc"], 3),
        ("", vec![""], 0),
        ("ab\ncde\nf", vec!["ab", "cde", "f"], 3),
        ("\x1b[31mab\x1b[0m\nc", vec!["\x1b[31mab\x1b[0m", "c"], 2),
        ("日本\nabc", vec!["日本", "abc"], 4),
        ("ab\n", vec!["ab", ""], 2),
    ] {
        assert_eq!(get_lines(text), (lines, width));
    }
}
