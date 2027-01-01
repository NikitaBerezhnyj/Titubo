use titubo::track::{APRON, Kind, Piece, Track};

fn assert_continuous(track: &Track) {
    let ground = track.ground();
    let points = ground.points();
    let length: f32 = track.pieces.iter().map(|piece| piece.length).sum();

    assert!((ground.finish() - length).abs() < 1e-3);
    assert_eq!(points[0], [-APRON, 0.0]);
    assert!((points.last().unwrap()[0] - length - APRON).abs() < 1e-3);
    for pair in points.windows(2) {
        let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
        assert!(x1.is_finite() && y1.is_finite());
        assert!(x1 >= x0, "ground goes back at {x0}");
        assert_ne!(pair[0], pair[1], "empty segment at {x0}");
        if x1 == x0 {
            let riser = *Kind::StepsUp.height_range().end();
            assert!((y1 - y0).abs() <= riser + 1e-4, "wall at {x0}");
        } else {
            assert!(((y1 - y0) / (x1 - x0)).abs() < 0.7, "too steep at {x0}");
            let middle = ground.height_at((x0 + x1) / 2.0);
            assert!((middle - (y0 + y1) / 2.0).abs() < 1e-3);
        }
    }
}

#[test]
fn presets_build_a_continuous_ground() {
    for track in [Track::flat(), Track::mixed()] {
        assert!(track.pieces.iter().all(|piece| *piece == piece.clamped()));
        assert_continuous(&track);
    }
}

#[test]
fn mixed_gets_harder_with_distance() {
    let pieces = Track::mixed().pieces;
    let first = |kind| pieces.iter().position(|piece| piece.kind == kind).unwrap();
    assert_eq!(first(Kind::Flat), 0);
    let last_hill = pieces.iter().rposition(|piece| piece.kind == Kind::Hill);
    for kind in [Kind::StepsUp, Kind::StepsDown, Kind::Rubble] {
        assert!(last_hill.unwrap() < first(kind));
    }
}

#[test]
fn extreme_pieces_stay_passable_and_joined() {
    let mut pieces = Vec::new();
    for kind in Kind::ALL {
        for length in [*kind.length_range().start(), *kind.length_range().end()] {
            for height in [*kind.height_range().start(), *kind.height_range().end()] {
                pieces.push(Piece::new(kind, length, height));
            }
        }
    }
    assert_continuous(&Track { pieces });
}

#[test]
fn each_kind_ends_at_the_expected_height() {
    let end = |kind, height| {
        let track = Track {
            pieces: vec![Piece::new(kind, 8.0, height)],
        };
        let ground = track.ground();
        ground.height_at(ground.finish())
    };
    assert_eq!(end(Kind::Flat, 0.0), 0.0);
    assert!(end(Kind::Hill, 1.0).abs() < 1e-5);
    assert_eq!(end(Kind::Rubble, 0.1), 0.0);
    assert!((end(Kind::StepsUp, 0.1) - 1.0).abs() < 1e-5);
    assert!((end(Kind::StepsDown, 0.1) + 1.0).abs() < 1e-5);
}

#[test]
fn height_is_known_at_any_distance() {
    let track = Track {
        pieces: vec![Piece::new(Kind::StepsUp, 2.0, 0.1)],
    };
    let ground = track.ground();
    assert_eq!(ground.height_at(-1000.0), 0.0);
    assert!((ground.height_at(0.0) - 0.1).abs() < 1e-6);
    assert!((ground.height_at(1000.0) - 0.3).abs() < 1e-6);
}

#[test]
fn values_outside_the_limits_are_clamped() {
    let wild = Piece {
        kind: Kind::Hill,
        length: f32::MAX,
        height: f32::NAN,
    };
    let track = Track { pieces: vec![wild] };
    assert_eq!(track.ground().finish(), 20.0);
    assert!(
        track
            .ground()
            .points()
            .iter()
            .all(|point| point[1].is_finite())
    );
}

#[test]
fn building_twice_gives_the_same_ground() {
    assert_eq!(Track::mixed().ground(), Track::mixed().ground());
}
