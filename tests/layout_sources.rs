// TESTMASTER: id=layout_sources tier=? parallel=yes
use ratatui::style::{Color, Modifier};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Position, Rect},
    style::Style,
};
use serde_json::Value;
use std::{collections::BTreeMap, sync::LazyLock};
use tuiframework::layout::{
    Border, BorderType, BoxStyle, Cell, FlexBox, Padding, Row, VerticalAlignment,
};
use tuiframework::{layout::TextEffects, overlays::parse_cells};
use unicode_width::UnicodeWidthStr;

static CASES: LazyLock<BTreeMap<String, Vec<Value>>> = LazyLock::new(|| {
    include_str!("layout_oracle/frames.jsonl")
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
});

fn n(v: &Value) -> u16 {
    v.as_i64().unwrap_or(0).max(0) as u16
}
fn horizontal(v: &Value) -> Alignment {
    match n(v) {
        0 => Alignment::Left,
        1 => Alignment::Center,
        _ => Alignment::Right,
    }
}
fn padding(v: &Value) -> Padding {
    Padding::new(n(&v[0]), n(&v[1]), n(&v[2]), n(&v[3]))
}
fn color(v: &Value) -> Option<Color> {
    let s = v.as_str()?;
    let n = u32::from_str_radix(s, 16).ok()?;
    Some(Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
}
fn effects(v: &Value) -> TextEffects {
    let p = &v["paint"];
    TextEffects {
        hyperlink: p["link"].as_str().unwrap_or("").into(),
        underline: n(&p["underline"]) as u8,
        border_gradient: p["gradient"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(color)
            .collect(),
    }
}
fn style(v: &Value) -> BoxStyle {
    let p = &v["paint"];
    let mut text = Style::new();
    text.fg = color(&p["fg"]);
    text.bg = color(&p["bg"]);
    text.underline_color = color(&p["ulcolor"]);
    for (prop, modifier) in [("bold", Modifier::BOLD), ("strike", Modifier::CROSSED_OUT)] {
        if p[prop] == true {
            text = text.add_modifier(modifier);
        }
    }
    if n(&p["underline"]) > 0 {
        text = text.add_modifier(Modifier::UNDERLINED);
    }
    BoxStyle {
        text,
        border: match v["border"].as_str() {
            None | Some("") => None,
            Some("┌") => Some(Border::new(BorderType::Plain, Style::new())),
            Some("╭") => Some(Border::new(BorderType::Rounded, Style::new())),
            Some("╔") => Some(Border::new(BorderType::Double, Style::new())),
            Some("┏") => Some(Border::new(BorderType::Thick, Style::new())),
            other => panic!("unmapped border {other:?}"),
        },
        padding: padding(&v["padding"]),
        margin: padding(&v["margin"]),
        horizontal: horizontal(&v["align"][0]),
        vertical: match n(&v["align"][1]) {
            0 => VerticalAlignment::Top,
            1 => VerticalAlignment::Center,
            _ => VerticalAlignment::Bottom,
        },
        own_horizontal: v["own_align"][0].as_bool().unwrap_or(false),
        own_vertical: v["own_align"][1].as_bool().unwrap_or(false),
        margin_char: v["margin_char"]
            .as_u64()
            .and_then(|n| char::from_u32(n as u32))
            .filter(|&c| c != ' '),
        padding_char: v["padding_char"]
            .as_u64()
            .and_then(|n| char::from_u32(n as u32))
            .filter(|&c| c != ' '),
        pass_style: v["pass"].as_bool().unwrap_or(false),
    }
}
fn rect(v: &Value) -> Rect {
    Rect::new(n(&v[0]), n(&v[1]), n(&v[2]) - n(&v[0]), n(&v[3]) - n(&v[1]))
}
fn lines(b: &Buffer) -> Vec<String> {
    (b.area.y..b.area.bottom())
        .map(|y| {
            let mut x = b.area.x;
            let mut line = String::new();
            while x < b.area.right() {
                let symbol = b[(x, y)].symbol();
                line.push_str(symbol);
                x += symbol.width().max(1) as u16;
            }
            line
        })
        .collect()
}
fn replay(name: &str) {
    for (k, case) in CASES[name].iter().enumerate() {
        let area = Rect::new(0, 0, n(&case["width"]), n(&case["height"]));
        let mut grid = if case["columns"] == true {
            FlexBox::horizontal()
        } else {
            FlexBox::new()
        };
        grid.track_alignment = horizontal(&case["align"]);
        grid.fixed_track_size = n(&case["lock"]);
        grid.decoration = style(&case["style"]);
        grid.effects = effects(&case["style"]);
        let rich = !case["style"]["paint"].is_null();
        let src = case["tracks"].as_array().unwrap();
        for t in src {
            let mut row = Row::new()
                .fixed(n(&t["fixed"]))
                .decorated(style(&t["style"]));
            row.effects = effects(&t["style"]);
            for c in t["cells"].as_array().unwrap() {
                let mut cell = Cell::new(n(&c["ratio"][0]), n(&c["ratio"][1]))
                    .minimum(n(&c["min"][0]), n(&c["min"][1]))
                    .fixed_width(n(&c["fixed"][0]))
                    .fixed_height(n(&c["fixed"][1]))
                    .decorated(style(&c["style"]));
                cell.effects = effects(&c["style"]);
                let text = c["text"].as_str().unwrap_or("").to_owned();
                row.push(if rich {
                    cell.ansi(text)
                } else {
                    cell.text(text)
                });
            }
            grid.push(row);
        }
        let mut canvas = Buffer::empty(area);
        let geometry = grid.render_with_geometry(area, &mut canvas);
        let expected = case["frame"].as_str().unwrap();
        if rich {
            let actual = grid.render_ansi(area);
            assert_eq!(actual.lines().count(), expected.lines().count());
            for (y, (a, b)) in actual.lines().zip(expected.lines()).enumerate() {
                let got = parse_cells(a, area.width.into());
                let want = parse_cells(b, area.width.into());
                for (x, (g, w)) in got.iter().zip(&want).enumerate() {
                    assert_eq!(g, w, "{name} case {k} at {x},{y}");
                }
            }
        } else {
            assert_eq!(
                lines(&canvas).join("\n"),
                expected,
                "{name} case {k} {area:?}"
            );
        }
        if name == "TestCellInTwoRowsKeepsTheBoxItsSize" {
            continue;
        }
        for (r, (track, t)) in geometry.tracks.iter().zip(src).enumerate() {
            assert_eq!(track.outer, rect(&t["bounds"]), "{name} case {k} track {r}");
            for (i, (cell, c)) in track
                .cells
                .iter()
                .zip(t["cells"].as_array().unwrap())
                .enumerate()
            {
                assert_eq!(
                    cell.outer,
                    rect(&c["bounds"]),
                    "{name} case {k} cell {r}:{i}"
                );
                assert_eq!(
                    cell.content,
                    rect(&c["inner"]),
                    "{name} case {k} content {r}:{i}"
                );
            }
        }
        for pos in area
            .positions()
            .take(usize::from(area.width) * usize::from(area.height))
        {
            let mut expected = None;
            for (r, t) in src.iter().enumerate() {
                for (i, c) in t["cells"].as_array().unwrap().iter().enumerate() {
                    let visible = rect(&c["bounds"])
                        .intersection(rect(&t["bounds"]))
                        .intersection(geometry.tracks[r].content)
                        .intersection(geometry.content);
                    if visible.contains(pos) {
                        expected = Some((r, i));
                    }
                }
            }
            assert_eq!(
                geometry.hit(Position::new(pos.x, pos.y)),
                expected,
                "{name} case {k} hit {pos:?}"
            );
        }
    }
}
macro_rules! replay_cases { ($($id:ident => $source:literal),+ $(,)?) => { $(#[test]fn $id(){replay($source);})+ }; }
replay_cases! {
    example => "Example",
    example_cell_set_content_generator => "ExampleCell_SetContentGenerator",
    example_cell_set_content_generator_nested => "ExampleCell_SetContentGenerator_nested",
    example_flex_box_cell_at => "ExampleFlexBox_CellAt",
    example_flex_box_set_row_align => "ExampleFlexBox_SetRowAlign",
    example_horizontal_flex_box => "ExampleHorizontalFlexBox",
    example_new_cell => "ExampleNewCell",
    example_row_use_style => "ExampleRow_UseStyle",
    test_bounds_in_aflex_box => "TestBoundsInAFlexBox",
    test_bounds_in_ahorizontal_flex_box => "TestBoundsInAHorizontalFlexBox",
    test_bounds_match_the_render => "TestBoundsMatchTheRender",
    test_box_padding_shrinks_the_rows => "TestBoxPaddingShrinksTheRows",
    test_cell_at_finds_every_cell_where_it_shows => "TestCellAtFindsEveryCellWhereItShows",
    test_cell_content_aligns_vertically => "TestCellContentAlignsVertically",
    test_cell_ids => "TestCellIDs",
    test_cell_in_two_rows_keeps_the_box_its_size => "TestCellInTwoRowsKeepsTheBoxItsSize",
    test_cell_render_below_frame_keeps_top => "TestCellRenderBelowFrameKeepsTop",
    test_cell_render_clips_content_not_border => "TestCellRenderClipsContentNotBorder",
    test_cell_render_clips_wrapped_content => "TestCellRenderClipsWrappedContent",
    test_cell_render_fits_content => "TestCellRenderFitsContent",
    test_cell_render_frame_only => "TestCellRenderFrameOnly",
    test_cell_render_keeps_margins => "TestCellRenderKeepsMargins",
    test_cell_render_keeps_trailing_spaces_on_last_line => "TestCellRenderKeepsTrailingSpacesOnLastLine",
    test_cell_render_padding_larger_than_content => "TestCellRenderPaddingLargerThanContent",
    test_cell_render_zero_width_holds_height => "TestCellRenderZeroWidthHoldsHeight",
    test_cell_sizes_along_acolumn => "TestCellSizesAlongAColumn",
    test_cell_wraps_without_losing_content => "TestCellWrapsWithoutLosingContent",
    test_column_cuts_cells_taller_than_itself => "TestColumnCutsCellsTallerThanItself",
    test_column_skips_zero_height_cells => "TestColumnSkipsZeroHeightCells",
    test_content_generator_gets_the_content_area => "TestContentGeneratorGetsTheContentArea",
    test_content_left_open_takes_no_extra_line => "TestContentLeftOpenTakesNoExtraLine",
    test_copies_leave_the_grid_alone => "TestCopiesLeaveTheGridAlone",
    test_empty_grids_render => "TestEmptyGridsRender",
    test_flex_box_renders_exactly_its_size => "TestFlexBoxRendersExactlyItsSize",
    test_flex_box_renders_like_lipgloss_composition => "TestFlexBoxRendersLikeLipglossComposition",
    test_framed_row_without_room_keeps_its_width => "TestFramedRowWithoutRoomKeepsItsWidth",
    test_generator_reads_the_position_of_its_render => "TestGeneratorReadsThePositionOfItsRender",
    test_horizontal_clips_columns_wider_than_box => "TestHorizontalClipsColumnsWiderThanBox",
    test_horizontal_column_align => "TestHorizontalColumnAlign",
    test_horizontal_flex_box_renders_like_lipgloss_composition => "TestHorizontalFlexBoxRendersLikeLipglossComposition",
    test_horizontal_grid_access => "TestHorizontalGridAccess",
    test_horizontal_style_passing => "TestHorizontalStylePassing",
    test_hyperlinks_stay_in_their_element => "TestHyperlinksStayInTheirElement",
    test_lines_resume_after_any_sequence_that_ends_them => "TestLinesResumeAfterAnySequenceThatEndsThem",
    test_linked_content_wraps_inside_its_cell => "TestLinkedContentWrapsInsideItsCell",
    test_minimums_hold_when_fixed_sizes_take_everything => "TestMinimumsHoldWhenFixedSizesTakeEverything",
    test_new_cell_with_style => "TestNewCellWithStyle",
    test_nil_elements_are_left_out => "TestNilElementsAreLeftOut",
    test_render_follows_generator_content => "TestRenderFollowsGeneratorContent",
    test_row_clips_fixed_cell_wider_than_box => "TestRowClipsFixedCellWiderThanBox",
    test_row_frame_wider_than_the_box_is_cut => "TestRowFrameWiderThanTheBoxIsCut",
    test_row_link_comes_back_after_acell_link => "TestRowLinkComesBackAfterACellLink",
    test_row_narrower_than_box_is_aligned => "TestRowNarrowerThanBoxIsAligned",
    test_row_padding_shrinks_the_cells => "TestRowPaddingShrinksTheCells",
    test_row_short_cells_keep_bottom_border => "TestRowShortCellsKeepBottomBorder",
    test_row_zero_width_cell_adds_nothing => "TestRowZeroWidthCellAddsNothing",
    test_rows_without_lines_take_no_room => "TestRowsWithoutLinesTakeNoRoom",
    test_set_rows_keeps_its_own_list => "TestSetRowsKeepsItsOwnList",
    test_set_width_alone_keeps_the_frame => "TestSetWidthAloneKeepsTheFrame",
    test_setters_apply_on_the_next_render => "TestSettersApplyOnTheNextRender",
    test_style_features_keep_size_and_text => "TestStyleFeaturesKeepSizeAndText",
    test_style_passing => "TestStylePassing",
    test_styled_content_in_aplain_cell_stays_in_the_cell => "TestStyledContentInAPlainCellStaysInTheCell",
    test_two_links_in_one_cell => "TestTwoLinksInOneCell",
    test_underline_runs_through_styled_content => "TestUnderlineRunsThroughStyledContent",
    test_underlined_containers_keep_their_cells_whole => "TestUnderlinedContainersKeepTheirCellsWhole",
}
