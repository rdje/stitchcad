//! Read back the fixed-scale HPGL/2 command forms used for a contour.
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use sc_artifacts::{write_hpgl_outline, HpglError};
use sc_geometry::Point;
use sc_store::parse;
use std::num::NonZeroU8;

fn at(x: i64, y: i64) -> Point {
    Point::new(x, y).expect("a test point")
}

fn pen() -> NonZeroU8 {
    NonZeroU8::new(7).expect("a pen number")
}

#[test]
fn hpgl_outline_keeps_one_inch_at_1016_units_and_records_quantization() {
    let outline = [
        at(-2000, 300),
        at(-1988, 300),
        at(23_400, 300),
        at(23_400, 25_700),
        at(-2000, 25_700),
        at(-2000, 300),
    ];
    let artifact = write_hpgl_outline(&outline, pen()).expect("writes the outline");
    assert_eq!(
        artifact.text,
        "IN;IP0,0,1016,1016;SC0,1,0,1,2;PA;SP7;PU0,0;PD1016,0,1016,1016,0,1016;PD0,0;PU;SP0;\n"
    );
    let record = parse(&artifact.record).expect("canonical record");
    let record = record.as_object().expect("record object");
    assert_eq!(record["target"].as_text(), Some("plt"));
    assert_eq!(record["approval"].as_text(), Some("unapproved"));
    assert_eq!(record["cut_pen"].as_int(), Some(7));
    assert_eq!(record["plotter_unit_um"].as_int(), Some(25));
    assert_eq!(record["quantization_achieved_um"].as_int(), Some(12));
    assert_eq!(
        record["source_origin_um"],
        parse("[-2000,300]").expect("shape")
    );
    assert_eq!(
        record["frame_plotter_units"],
        parse("[1016,1016]").expect("frame")
    );
}

#[test]
fn hpgl_outline_continues_a_long_path_with_no_intermediate_lift() {
    let mut outline: Vec<_> = (0..100).map(|step| at(step * 25, 0)).collect();
    outline.extend([at(2475, 2500), at(0, 2500)]);
    let artifact = write_hpgl_outline(&outline, pen()).expect("writes a sampled contour");
    assert_eq!(artifact.text.matches("PU").count(), 2);
    let down_commands = artifact
        .text
        .split(';')
        .filter(|command| command.starts_with("PD"));
    let mut plotted = Vec::new();
    for command in down_commands {
        let pairs = command
            .trim_start_matches("PD")
            .split(',')
            .collect::<Vec<_>>();
        let (points, remainder) = pairs.as_chunks::<2>();
        assert!(remainder.is_empty());
        assert!(points.len() <= 32);
        plotted.extend(
            points
                .iter()
                .map(|[x, y]| (x.parse::<i64>().expect("x"), y.parse::<i64>().expect("y"))),
        );
    }
    let expected: Vec<_> = outline
        .iter()
        .skip(1)
        .chain(outline.first())
        .map(|point| (point.x() / 25, point.y() / 25))
        .collect();
    assert_eq!(plotted, expected);
}

#[test]
fn hpgl_outline_refuses_collapsed_crossing_and_oversized_boundaries() {
    let collapsed = [at(0, 0), at(1000, 0), at(0, 12)];
    let crossing = [at(0, 0), at(1000, 1000), at(0, 1000), at(1000, 0)];
    let oversized = [at(0, 0), at((1 << 30) * 25, 0), at(0, 10_000)];
    for outline in [collapsed.as_slice(), crossing.as_slice(), &[]] {
        assert_eq!(
            write_hpgl_outline(outline, pen()),
            Err(HpglError::InvalidOutline)
        );
    }
    assert_eq!(
        write_hpgl_outline(&oversized, pen()),
        Err(HpglError::CoordinateRange)
    );
}
