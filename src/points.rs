use std::collections::BTreeSet;
use std::fmt;
use std::fmt::Write;
use std::io::Cursor;

use png::{BitDepth, ColorType, Decoder, Encoder, Transformations};
use sha2::{Digest, Sha256};

use crate::place::Place;

pub const SIDE_OF_A_SQUARE: u32 = 24;

const AROUND_A_PART: i64 = 48;

const HIGHEST_CUT: i64 = 700;

const MOST_STEPS_THAT_ARE_NONE: u8 = 8;

const SQUARES_FROM_ONE_TO_A_NEAR_ONE: i64 = 2;

type Point = [u8; 3];

const UNCHANGED: Point = [255; 3];

const BEYOND: Point = [0; 3];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Picture {
    width: u32,
    rows: Vec<Vec<Point>>,
}

#[derive(Debug)]
pub enum Failure {
    NotRead(png::DecodingError),
    NotWritten(png::EncodingError),
    TooLarge,
    Colors(ColorType),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(cause) => write!(formatter, "a picture cannot be read: {cause}"),
            Self::NotWritten(cause) => write!(formatter, "a picture cannot be written: {cause}"),
            Self::TooLarge => formatter.write_str("a picture is too large"),
            Self::Colors(colors) => write!(formatter, "a picture has the colors {colors:?}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Square {
    row: i64,
    column: i64,
}

impl Square {
    fn is_near(self, other: Self) -> bool {
        (self.row - other.row).abs() <= SQUARES_FROM_ONE_TO_A_NEAR_ONE
            && (self.column - other.column).abs() <= SQUARES_FROM_ONE_TO_A_NEAR_ONE
    }
}

pub type Squares = BTreeSet<Square>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Size {
    pub width: i64,
    pub height: i64,
}

impl Size {
    pub fn around(one: &Picture, other: &Picture) -> Self {
        let (one, other) = (one.size(), other.size());
        Self {
            width: one.width.max(other.width),
            height: one.height.max(other.height),
        }
    }
}

pub fn width_of(bytes: &[u8]) -> Result<u32, Failure> {
    let reader = Decoder::new(Cursor::new(bytes)).read_info();
    let reader = reader.map_err(Failure::NotRead)?;
    Ok(reader.info().width)
}

impl Picture {
    pub fn read(bytes: &[u8]) -> Result<Self, Failure> {
        let mut decoder = Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(Failure::NotRead)?;
        let mut buffer = vec![0; reader.output_buffer_size().ok_or(Failure::TooLarge)?];
        let frame = reader.next_frame(&mut buffer).map_err(Failure::NotRead)?;
        let lines = buffer.chunks_exact(frame.line_size);
        let rows = match frame.color_type {
            ColorType::Rgb => lines.map(|line| line.as_chunks().0.to_vec()).collect(),
            ColorType::Rgba => lines
                .map(|line| {
                    let points = line.as_chunks().0.iter();
                    points
                        .map(|[red, green, blue, _]| [*red, *green, *blue])
                        .collect()
                })
                .collect(),
            ColorType::Grayscale | ColorType::GrayscaleAlpha | ColorType::Indexed => {
                return Err(Failure::Colors(frame.color_type));
            }
        };
        Ok(Self {
            width: frame.width,
            rows,
        })
    }

    pub fn size(&self) -> Size {
        Size {
            width: i64::from(self.width),
            height: (0..)
                .zip(&self.rows)
                .map(|(row, _)| row + 1)
                .last()
                .unwrap_or(0),
        }
    }

    pub fn shows_one_color(&self) -> bool {
        let first = self.rows.first().and_then(|row| row.first());
        self.rows.iter().flatten().all(|point| Some(point) == first)
    }

    pub fn written(&self) -> Result<Vec<u8>, Failure> {
        let points = self
            .rows
            .iter()
            .flatten()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        let height = u32::try_from(self.size().height).map_err(Failure::too_large)?;
        written_as((self.width, height), ColorType::Rgb, &points)
    }

