use std::ops::Range;

use serde::Serialize;

const PARTICLES_OF_ONE_USE: [&[&str]; 10] = [
    &["은", "는"],
    &["이", "가"],
    &["을", "를"],
    &["과", "와"],
    &["의"],
    &["에서"],
    &["에"],
    &["으로", "로"],
    &["도"],
    &["만"],
];

#[derive(Debug, Eq, PartialEq)]
pub struct Run {
    pub before: Range<usize>,
    pub after: Range<usize>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ChangedWord {
    pub before: Option<String>,
    pub after: Option<String>,
}

pub fn words_of(text: &str) -> Vec<&str> {
    text.split(' ').filter(|word| !word.is_empty()).collect()
}

struct CommonWords {
    counts: Vec<Vec<u32>>,
}

impl CommonWords {
    fn of(before: &[&str], after: &[&str]) -> Self {
        let mut below = vec![0; after.len() + 1];
        let mut counts = vec![below.clone()];
        for word in before.iter().rev() {
            let mut row = vec![0];
            let next = below.iter().rev().zip(below.iter().rev().skip(1));
            for (other, (diagonal, under)) in after.iter().rev().zip(next) {
                let beside = row.last().copied().unwrap_or(0);
                row.push(if word == other {
                    diagonal + 1
                } else {
                    beside.max(*under)
                });
            }
            row.reverse();
            counts.push(row.clone());
            below = row;
        }
        counts.reverse();
        Self { counts }
    }

    fn after(&self, row: usize, column: usize) -> u32 {
        let count = self.counts.get(row).and_then(|row| row.get(column));
        count.copied().unwrap_or(0)
    }
}

pub fn runs_that_changed(before: &[&str], after: &[&str]) -> Vec<Run> {
    let common = CommonWords::of(before, after);
    let mut runs = Vec::new();
    let (mut row, mut column) = (0, 0);
    let mut start = (0, 0);
    while row < before.len() || column < after.len() {
        if before.get(row).is_some() && before.get(row) == after.get(column) {
            runs.push(Run {
                before: start.0..row,
                after: start.1..column,
            });
            (row, column) = (row + 1, column + 1);
            start = (row, column);
        } else if row < before.len()
            && common.after(row + 1, column) >= common.after(row, column + 1)
        {
            row += 1;
        } else {
            column += 1;
        }
    }
    runs.push(Run {
        before: start.0..row,
        after: start.1..column,
    });
    runs.retain(|run| !run.before.is_empty() || !run.after.is_empty());
    runs
}

fn without_signs(word: &str) -> &str {
    let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric());
    if bare.is_empty() { word } else { bare }
}

fn stem_of(word: &str, particles: &[&str]) -> Option<String> {
    let mut stems = particles
        .iter()
        .filter_map(|particle| word.strip_suffix(particle));
    stems
        .next()
        .filter(|stem| !stem.is_empty())
        .map(str::to_string)
}

fn became(before: &str, after: &str) -> ChangedWord {
    let (bare_before, bare_after) = (without_signs(before), without_signs(after));
    let (before, after) = if bare_before == bare_after {
        (before, after)
    } else {
        (bare_before, bare_after)
    };
    let stems = PARTICLES_OF_ONE_USE
        .iter()
        .find_map(|particles| stem_of(before, particles).zip(stem_of(after, particles)))
        .filter(|(before, after)| before != after);
    let (before, after) = stems.unwrap_or_else(|| (before.to_string(), after.to_string()));
    ChangedWord {
        before: Some(before),
        after: Some(after),
    }
}

