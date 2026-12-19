use std::collections::HashSet;
use std::fmt;

use crate::{
    error::{ClimbingGradesError, CustomGradeError},
    grade::{ClimbingGrade, Grade, GradeContext},
};

/// The mapping describes the custom alias name for a range in between two grades from a recognized grading context.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CustomMapping<G> {
    from: G,
    to: G,
    name: String,
}

impl<G: ClimbingGrade> CustomMapping<G> {
    pub fn new(range_start: G, range_end: G, name: String) -> Self {
        Self {
            from: range_start,
            to: range_end,
            name,
        }
    }
}

impl<G: ClimbingGrade> ClimbingGrade for CustomMapping<G> {
    fn to_grade(&self) -> Grade {
        let from: Grade = self.from.to_grade();
        let to: Grade = self.to.to_grade();
        return Grade::new(*from.min_value(), *to.max_value());
    }
}

impl<G: ClimbingGrade + fmt::Display> fmt::Display for CustomMapping<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// A custom grading context that groups ranges of grades from an existing
/// grading system under user-defined names.
#[derive(Debug)]
pub struct CustomGradeContext<G: GradeContext> {
    mappings: HashSet<CustomMapping<G::ClimbingGrade>>,
}

impl<G: GradeContext> CustomGradeContext<G> {
    pub fn new(
        mappings: HashSet<CustomMapping<G::ClimbingGrade>>,
    ) -> Result<Self, ClimbingGradesError> {
        check_overlap(&mappings)?;
        Ok(Self { mappings })
    }
    pub fn climbing_grade(
        &self,
        name: &str,
    ) -> Result<CustomMapping<G::ClimbingGrade>, ClimbingGradesError> {
        self.mappings
            .iter()
            .find(|mapping| mapping.name == name)
            .cloned()
            .ok_or(CustomGradeError::NoSuchMapping.into())
    }
    pub fn from<T: ClimbingGrade>(&self, grade: T) -> CustomMapping<G::ClimbingGrade> {
        self.from_grade(&grade.to_grade())
    }
}

fn check_overlap<G: ClimbingGrade + PartialOrd>(
    mappings: &HashSet<CustomMapping<G>>,
) -> Result<(), ClimbingGradesError> {
    if mappings.is_empty() {
        return Err(CustomGradeError::EmptyMappings.into());
    }
    for (i, a) in mappings.iter().enumerate() {
        for b in mappings.iter().skip(i + 1) {
            if a.from < b.to && b.from < a.to {
                return Err(CustomGradeError::OverlappingRange.into());
            }
        }
    }
    Ok(())
}

impl<C: GradeContext> GradeContext for CustomGradeContext<C> {
    type ClimbingGrade = CustomMapping<C::ClimbingGrade>;

    fn from_grade(&self, grade: &Grade) -> Self::ClimbingGrade {
        let mid = grade.mid_value();

        let mapping = self
            .mappings
            .iter()
            .find(|mapping| {
                let range = mapping.to_grade();
                (*range.min_value()..*range.max_value()).contains(&mid)
            })
            .or_else(|| {
                self.mappings.iter().min_by_key(|mapping| {
                    let range = mapping.to_grade();
                    let distance = if mid < *range.min_value() {
                        *range.min_value() - mid
                    } else {
                        mid - *range.max_value()
                    };
                    (distance, *range.min_value())
                })
            })
            .expect("CustomGradeContext must contain at least one mapping");

        CustomMapping::new(
            mapping.from.clone(),
            mapping.to.clone(),
            mapping.name.clone(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scales::french::French;

    #[test]
    fn rejects_empty_mappings() {
        assert!(CustomGradeContext::<French>::new(HashSet::new()).is_err());
    }

    #[test]
    fn accepts_single_mapping() {
        let result = CustomGradeContext::<French>::new(
            [CustomMapping::new(
                French::FiveA,
                French::SixA,
                String::from("Beginner"),
            )]
            .into_iter()
            .collect(),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn accepts_adjacent_mappings() {
        let result = CustomGradeContext::<French>::new(
            [
                CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
                CustomMapping::new(French::SixA, French::SevenA, String::from("Advanced")),
            ]
            .into_iter()
            .collect(),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn rejects_overlapping_mappings() {
        let result = CustomGradeContext::<French>::new(
            [
                CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
                CustomMapping::new(French::FiveB, French::SevenA, String::from("Advanced")),
            ]
            .into_iter()
            .collect(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn finds_mapping_by_name() {
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SixA, French::SevenA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.climbing_grade("Advanced").unwrap();
        assert_eq!(result.name, "Advanced");
    }

    #[test]
    fn returns_error_for_unknown_name() {
        use crate::error::ClimbingGradesError;
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SixA, French::SevenA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.climbing_grade("Unknown");
        assert!(matches!(
            result,
            Err(ClimbingGradesError::CustomGrade(
                CustomGradeError::NoSuchMapping
            ))
        ));
    }

    #[test]
    fn selects_mapping_containing_grade_midpoint() {
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SevenA, French::EightA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.from(Grade::new(1800, 1800));
        assert_eq!(result.name, "Advanced");
    }

    #[test]
    fn selects_mapping_at_lower_boundary() {
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SevenA, French::EightA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.from(Grade::new(1650, 1650));
        assert_eq!(result.name, "Advanced");
    }

    #[test]
    fn selects_closest_mapping_below_all_ranges() {
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SixA, French::SevenA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.from(Grade::new(500, 500));
        assert_eq!(result.name, "Beginner");
    }

    #[test]
    fn selects_closest_mapping_above_all_ranges() {
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SixA, French::SevenA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.from(Grade::new(3000, 3000));
        assert_eq!(result.name, "Advanced");
    }

    #[test]
    fn prefers_lower_mapping_when_distances_are_equal() {
        let context: CustomGradeContext<French> = CustomGradeContext::new(HashSet::from([
            CustomMapping::new(French::FiveA, French::SixA, String::from("Beginner")),
            CustomMapping::new(French::SevenA, French::EightA, String::from("Advanced")),
        ]))
        .unwrap();
        let result = context.from(Grade::new(1400, 1401));
        assert_eq!(result.name, "Beginner");
    }
}