    pub fn cut_out(&self, place: &Place) -> Result<Vec<u8>, Failure> {
        let width = u32::try_from(place.width).map_err(Failure::too_large)?;
        let height = u32::try_from(place.height).map_err(Failure::too_large)?;
        let mut points = Vec::new();
        for point in self.points_in(place) {
            points.extend(point.map_or([0; 4], |[red, green, blue]| [red, green, blue, u8::MAX]));
        }
        written_as((width, height), ColorType::Rgba, &points)
    }

    fn points_in(&self, place: &Place) -> Vec<Option<Point>> {
        let across = span_of(place.left, place.width);
        let down = span_of(place.top, place.height);
        down.flat_map(|row| {
            let row = row.and_then(|row| self.rows.get(row));
            across
                .clone()
                .map(move |column| row.and_then(|row| row.get(column?)).copied())
        })
        .collect()
    }
}

impl Failure {
    fn too_large(_: std::num::TryFromIntError) -> Self {
        Self::TooLarge
    }
}

fn span_of(start: i64, length: i64) -> impl Iterator<Item = Option<usize>> + Clone {
    (start..start + length).map(|at| usize::try_from(at).ok())
}

fn written_as(size: (u32, u32), colors: ColorType, points: &[u8]) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, size.0, size.1);
    encoder.set_color(colors);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(Failure::NotWritten)?;
    writer
        .write_image_data(points)
        .map_err(Failure::NotWritten)?;
    writer.finish().map_err(Failure::NotWritten)?;
    Ok(bytes)
}

fn steps_between(one: Option<&Point>, other: Option<&Point>) -> u8 {
    match (one, other) {
        (Some(one), Some(other)) => one
            .iter()
            .zip(other)
            .map(|(one, other)| one.abs_diff(*other))
            .max()
            .unwrap_or(0),
        (None, None) => 0,
        (Some(_), None) | (None, Some(_)) => u8::MAX,
    }
}

#[derive(Clone, Copy, Default)]
struct Tally {
    differing: u32,
    most_steps: u8,
}

fn add_the_row(tallies: &mut [Tally], one: &[Point], other: &[Point]) {
    if one == other {
        return;
    }
    let longest = one.len().max(other.len());
    let mut points = (0..longest).map(|column| steps_between(one.get(column), other.get(column)));
    for tally in tallies {
        for steps in points.by_ref().take(24).filter(|steps| *steps > 0) {
            tally.differing += 1;
            tally.most_steps = tally.most_steps.max(steps);
        }
    }
}

pub fn squares_that_differ(one: &Picture, other: &Picture) -> Squares {
    let size = Size::around(one, other);
    let in_a_square = i64::from(SIDE_OF_A_SQUARE);
    let columns = (0..size.width).step_by(24).count();
    let half = SIDE_OF_A_SQUARE * SIDE_OF_A_SQUARE / 2;
    let mut squares = Squares::new();
    for (row, top) in (0..).zip((0..size.height).step_by(24)) {
        let mut tallies = vec![Tally::default(); columns];
        for line in
            (top..size.height.min(top + in_a_square)).filter_map(|line| usize::try_from(line).ok())
        {
            add_the_row(&mut tallies, one.row(line), other.row(line));
        }
        for (column, tally) in (0..).zip(tallies) {
            let is_whole =
                (column + 1) * in_a_square <= size.width && top + in_a_square <= size.height;
            if tally.most_steps > MOST_STEPS_THAT_ARE_NONE || (is_whole && tally.differing > half) {
                squares.insert(Square { row, column });
            }
        }
    }
    squares
}

fn place_of(together: &[Square], size: Size) -> Option<Place> {
    let in_a_square = i64::from(SIDE_OF_A_SQUARE);
    let rows = || together.iter().map(|square| square.row);
    let columns = || together.iter().map(|square| square.column);
    let (top, left) = (rows().min()? * in_a_square, columns().min()? * in_a_square);
    Some(Place {
        top,
        left,
        width: size.width.min((columns().max()? + 1) * in_a_square) - left,
        height: size.height.min((rows().max()? + 1) * in_a_square) - top,
    })
}