pub fn changed_words(before: &str, after: &str) -> Vec<ChangedWord> {
    let (before, after) = (words_of(before), words_of(after));
    let mut changed = Vec::new();
    for run in runs_that_changed(&before, &after) {
        let gone = before.get(run.before).unwrap_or_default();
        let new = after.get(run.after).unwrap_or_default();
        if gone.len() == new.len() {
            changed.extend(gone.iter().zip(new).map(|(gone, new)| became(gone, new)));
        } else if gone.is_empty() {
            changed.extend(new.iter().map(|word| ChangedWord {
                before: None,
                after: Some(without_signs(word).to_string()),
            }));
        } else if new.is_empty() {
            changed.extend(gone.iter().map(|word| ChangedWord {
                before: Some(without_signs(word).to_string()),
                after: None,
            }));
        } else {
            changed.push(became(&gone.join(" "), &new.join(" ")));
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::{PARTICLES_OF_ONE_USE, changed_words, runs_that_changed, words_of};

    fn pairs(before: &str, after: &str) -> Vec<(String, String)> {
        let side = |word: Option<String>| word.unwrap_or_default();
        changed_words(before, after)
            .into_iter()
            .map(|word| (side(word.before), side(word.after)))
            .collect()
    }

    fn pair(before: &str, after: &str) -> Vec<(String, String)> {
        vec![(before.to_string(), after.to_string())]
    }

    #[test]
    fn the_words_that_stayed_stand_in_no_run() {
        for (before, after, runs) in [
            (
                "행사나 새 상품 알리기",
                "행사나 새 제품 알리기",
                vec![(2..3, 2..3)],
            ),
            ("Tell", "Tell them now", vec![(1..1, 1..3)]),
            ("Tell them now", "now", vec![(0..2, 0..0)]),
            ("a b c d", "x b c y z", vec![(0..1, 0..1), (3..4, 3..5)]),
            ("a b", "b a", vec![(0..1, 0..0), (2..2, 1..2)]),
            ("a b c", "c a b", vec![(0..0, 0..1), (2..3, 3..3)]),
            ("", "a", vec![(0..0, 0..1)]),
            ("a", "", vec![(0..1, 0..0)]),
            ("a", "a", vec![]),
            ("a", "x a", vec![(0..0, 0..1)]),
            ("a b c", "a", vec![(1..3, 1..1)]),
        ] {
            let found = runs_that_changed(&words_of(before), &words_of(after));
            let found = found.into_iter().map(|run| (run.before, run.after));
            assert_eq!(found.collect::<Vec<_>>(), runs, "{before} / {after}");
        }
    }

    #[test]
    fn words_become_each_other_one_by_one_when_as_many_stand_on_both_sides() {
        assert_eq!(
            pairs("red pen here", "blue ink here"),
            [pair("red", "blue"), pair("pen", "ink")].concat()
        );
        assert_eq!(pairs("a red pen", "a pencil"), pair("red pen", "pencil"));
    }

    #[test]
    fn a_word_without_another_in_its_place_is_added_or_taken_out() {
        assert_eq!(
            pairs("Tell", "Tell them now!"),
            [pair("", "them"), pair("", "now")].concat()
        );
        assert_eq!(
            pairs("free (pens)", "pens free"),
            [pair("", "pens"), pair("pens", "")].concat()
        );
    }

    #[test]
    fn each_particle_is_taken_off_where_both_words_end_in_one_of_its_use() {
        for particles in PARTICLES_OF_ONE_USE {
            for before in particles {
                for after in particles {
                    let found = pairs(&format!("상품{before}"), &format!("제품{after}"));
                    assert_eq!(found, pair("상품", "제품"), "{before} {after}");
                }
            }
        }
        assert_eq!(pairs("사과를", "귤을"), pair("사과", "귤"));
    }

    #[test]
    fn a_particle_stays_where_the_other_word_has_none_of_its_use() {
        assert_eq!(pairs("아이", "어른"), pair("아이", "어른"));
        assert_eq!(pairs("상품을", "제품은"), pair("상품을", "제품은"));
        assert_eq!(pairs("상품은", "상품는"), pair("상품은", "상품는"));
        assert_eq!(pairs("이", "가"), pair("이", "가"));
    }

    #[test]
    fn the_signs_at_the_ends_of_a_word_do_not_count() {
        assert_eq!(pairs("상품.", "제품."), pair("상품", "제품"));
        assert_eq!(pairs("(상품을)", "제품을,"), pair("상품", "제품"));
        assert_eq!(pairs("상품.", "상품!"), pair("상품.", "상품!"));
        assert_eq!(pairs("+", "-"), pair("+", "-"));
    }
}
