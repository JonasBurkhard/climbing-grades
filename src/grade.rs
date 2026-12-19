use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Hash)]
/// A grade is the community evaluation of a climbing or boulder route.
/// It is a sector on a continious difficulty spectrum, quantified with a minimum and a maximum value.
pub struct Grade {
    min: u16,
    max: u16,
}

impl Grade {
    pub fn new(min: u16, max: u16) -> Self {
        Self {
            min: min.min(max),
            max: min.max(max),
        }
    }
    pub fn mid_value(&self) -> u16 {
        (self.min + self.max) / 2
    }
    pub fn min_value(&self) -> &u16 {
        &self.min
    }
    pub fn max_value(&self) -> &u16 {
        &self.max
    }
    pub fn from<G: ClimbingGrade>(grade: G) -> Self {
        return grade.to_grade();
    }
}

impl ClimbingGrade for Grade {
    fn to_grade(&self) -> Grade {
        return *self;
    }
}

/// A climbing grade is an instance of a grade context and knows its difficulty rating expressed as a grade type.
pub trait ClimbingGrade {
    fn to_grade(&self) -> Grade;
}

/// A grade context can convert a difficulty to the matching grade.
pub trait GradeContext {
    type ClimbingGrade: ClimbingGrade + PartialOrd + Clone;
    fn from_grade(&self, grade: &Grade) -> Self::ClimbingGrade;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mid_value_returns_middle() {
        let grade = Grade::new(10, 20);
        assert_eq!(grade.mid_value(), 15);
    }

    #[test]
    fn mid_value_rounds_down() {
        let grade = Grade::new(10, 21);
        assert_eq!(grade.mid_value(), 15);
    }

    #[test]
    fn min_returns_minimum() {
        let grade = Grade::new(10, 20);
        assert_eq!(*grade.min_value(), 10);
    }

    #[test]
    fn max_returns_maximum() {
        let grade = Grade::new(10, 20);
        assert_eq!(*grade.max_value(), 20);
    }

    #[test]
    fn grades_are_equal() {
        assert_eq!(Grade::new(10, 20), Grade::new(10, 20));
    }

    #[test]
    fn grades_are_not_equal() {
        assert_ne!(Grade::new(10, 20), Grade::new(10, 21));
    }
}