pub fn parts_of(squares: &Squares, size: Size) -> Vec<Place> {
    let mut left = squares.clone();
    let mut places = Vec::new();
    while let Some(start) = left.pop_first() {
        let mut together = vec![start];
        let mut waiting = vec![start];
        while let Some(square) = waiting.pop() {
            let reach = SQUARES_FROM_ONE_TO_A_NEAR_ONE;
            let first = Square {
                row: square.row - reach,
                column: i64::MIN,
            };
            let last = Square {
                row: square.row + reach,
                column: i64::MAX,
            };
            let near = left.range(first..=last).copied();
            let near = near
                .filter(|other| square.is_near(*other))
                .collect::<Vec<_>>();
            for other in near {
                left.remove(&other);
                together.push(other);
                waiting.push(other);
            }
        }
        places.extend(place_of(&together, size));
    }
    places
}

pub fn what_differs_in(place: &Place, (before, after): (&Picture, &Picture)) -> Place {
    let across = (place.left, place.right());
    let mut differing = None::<Place>;
    for row in place.top..place.foot() {
        let spans = (before.span(row, across), after.span(row, across));
        if let (Some(one), Some(other)) = spans
            && one == other
        {
            continue;
        }
        for column in place.left..place.right() {
            if before.point_at((row, column)) != after.point_at((row, column)) {
                let point = Place {
                    top: row,
                    left: column,
                    width: 1,
                    height: 1,
                };
                differing = Some(differing.map_or(point, |found| found.joined(&point)));
            }
        }
    }
    differing.unwrap_or(*place)
}

pub struct Answered {
    pub corner: Place,
    pub rest: Picture,
    pub under: Picture,
}

impl Answered {
    fn reach(&self) -> Option<Place> {
        if self.rest == self.under {
            return None;
        }
        let Size { width, height } = Size::around(&self.rest, &self.under);
        let whole = Place {
            top: 0,
            left: 0,
            width,
            height,
        };
        let place = what_differs_in(&whole, (&self.rest, &self.under));
        Some(Place {
            top: place.top - self.corner.top,
            left: place.left - self.corner.left,
            ..place
        })
    }

    fn under_where_it_changed(&self, (top, left): (i64, i64)) -> (bool, Option<Point>) {
        let at = (top + self.corner.top, left + self.corner.left);
        let under = self.under.point_at(at);
        (under != self.rest.point_at(at), under)
    }
}

impl Picture {
    fn point_at(&self, (top, left): (i64, i64)) -> Option<Point> {
        let (row, column) = (usize::try_from(top).ok()?, usize::try_from(left).ok()?);
        self.rows.get(row)?.get(column).copied()
    }

    fn row(&self, line: usize) -> &[Point] {
        self.rows.get(line).map_or(&[], Vec::as_slice)
    }

    fn span(&self, row: i64, (left, right): (i64, i64)) -> Option<&[Point]> {
        let row = self.rows.get(usize::try_from(row).ok()?)?;
        row.get(usize::try_from(left).ok()?..usize::try_from(right).ok()?)
    }
}

pub fn frame_of(all: &[&Answered]) -> Option<Place> {
    let reaches = all.iter().filter_map(|one| one.reach());
    reaches.reduce(|one, other| one.joined(&other))
}

fn masked((one, other): (&Answered, &Answered), frame: &Place) -> Result<Masked, Failure> {
    let width = u32::try_from(frame.width).map_err(Failure::too_large)?;
    let mut masked = Masked {
        one: Picture {
            width,
            rows: Vec::new(),
        },
        other: Picture {
            width,
            rows: Vec::new(),
        },
    };
    for top in frame.top..frame.foot() {
        let (mut of_one, mut of_the_other) = (Vec::new(), Vec::new());
        for left in frame.left..frame.right() {
            let (one_changed, under_one) = one.under_where_it_changed((top, left));
            let (other_changed, under_other) = other.under_where_it_changed((top, left));
            let shown = if one_changed || other_changed {
                (under_one.unwrap_or(BEYOND), under_other.unwrap_or(BEYOND))
            } else {
                (UNCHANGED, UNCHANGED)
            };
            of_one.push(shown.0);
            of_the_other.push(shown.1);
        }
        masked.one.rows.push(of_one);
        masked.other.rows.push(of_the_other);
    }
    Ok(masked)
}

