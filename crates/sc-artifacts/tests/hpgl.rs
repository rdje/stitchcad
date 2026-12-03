//! Read back the fixed-scale HPGL/2 command forms used for a contour.
#![allow(clippy::expect_used, clippy::indexing_slicing)]

use sc_artifacts::{
    write_hpgl_boundaries, write_hpgl_draft, write_hpgl_draft_with_logical_notches,
    write_hpgl_outline, write_hpgl_paths, DrawnPiece, Flattening, HpglBoundarySettings,
    HpglDraftSettings, HpglError, HpglPathSettings, Line, Mark, MarkKind, NotchGeometry, Pattern,
    Text,
};
use sc_core::ontology::{
    EntityId, NotchDimensionBindings, NotchProfileBindings, ProfileParameterRef,
};
use sc_geometry::Point;
use sc_store::parse;
use std::collections::BTreeMap;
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

fn square(name: &str) -> DrawnPiece {
    let ring = |inset: i64| {
        vec![
            at(-100 + inset, -300 + inset),
            at(25_300 - inset, -300 + inset),
            at(25_300 - inset, 25_100 - inset),
            at(-100 + inset, 25_100 - inset),
        ]
    };
    DrawnPiece {
        name: name.to_owned(),
        size: "M".to_owned(),
        quantity: 1,
        cut: ring(0),
        sew: ring(1_000),
        grain: Line {
            from: at(0, 0),
            to: at(0, 200),
        },
        internal: Vec::new(),
        marks: Vec::new(),
        labels: Vec::new(),
        closures: Vec::new(),
        grade_points: Vec::new(),
    }
}

fn pattern(pieces: Vec<DrawnPiece>) -> Pattern {
    Pattern {
        style: "plotter-test".to_owned(),
        design: "plotter-fixture".to_owned(),
        revision: "0".to_owned(),
        pieces,
        seams: Vec::new(),
        repairs: Vec::new(),
        fits: Vec::new(),
        pockets: Vec::new(),
        buttons: Vec::new(),
    }
}

fn settings(roll_width_um: i64) -> HpglBoundarySettings {
    HpglBoundarySettings {
        roll_width_um,
        cut: pen(),
        draw: NonZeroU8::new(9).expect("a draw pen"),
    }
}

const FLAT: Flattening = Flattening {
    bound: 100,
    achieved: 0,
};

#[test]
fn hpgl_places_boundaries_in_rows_at_original_scale_and_selects_each_pen() {
    let mut drawing = pattern(vec![square("c"), square("b"), square("a")]);
    let settings = settings(55_800);
    let plot = write_hpgl_boundaries(&drawing, FLAT, settings).expect("lays out the three squares");
    assert!(plot
        .text
        .starts_with("IN;IP0,0,2232,2232;SC0,1,0,1,2;PA;SP9;"));
    let (sew, cut) = plot
        .text
        .split_once("SP7;")
        .expect("cut pen after draw pen");
    assert!(sew.contains("PU40,40;PD976,40,976,976,40,976;"));
    for (x, y) in [(0, 0), (1216, 0), (0, 1216)] {
        let expected = format!(
            "PU{x},{y};PD{right},{y},{right},{top},{x},{top};PD{x},{y};PU;",
            right = x + 1016,
            top = y + 1016,
        );
        assert!(cut.contains(&expected), "{cut}");
    }
    let record = parse(&plot.record).expect("canonical record");
    let record = record.as_object().expect("record object");
    assert_eq!(record["piece_gap_um"].as_int(), Some(5000));
    let placements = record["placements"].as_list().expect("placed pieces");
    for (index, (name, placement)) in [("a", "[0,0]"), ("b", "[1216,0]"), ("c", "[0,1216]")]
        .into_iter()
        .enumerate()
    {
        let placed = placements[index].as_object().expect("a placement");
        assert_eq!(placed["piece"].as_text(), Some(name));
        assert_eq!(
            placed["source_origin_um"],
            parse("[-100,-300]").expect("original origin")
        );
        assert_eq!(
            placed["placement_plotter_units"],
            parse(placement).expect("a plotter position")
        );
    }
    drawing.pieces.reverse();
    assert_eq!(
        write_hpgl_boundaries(&drawing, FLAT, settings).expect("plots again"),
        plot
    );
}

