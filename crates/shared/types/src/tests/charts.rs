//! A chart's range, its series told in numbers, and the expression an alert links to.

use crate::{ChartRange, Series, Timestamp, Trend, expression_of, tail};

fn series(points: &[(i64, f64)]) -> Series {
    Series {
        context: "elpis".into(),
        labels: vec![("pod".into(), "web-0".into())],
        points: points.to_vec(),
    }
}

#[test]
fn a_range_takes_about_three_hundred_points_whatever_its_span() {
    let hour = ChartRange::Last { seconds: 3600 };
    assert_eq!(hour.step(), 12);
    assert_eq!(hour.window(Timestamp::new(10_000)), (6400, 10_000));
    let week = ChartRange::Last {
        seconds: 7 * 86_400,
    };
    assert_eq!(week.step(), 2016);
    assert!(week.coarse(), "a week reads downsampled data");
    assert!(!hour.coarse());
    let fixed = ChartRange::Between {
        from: Timestamp::new(100),
        to: Timestamp::new(400),
    };
    assert_eq!(fixed.step(), 1);
    assert!(!fixed.live(), "a fixed window is read once");
}

#[test]
fn a_span_reads_and_writes_in_its_largest_whole_unit() {
    assert_eq!(ChartRange::parse_span("15m"), Some(900));
    assert_eq!(ChartRange::parse_span("7d"), Some(604_800));
    assert_eq!(ChartRange::parse_span("0h"), None);
    assert_eq!(ChartRange::parse_span("soon"), None);
    assert_eq!(ChartRange::short(5400), "90m");
    assert_eq!(ChartRange::short(86_400), "1d");
}

#[test]
fn a_series_tells_its_least_its_most_its_last_and_its_trend() {
    let rising = series(&[(0, 1.0), (1, 2.0), (2, 8.0), (3, 9.0)]);
    let told = rising.summary().expect("a summary");
    assert_eq!((told.min, told.max, told.last), (1.0, 9.0, 9.0));
    assert_eq!(told.trend, Trend::Rising);
    let flat = series(&[(0, 5.0), (1, 5.0)]);
    assert_eq!(flat.summary().expect("a summary").trend, Trend::Flat);
    assert!(series(&[]).summary().is_none(), "no point, nothing to tell");
    assert_eq!(rising.at(2), Some(8.0));
    assert_eq!(rising.name(), "{pod=\"web-0\"}");
}

#[test]
fn a_tail_adds_the_new_points_and_drops_those_out_of_the_range() {
    let held = vec![series(&[(10, 1.0), (20, 2.0), (30, 3.0)])];
    let read = vec![series(&[(30, 3.5), (40, 4.0)])];
    let merged = tail(&held, read, 20);
    assert_eq!(merged[0].points, [(20, 2.0), (30, 3.5), (40, 4.0)]);
}

#[test]
fn an_alert_s_graph_link_gives_up_its_expression() {
    let url =
        "https://thanos.example.com/graph?g0.expr=increase%28restarts%5B1h%5D%29+%3E+3&g0.tab=1";
    assert_eq!(
        expression_of(url).as_deref(),
        Some("increase(restarts[1h]) > 3")
    );
    assert_eq!(expression_of("https://thanos.example.com/graph"), None);
    assert_eq!(expression_of("https://x/graph?g0.expr=&g0.tab=1"), None);
}

#[test]
fn a_series_the_tail_no_longer_returns_keeps_its_points_in_the_range() {
    let replaced = Series {
        labels: vec![("pod".into(), "web-1".into())],
        ..series(&[(100, 5.0), (200, 6.0)])
    };
    let held = [series(&[(100, 1.0), (200, 2.0)]), replaced];
    let kept = tail(&held, vec![series(&[(300, 3.0)])], 150);
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].points, [(200, 2.0), (300, 3.0)]);
    assert_eq!(kept[1].points, [(200, 6.0)]);
    assert_eq!(
        tail(&held[1..], Vec::new(), 250),
        [],
        "past the range, it goes"
    );
}

#[test]
fn a_span_too_long_to_count_is_refused() {
    assert_eq!(ChartRange::parse_span("2h"), Some(7200));
    assert_eq!(ChartRange::parse_span("999999999999999999d"), None);
}

fn at(x: u8, y: u16, w: u8, h: u8) -> crate::Place {
    crate::Place { x, y, w, h }
}

#[test]
fn cards_rise_to_fill_the_gap_above_them() {
    let cards = [
        (1, at(0, 0, 6, 10)),
        (2, at(6, 30, 6, 10)),
        (3, at(0, 40, 12, 8)),
    ];
    let settled = crate::grid::settled(&cards);
    assert_eq!(
        settled,
        [
            (1, at(0, 0, 6, 10)),
            (2, at(6, 0, 6, 10)),
            (3, at(0, 10, 12, 8))
        ]
    );
}

#[test]
fn a_card_dropped_on_another_takes_its_place_and_the_other_moves_aside() {
    let cards = [(1, at(0, 0, 12, 10)), (2, at(0, 10, 12, 10))];
    let down = crate::grid::moved(&cards, 1, at(0, 12, 12, 10));
    assert_eq!(down, [(2, at(0, 0, 12, 10)), (1, at(0, 10, 12, 10))]);
    let up = crate::grid::moved(&down, 1, at(0, 0, 12, 10));
    assert_eq!(up, cards);
    let beside = crate::grid::moved(&cards, 2, at(9, 0, 6, 10));
    assert_eq!(
        beside,
        [(2, at(6, 0, 6, 10)), (1, at(0, 10, 12, 10))],
        "kept in the grid, the card it landed on below it"
    );
}

#[test]
fn a_card_grows_and_pushes_the_cards_under_it_down() {
    let cards = [
        (1, at(0, 0, 6, 10)),
        (2, at(0, 10, 6, 10)),
        (3, at(6, 0, 6, 10)),
    ];
    let grown = crate::grid::moved(&cards, 1, at(0, 0, 12, 16));
    assert_eq!(grown[0], (1, at(0, 0, 12, 16)));
    assert!(
        grown.iter().all(|(id, one)| *id == 1 || one.y >= 16),
        "{grown:?}"
    );
    let shrunk = crate::grid::moved(&cards, 1, at(0, 0, 1, 1));
    assert_eq!(
        shrunk[0].1,
        at(0, 0, 3, 8),
        "never smaller than the least card"
    );
}

#[test]
fn a_new_card_takes_the_first_free_cells() {
    let cards = [(1, at(0, 0, 6, 14))];
    assert_eq!(crate::grid::free(&cards, (6, 14)), at(6, 0, 6, 14));
    let full = [(1, at(0, 0, 12, 14))];
    assert_eq!(crate::grid::free(&full, (6, 14)), at(0, 14, 6, 14));
}