struct Masked {
    one: Picture,
    other: Picture,
}

fn squares_under_the_pointer(
    pair: (&Answered, &Answered),
    frame: &Place,
) -> Result<Squares, Failure> {
    let Masked { one, other } = masked(pair, frame)?;
    Ok(squares_that_differ(&one, &other))
}

fn look_under_the_pointer(pair: (&Answered, &Answered), frame: &Place) -> Result<String, Failure> {
    let Masked { one, other } = masked(pair, frame)?;
    let whole = Place {
        top: 0,
        left: 0,
        ..*frame
    };
    let look = look_of(&whole, &one, &other);
    Ok(format!("{} {} {look}", frame.top, frame.left))
}

pub fn differ_under_the_pointer(pair: (&Answered, &Answered)) -> Result<bool, Failure> {
    let Some(frame) = frame_of(&[pair.0, pair.1]) else {
        return Ok(false);
    };
    Ok(!squares_under_the_pointer(pair, &frame)?.is_empty())
}

pub struct Difference {
    pub part: Place,
    pub look: String,
}

#[derive(Default)]
pub struct Verdict {
    pub difference: Option<Difference>,
    pub unsteady: Vec<Place>,
}

pub fn verdict_under_the_pointer(
    second: (&Answered, &Answered),
    third: (&Answered, &Answered),
) -> Result<Verdict, Failure> {
    let Some(frame) = frame_of(&[second.0, second.1, third.0, third.1]) else {
        return Ok(Verdict::default());
    };
    let corner = third.1.corner;
    let on_the_screen = |place: Place| Place {
        top: place.top + frame.top + corner.top,
        left: place.left + frame.left + corner.left,
        ..place
    };
    let mut unsteady = squares_under_the_pointer((second.0, third.0), &frame)?;
    unsteady.extend(squares_under_the_pointer((second.1, third.1), &frame)?);
    let between = squares_under_the_pointer(third, &frame)?;
    let size = Size {
        width: frame.width,
        height: frame.height,
    };
    let mut verdict = Verdict {
        difference: None,
        unsteady: parts_of(&unsteady, size)
            .into_iter()
            .map(on_the_screen)
            .collect(),
    };
    if between.difference(&unsteady).next().is_none() {
        return Ok(verdict);
    }
    let told = frame_of(&[third.0, third.1]).unwrap_or(frame);
    let part = Place {
        top: told.top + corner.top,
        left: told.left + corner.left,
        ..told
    };
    verdict.difference = Some(Difference {
        part: part.joined(&corner),
        look: look_under_the_pointer(third, &told)?,
    });
    Ok(verdict)
}

pub fn look_of(place: &Place, before: &Picture, after: &Picture) -> String {
    let mut digest = Sha256::new();
    for picture in [before, after] {
        for point in picture.points_in(place) {
            digest.update(point.map_or([0; 4], |[red, green, blue]| [1, red, green, blue]));
        }
    }
    let mut look = place.width.to_string();
    for byte in digest.finalize() {
        if write!(look, " {byte:x}").is_err() {
            break;
        }
    }
    look
}

pub struct Cut {
    pub place: Place,
    pub holds_the_part: bool,
}