#[test]
fn hpgl_refuses_an_overwide_piece_and_reports_a_collapsed_sew_boundary() {
    let mut piece = square("panel");
    assert_eq!(
        write_hpgl_boundaries(&pattern(vec![piece.clone()]), FLAT, settings(25_399)),
        Err(HpglError::PieceTooWide("panel".to_owned()))
    );
    piece.sew = vec![at(0, 0), at(1000, 0), at(0, 1)];
    assert_eq!(
        write_hpgl_boundaries(&pattern(vec![piece]), FLAT, settings(25_400)),
        Err(HpglError::InvalidBoundary {
            piece: "panel".to_owned(),
            boundary: "sew"
        })
    );
}

#[test]
fn hpgl_marks_use_their_pens_before_cutting_with_no_joining_strokes() {
    let mut piece = square("panel");
    piece.internal.push(Line {
        from: at(1500, 2000),
        to: at(3500, 2000),
    });
    piece.marks = vec![
        Mark {
            kind: MarkKind::SlitNotch,
            at: at(-100, 1234),
            toward: at(1900, 1234),
        },
        Mark {
            kind: MarkKind::Drill,
            at: at(5000, 6000),
            toward: at(5000, 6000),
        },
    ];
    let settings = HpglPathSettings {
        boundaries: settings(25_400),
        notch: NonZeroU8::new(3),
        drill: NonZeroU8::new(4),
    };
    let plot = write_hpgl_paths(&pattern(vec![piece]), FLAT, settings).expect("plots the marks");
    let (draw, rest) = plot.text.split_once("SP3;").expect("notch pen");
    let (notch, rest) = rest.split_once("SP4;").expect("drill pen");
    let (drill, cut) = rest.split_once("SP7;").expect("cut pen");
    assert!(draw.contains("PU4,12;PD4,20;PU;"), "{draw}");
    assert!(draw.contains("PU64,92;PD144,92;PU;"), "{draw}");
    assert_eq!(notch, "PU0,61;PD80,61;PU;");
    assert_eq!(drill, "PU164,252;PD244,252;PU;PU204,212;PD204,292;PU;");
    assert!(cut.starts_with("PU0,0;PD1016,0,1016,1016,0,1016;"));
    let record = parse(&plot.record).expect("canonical record");
    let record = record.as_object().expect("record object");
    let encodings = record["mark_encodings"].as_object().expect("encodings");
    assert_eq!(encodings["notch"].as_text(), Some("authored_strokes"));
    assert_eq!(encodings["drill"].as_text(), Some("crosses"));
}

#[test]
fn hpgl_quantizes_each_bound_notch_with_its_own_strokes() {
    let id = |bits| ProfileParameterRef::new(EntityId::from_bits(bits));
    let bindings = NotchProfileBindings {
        style: id(1),
        sample: NotchDimensionBindings {
            depth: id(2),
            width: id(3),
        },
        production: NotchDimensionBindings {
            depth: id(4),
            width: id(5),
        },
        encoding: id(6),
    };
    let mut piece = square("panel");
    piece.marks = vec![
        Mark {
            kind: MarkKind::SlitNotch,
            at: at(-100, 1234),
            toward: at(1900, 1234),
        },
        Mark {
            kind: MarkKind::ProfileNotch(bindings),
            at: at(-100, 5000),
            toward: at(900, 5000),
        },
    ];
    let mut drawing = pattern(vec![piece]);
    let mut settings = HpglDraftSettings {
        paths: HpglPathSettings {
            boundaries: settings(1_000_000),
            notch: NonZeroU8::new(3),
            drill: None,
        },
        assumed_pens: false,
    };
    let write = |drawing: &Pattern, settings, geometry| {
        write_hpgl_draft_with_logical_notches(
            drawing,
            FLAT,
            settings,
            &[],
            NotchGeometry::Authored,
            &BTreeMap::from([(bindings, geometry)]),
        )
    };
    let plot = write(
        &drawing,
        settings,
        NotchGeometry::V {
            depth_um: 6250,
            width_um: 4000,
        },
    )
    .expect("projects a slit and an independent V");
    let (_, paths) = plot.text.split_once("SP3;").expect("notch pen");
    let (notches, _) = paths.split_once("SP7;").expect("cut pen after notches");
    assert_eq!(
        notches,
        "PU0,61;PD80,61;PU;PU0,132;PD250,212;PU;PU0,292;PD250,212;PU;"
    );
    let record = parse(&plot.record).expect("record");
    let encodings = record.as_object().expect("plot record")["mark_encodings"]
        .as_object()
        .expect("encodings");
    assert_eq!(encodings["notch"].as_text(), Some("bound_profile_strokes"));

    let refusal = write(
        &drawing,
        settings,
        NotchGeometry::V {
            depth_um: 6250,
            width_um: 10,
        },
    )
    .expect_err("the two V arms keep distinct mouth points");
    assert!(matches!(
        refusal,
        HpglError::InvalidNotch {
            reason: "The V mouth collapses at plotter resolution.",
            ..
        }
    ));

    drawing.pieces[0]
        .marks
        .retain(|mark| matches!(mark.kind, MarkKind::ProfileNotch(_)));
    settings.paths.notch = None;
    let open = write(&drawing, settings, NotchGeometry::Open)
        .expect("no pen needed for an omitted logical notch");
    assert!(!open.text.contains("SP3;"));
    let record = parse(&open.record).expect("record");
    let pens = record.as_object().expect("plot record")["pens"]
        .as_object()
        .expect("pens");
    assert!(!pens.contains_key("notch"));
}

