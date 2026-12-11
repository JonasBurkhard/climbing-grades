use std::fmt;

#[derive(Debug)]
pub enum ClimbingGradesError {
    CustomGrade(CustomGradeError),
}

#[derive(Debug)]
pub enum CustomGradeError {
    OverlappingRange,
    EmptyMappings,
    NoSuchMapping,
}

impl fmt::Display for CustomGradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverlappingRange => write!(f, "Custom grade mappings overlap"),
            Self::EmptyMappings => write!(f, "Custom grade mappings cannot be empty"),
            Self::NoSuchMapping => write!(f, "There is no mapping with this name defined"),
        }
    }
}

impl std::error::Error for CustomGradeError {}

impl fmt::Display for ClimbingGradesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CustomGrade(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ClimbingGradesError {}

impl From<CustomGradeError> for ClimbingGradesError {
    fn from(error: CustomGradeError) -> Self {
        Self::CustomGrade(error)
    }
}
