use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Place {
    pub top: i64,
    pub left: i64,
    pub width: i64,
    pub height: i64,
}

impl Place {
    pub fn right(&self) -> i64 {
        self.left + self.width
    }

    pub fn foot(&self) -> i64 {
        self.top + self.height
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.left < other.right()
            && other.left < self.right()
            && self.top < other.foot()
            && other.top < self.foot()
    }

    pub fn joined(&self, other: &Self) -> Self {
        let (top, left) = (self.top.min(other.top), self.left.min(other.left));
        Self {
            top,
            left,
            width: self.right().max(other.right()) - left,
            height: self.foot().max(other.foot()) - top,
        }
    }

    pub fn lies_within(&self, other: &Self, reach: i64) -> bool {
        self.left >= other.left - reach
            && self.top >= other.top - reach
            && self.right() <= other.right() + reach
            && self.foot() <= other.foot() + reach
    }
}

#[cfg(test)]
mod tests {
    use super::Place;

    const BOX: Place = Place {
        top: 100,
        left: 100,
        width: 50,
        height: 50,
    };

    fn at(top: i64, left: i64) -> Place {
        Place { top, left, ..BOX }
    }

    #[test]
    fn places_overlap_when_they_share_a_point_and_not_when_they_only_touch() {
        for place in [at(51, 100), at(149, 100), at(100, 51), at(100, 149)] {
            assert!(BOX.overlaps(&place), "{place:?}");
        }
        for place in [at(50, 100), at(150, 100), at(100, 50), at(100, 150)] {
            assert!(!BOX.overlaps(&place), "{place:?}");
        }
    }

    #[test]
    fn a_place_lies_within_another_up_to_the_reach_on_each_side() {
        for place in [at(76, 100), at(124, 100), at(100, 76), at(100, 124)] {
            assert!(place.lies_within(&BOX, 24), "{place:?}");
        }
        for place in [at(75, 100), at(125, 100), at(100, 75), at(100, 125)] {
            assert!(!place.lies_within(&BOX, 24), "{place:?}");
        }
    }
}