#[test]
fn hpgl_checks_a_pen_only_when_it_would_emit_its_marks() {
    let settings = HpglPathSettings {
        boundaries: settings(25_400),
        notch: None,
        drill: None,
    };
    let mut piece = square("panel");
    let plot =
        write_hpgl_paths(&pattern(vec![piece.clone()]), FLAT, settings).expect("unused pens");
    let record = parse(&plot.record).expect("canonical record");
    let record = record.as_object().expect("record object");
    let pens = record["pens"].as_object().expect("used pens");
    assert!(!pens.contains_key("notch"));
    assert!(!pens.contains_key("drill"));
    piece.marks.push(Mark {
        kind: MarkKind::SlitNotch,
        at: at(-100, 1234),
        toward: at(1900, 1234),
    });
    assert_eq!(
        write_hpgl_paths(&pattern(vec![piece]), FLAT, settings),
        Err(HpglError::MissingPen("notch"))
    );
}

fn draft_settings(roll_width_um: i64, assumed_pens: bool) -> HpglDraftSettings {
    HpglDraftSettings {
        paths: HpglPathSettings {
            boundaries: settings(roll_width_um),
            notch: None,
            drill: None,
        },
        assumed_pens,
    }
}

#[test]
fn hpgl_draft_plots_piece_size_quantity_and_approval_labels_on_the_draw_pen() {
    let mut piece = square("panel");
    piece.quantity = 3;
    piece.labels.push(Text {
        at: at(6100, 8000),
        text: "Fold;SP55".to_owned(),
    });
    let drawing = pattern(vec![piece]);
    let plot =
        write_hpgl_draft(&drawing, FLAT, draft_settings(100_000, true)).expect("labelled draft");
    let (draw, cut) = plot.text.split_once("SP7;").expect("cut sequence last");
    assert!(draw.contains("SP9;LO1;SI0.2,0.3;DT;"));
    assert!(draw.contains("PU248,332;LBFold;SP55\u{3};"));
    let labels: Vec<_> = draw
        .split("LB")
        .skip(1)
        .map(|part| part.split_once('\u{3}').expect("label terminator").0)
        .collect();
    assert_eq!(
        labels,
        [
            "Fold;SP55",
            "panel  SIZE M  QTY 3",
            "DRAFT - UNAPPROVED",
            "ASSUMED PEN MAP"
        ]
    );
    assert!(cut.starts_with("PU0,0;PD1016,0,1016,1016,0,1016;"));
    let record = parse(&plot.record).expect("canonical record");
    let record = record.as_object().expect("record object");
    assert_eq!(record["approval"].as_text(), Some("unapproved"));
    assert_eq!(record["assumed_pens"], sc_store::Value::Bool(true));

    let recorded =
        write_hpgl_draft(&drawing, FLAT, draft_settings(100_000, false)).expect("recorded pens");
    assert!(!recorded.text.contains("ASSUMED PEN MAP"));
    assert!(recorded.text.contains("LBDRAFT - UNAPPROVED\u{3};"));
}

#[test]
fn hpgl_draft_refuses_label_control_bytes_and_labels_too_wide_for_the_roll() {
    let mut piece = square("panel");
    assert_eq!(
        write_hpgl_draft(
            &pattern(vec![piece.clone()]),
            FLAT,
            draft_settings(25_400, false)
        ),
        Err(HpglError::PieceTooWide("panel".to_owned()))
    );
    piece.labels.push(Text {
        at: at(1000, 2000),
        text: "Fold\u{3}SP55".to_owned(),
    });
    assert_eq!(
        write_hpgl_draft(&pattern(vec![piece]), FLAT, draft_settings(100_000, false)),
        Err(HpglError::LabelEncoding("panel".to_owned()))
    );
}