pub fn cut_around(part: &Place, size: Size) -> Cut {
    let left = (part.left - AROUND_A_PART).max(0);
    let top = (part.top - AROUND_A_PART).max(0);
    let foot = (part.foot() + AROUND_A_PART).min(size.height);
    let place = Place {
        top,
        left,
        width: (part.right() + AROUND_A_PART).min(size.width) - left,
        height: (foot - top).min(HIGHEST_CUT),
    };
    Cut {
        holds_the_part: place.foot() >= part.foot(),
        place,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Answered, Failure, Picture, Place, Point, Size, cut_around, differ_under_the_pointer,
        look_of, parts_of, squares_that_differ, verdict_under_the_pointer, what_differs_in,
    };

    const WHITE: Point = [255; 3];

    fn white(width: u32, height: usize) -> Picture {
        let row = vec![WHITE; usize::try_from(width).unwrap()];
        Picture {
            width,
            rows: vec![row; height],
        }
    }

    fn painted(picture: &Picture, place: Place, color: Point) -> Picture {
        let mut picture = picture.clone();
        for row in place.top..place.foot() {
            for column in place.left..place.right() {
                let row = &mut picture.rows[usize::try_from(row).unwrap()];
                row[usize::try_from(column).unwrap()] = color;
            }
        }
        picture
    }

    fn at((top, left): (i64, i64), (width, height): (i64, i64)) -> Place {
        Place {
            top,
            left,
            width,
            height,
        }
    }

    fn parts_between(one: &Picture, other: &Picture) -> Vec<Place> {
        parts_of(&squares_that_differ(one, other), Size::around(one, other))
    }

    #[test]
    fn the_points_that_differ_in_a_part_are_found_in_their_exact_box() {
        let before = white(96, 96);
        let after = painted(&before, at((30, 26), (3, 2)), [0; 3]);
        let after = painted(&after, at((40, 50), (1, 1)), [0; 3]);
        let part = at((24, 24), (48, 48));
        assert_eq!(
            what_differs_in(&part, (&before, &after)),
            at((30, 26), (25, 11))
        );
        assert_eq!(what_differs_in(&part, (&before, &before)), part);
    }

    #[test]
    fn a_failure_of_a_picture_is_told_in_words() {
        assert_eq!(Failure::TooLarge.to_string(), "a picture is too large");
    }

    #[test]
    fn a_thin_line_changes_by_more_than_8_steps_of_one_color() {
        let before = white(240, 240);
        let line = at((100, 0), (240, 1));
        for (color, parts) in [
            ([247; 3], 0),
            ([246, 255, 255], 1),
            ([255, 246, 255], 1),
            ([255, 255, 246], 1),
        ] {
            let after = painted(&before, line, color);
            assert_eq!(parts_between(&before, &after).len(), parts, "{color:?}");
            assert_eq!(parts_between(&after, &before).len(), parts, "{color:?}");
        }
    }

    #[test]
    fn faint_points_change_a_square_when_they_are_more_than_half_of_it() {
        let before = white(48, 48);
        let half = painted(&before, at((24, 24), (24, 12)), [254; 3]);
        assert_eq!(parts_between(&before, &half), []);
        let more = painted(&half, at((36, 24), (1, 1)), [254; 3]);
        assert_eq!(parts_between(&before, &more), [at((24, 24), (24, 24))]);
    }

    #[test]
    fn faint_points_of_a_square_that_the_edge_cuts_are_no_change() {
        for size in [(34, 24), (24, 34), (44, 24), (24, 44)] {
            let before = white(size.0, size.1);
            let whole = before.size();
            let faint = painted(&before, at((0, 0), (whole.width, whole.height)), [254; 3]);
            assert_eq!(
                parts_between(&before, &faint),
                [at((0, 0), (24, 24))],
                "{size:?}"
            );
        }
    }

    #[test]
    fn what_a_larger_picture_has_more_is_a_change() {
        let before = white(48, 1000);
        let after = white(48, 1100);
        assert_eq!(parts_between(&before, &after), [at((984, 0), (48, 116))]);
        assert_eq!(parts_between(&after, &before), [at((984, 0), (48, 116))]);
        assert_eq!(
            parts_between(&white(48, 24), &white(96, 24)),
            [at((0, 48), (48, 24))]
        );
    }

    #[test]
    fn squares_with_one_between_make_one_part_and_with_two_they_make_two() {
        let before = white(240, 240);
        let first = painted(&before, at((0, 0), (1, 1)), [0; 3]);
        for (other, parts) in [
            (at((0, 48), (1, 1)), 1),
            (at((0, 72), (1, 1)), 2),
            (at((48, 0), (1, 1)), 1),
            (at((72, 0), (1, 1)), 2),
            (at((48, 48), (1, 1)), 1),
        ] {
            let after = painted(&first, other, [0; 3]);
            assert_eq!(parts_between(&before, &after).len(), parts, "{other:?}");
        }
        let left = painted(&before, at((0, 96), (1, 1)), [0; 3]);
        let below_on_the_left = painted(&left, at((48, 48), (1, 1)), [0; 3]);
        assert_eq!(
            parts_between(&before, &below_on_the_left),
            [at((0, 48), (72, 72))]
        );
    }

    #[test]
    fn a_part_holds_its_squares_as_far_as_the_picture_goes() {
        let before = white(100, 100);
        let after = painted(&before, at((99, 99), (1, 1)), [0; 3]);
        assert_eq!(parts_between(&before, &after), [at((96, 96), (4, 4))]);
    }

    #[test]
    fn the_look_of_a_part_is_the_same_at_another_place_and_another_with_another_point() {
        let before = white(240, 240);
        let after = painted(&before, at((30, 30), (5, 5)), [0; 3]);
        let moved = painted(&before, at((150, 102), (5, 5)), [0; 3]);
        let other = painted(&after, at((40, 40), (1, 1)), [1; 3]);
        let one = look_of(&at((24, 24), (24, 24)), &before, &after);
        assert_eq!(one, look_of(&at((144, 96), (24, 24)), &before, &moved));
        assert_ne!(one, look_of(&at((24, 24), (24, 24)), &before, &other));
        assert_ne!(one, look_of(&at((24, 24), (24, 24)), &after, &before));
        let wide = look_of(&at((0, 0), (48, 24)), &before, &before);
        assert_ne!(wide, look_of(&at((0, 0), (24, 48)), &before, &before));
        let beyond = look_of(&at((0, 0), (24, 24)), &white(24, 12), &before);
        assert_ne!(
            beyond,
            look_of(
                &at((0, 0), (24, 24)),
                &painted(&before, at((12, 0), (24, 12)), [0; 3]),
                &before
            )
        );
    }

    #[test]
    fn a_cut_holds_a_part_with_48_pixels_around_it() {
        let size = Size {
            width: 1440,
            height: 4000,
        };
        let cut = cut_around(&at((504, 600), (96, 24)), size);
        assert_eq!(cut.place, at((456, 552), (192, 120)));
        assert!(cut.holds_the_part);
    }

    #[test]
    fn a_cut_ends_at_the_edges_of_the_picture() {
        let size = Size {
            width: 100,
            height: 100,
        };
        assert_eq!(
            cut_around(&at((0, 0), (24, 24)), size).place,
            at((0, 0), (72, 72))
        );
        assert_eq!(
            cut_around(&at((72, 72), (28, 28)), size).place,
            at((24, 24), (76, 76))
        );
    }

    #[test]
    fn a_cut_of_a_high_part_is_700_pixels_high_and_does_not_hold_it() {
        let size = Size {
            width: 1440,
            height: 4000,
        };
        let cut = cut_around(&at((504, 0), (96, 1488)), size);
        assert_eq!((cut.place.top, cut.place.height), (456, 700));
        assert!(!cut.holds_the_part);
        assert!(cut_around(&at((504, 0), (96, 652)), size).holds_the_part);
        assert!(!cut_around(&at((504, 0), (96, 653)), size).holds_the_part);
    }

    #[test]
    fn a_picture_is_read_as_it_was_written() {
        let picture = painted(&white(30, 20), at((3, 4), (5, 6)), [1, 2, 3]);
        assert_eq!(Picture::read(&picture.written().unwrap()).unwrap(), picture);
        assert!(Picture::read(b"no picture").is_err());
    }

    #[test]
    fn a_cut_is_transparent_where_the_picture_does_not_reach() {
        let cut = white(10, 10).cut_out(&at((8, 8), (4, 4))).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(cut))
            .read_info()
            .unwrap();
        let mut points = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut points).unwrap();
        assert_eq!((frame.width, frame.height), (4, 4));
        let seen = points
            .as_chunks::<4>()
            .0
            .iter()
            .map(|[_, _, _, seen]| *seen)
            .collect::<Vec<_>>();
        assert_eq!(
            seen,
            [255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(points[..4], [255; 4]);
    }

    #[test]
    fn a_picture_shows_one_color_until_one_point_has_another() {
        let picture = white(30, 20);
        assert!(picture.shows_one_color());
        assert!(!painted(&picture, at((19, 29), (1, 1)), [254; 3]).shows_one_color());
    }

    const RED: Point = [255, 0, 0];

    const BLUE: Point = [0, 0, 255];

    fn answered(corner: Place, (rest, color): (&Picture, Option<Point>)) -> Answered {
        let pointed = at((corner.top + 10, corner.left + 10), (10, 10));
        Answered {
            corner,
            rest: rest.clone(),
            under: color.map_or_else(|| rest.clone(), |color| painted(rest, pointed, color)),
        }
    }

    #[test]
    fn the_points_that_the_pointer_changes_are_counted_from_the_corner_of_the_element() {
        let rest = white(240, 240);
        let other_rest = painted(&rest, at((0, 0), (240, 2)), [0; 3]);
        let near = answered(at((0, 0), (48, 48)), (&rest, Some(RED)));
        let far = answered(at((100, 120), (48, 48)), (&other_rest, Some(RED)));
        assert!(!differ_under_the_pointer((&near, &far)).unwrap());
        let other = answered(at((100, 120), (48, 48)), (&other_rest, Some(BLUE)));
        assert!(differ_under_the_pointer((&near, &other)).unwrap());
        let none = answered(at((100, 120), (48, 48)), (&other_rest, None));
        assert!(differ_under_the_pointer((&near, &none)).unwrap());
        assert!(!differ_under_the_pointer((&none, &none)).unwrap());
    }

    #[test]
    fn a_difference_under_the_pointer_that_both_loads_show_is_told_with_its_part_on_the_screen() {
        let rest = white(240, 240);
        let corner = at((100, 120), (48, 48));
        let before = answered(at((0, 0), (48, 48)), (&rest, Some(RED)));
        let after = answered(corner, (&rest, Some(BLUE)));
        let verdict = verdict_under_the_pointer((&before, &after), (&before, &after)).unwrap();
        assert_eq!(verdict.unsteady, []);
        let difference = verdict.difference.unwrap();
        assert_eq!(difference.part, corner);
        let elsewhere = answered(at((0, 40), (48, 48)), (&rest, Some(BLUE)));
        let other = verdict_under_the_pointer((&before, &elsewhere), (&before, &elsewhere));
        assert_eq!(other.unwrap().difference.unwrap().look, difference.look);
        let green = answered(corner, (&rest, Some([0, 255, 0])));
        let another = verdict_under_the_pointer((&before, &green), (&before, &green));
        assert_ne!(another.unwrap().difference.unwrap().look, difference.look);
    }

    #[test]
    fn a_difference_under_the_pointer_that_one_build_draws_at_one_load_is_unsteady() {
        let rest = white(240, 240);
        let corner = at((100, 120), (48, 48));
        let before = answered(at((0, 0), (48, 48)), (&rest, Some(RED)));
        let after = answered(corner, (&rest, Some(BLUE)));
        let again = answered(corner, (&rest, Some(RED)));
        let verdict = verdict_under_the_pointer((&before, &after), (&before, &again)).unwrap();
        assert!(verdict.difference.is_none());
        assert_eq!(verdict.unsteady, [at((110, 130), (10, 10))]);
        let still = verdict_under_the_pointer((&before, &again), (&before, &again)).unwrap();
        assert!(still.difference.is_none() && still.unsteady.is_empty());
    }
}
