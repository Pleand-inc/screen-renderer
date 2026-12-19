const MOST_PICTURES: u32 = 12;

const PICTURES_THAT_AGREE: u32 = 3;

#[derive(Debug)]
pub struct Resting<Picture> {
    last: Picture,
    taken: u32,
    agreeing: u32,
}

impl<Picture: PartialEq> Resting<Picture> {
    pub fn begun_with(first: Picture) -> Self {
        Self {
            last: first,
            taken: 1,
            agreeing: 1,
        }
    }

    pub fn is_over(&self) -> bool {
        self.agreeing == PICTURES_THAT_AGREE || self.taken == MOST_PICTURES
    }

    pub fn add(&mut self, next: Picture) {
        self.taken += 1;
        self.agreeing = if next == self.last {
            self.agreeing + 1
        } else {
            1
        };
        self.last = next;
    }

    pub fn picture(self) -> Picture {
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::Resting;

    fn taken_of(pictures: &str) -> (u32, char) {
        let mut pictures = pictures.chars();
        let mut resting = Resting::begun_with(pictures.next().unwrap());
        while !resting.is_over() {
            resting.add(pictures.next().unwrap());
        }
        (resting.taken, resting.picture())
    }

    #[test]
    fn a_picture_is_taken_when_three_in_a_row_agree() {
        assert_eq!(taken_of("aaa"), (3, 'a'));
        assert_eq!(taken_of("aabbb"), (5, 'b'));
        assert_eq!(taken_of("abcabcccc"), (8, 'c'));
    }

    #[test]
    fn the_twelfth_picture_is_taken_when_no_three_in_a_row_agree() {
        assert_eq!(taken_of("aabbaabbaabbbbb"), (12, 'b'));
        assert_eq!(taken_of("abababababab"), (12, 'b'));
    }
}
