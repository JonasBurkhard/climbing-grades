use serde::Deserialize;
use serde::Serialize;

use crate::grade::ClimbingGrade;
use crate::grade::Grade;
use crate::grade::GradeContext;
use std::fmt;

/// The Font-Grade from the "fontainebleau climbing area"
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Font {
    #[default]
    One,
    Two,
    Three,
    Four,
    FourPlus,
    Five,
    FivePlus,
    SixA,
    SixAPlus,
    SixB,
    SixBPlus,
    SixC,
    SixCPlus,
    SevenA,
    SevenAPlus,
    SevenB,
    SevenBPlus,
    SevenC,
    SevenCPlus,
    EightA,
    EightAPlus,
    EightB,
    EightBPlus,
    EightC,
    EightCPlus,
    NineA,
}

impl Font {
    pub fn from<G: ClimbingGrade>(grade: G) -> Self {
        Self::from_grade(&Self::default(), &grade.to_grade())
    }
}

impl fmt::Display for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let grade = match self {
            Font::One => "1",
            Font::Two => "2",
            Font::Three => "3",
            Font::Four => "4",
            Font::FourPlus => "4+",
            Font::Five => "5",
            Font::FivePlus => "5+",
            Font::SixA => "6A",
            Font::SixAPlus => "6A+",
            Font::SixB => "6B",
            Font::SixBPlus => "6B+",
            Font::SixC => "6C",
            Font::SixCPlus => "6C+",
            Font::SevenA => "7A",
            Font::SevenAPlus => "7A+",
            Font::SevenB => "7B",
            Font::SevenBPlus => "7B+",
            Font::SevenC => "7C",
            Font::SevenCPlus => "7C+",
            Font::EightA => "8A",
            Font::EightAPlus => "8A+",
            Font::EightB => "8B",
            Font::EightBPlus => "8B+",
            Font::EightC => "8C",
            Font::EightCPlus => "8C+",
            Font::NineA => "9A",
        };
        write!(f, "{grade}")
    }
}

impl GradeContext for Font {
    type ClimbingGrade = Font;
    fn from_grade(&self, grade: &Grade) -> Font {
        match grade.mid_value() {
            0..950 => Font::One,
            950..1050 => Font::Two,
            1050..1150 => Font::Three,
            1150..1250 => Font::Four,
            1250..1350 => Font::FourPlus,
            1350..1450 => Font::Five,
            1450..1550 => Font::FivePlus,
            1550..1600 => Font::SixA,
            1600..1650 => Font::SixAPlus,
            1650..1750 => Font::SixB,
            1750..1850 => Font::SixBPlus,
            1850..1925 => Font::SixC,
            1925..2000 => Font::SixCPlus,
            2000..2095 => Font::SevenA,
            2095..2200 => Font::SevenAPlus,
            2200..2295 => Font::SevenB,
            2295..2395 => Font::SevenBPlus,
            2395..2500 => Font::SevenC,
            2500..2600 => Font::SevenCPlus,
            2600..2695 => Font::EightA,
            2695..2800 => Font::EightAPlus,
            2800..2900 => Font::EightB,
            2900..3025 => Font::EightBPlus,
            3025..3125 => Font::EightC,
            3125..3250 => Font::EightCPlus,
            3250.. => Font::NineA,
        }
    }
}

impl ClimbingGrade for Font {
    fn to_grade(&self) -> Grade {
        match self {
            Font::One => Grade::new(0, 950),
            Font::Two => Grade::new(950, 1050),
            Font::Three => Grade::new(1050, 1150),
            Font::Four => Grade::new(1150, 1250),
            Font::FourPlus => Grade::new(1250, 1350),
            Font::Five => Grade::new(1350, 1450),
            Font::FivePlus => Grade::new(1450, 1550),
            Font::SixA => Grade::new(1550, 1600),
            Font::SixAPlus => Grade::new(1600, 1650),
            Font::SixB => Grade::new(1650, 1750),
            Font::SixBPlus => Grade::new(1750, 1850),
            Font::SixC => Grade::new(1850, 1925),
            Font::SixCPlus => Grade::new(1925, 2000),
            Font::SevenA => Grade::new(2000, 2095),
            Font::SevenAPlus => Grade::new(2095, 2200),
            Font::SevenB => Grade::new(2200, 2295),
            Font::SevenBPlus => Grade::new(2295, 2395),
            Font::SevenC => Grade::new(2395, 2500),
            Font::SevenCPlus => Grade::new(2500, 2600),
            Font::EightA => Grade::new(2600, 2695),
            Font::EightAPlus => Grade::new(2695, 2800),
            Font::EightB => Grade::new(2800, 2900),
            Font::EightBPlus => Grade::new(2900, 3025),
            Font::EightC => Grade::new(3025, 3125),
            Font::EightCPlus => Grade::new(3125, 3250),
            Font::NineA => Grade::new(3250, 3350),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grade::Grade,
        scales::{french::French, ircra::Ircra},
    };
    use rstest::rstest;

    #[rstest]
    #[case(Font::SevenA, Grade::new(2000, 2095))]
    #[case(Font::One, Grade::new(0, 950))]
    #[case(Font::NineA, Grade::new(3250, 3350))]
    fn assigns_difficulty_on_creation(#[case] context: Font, #[case] expected: Grade) {
        let grade = Grade::from(context);
        assert_eq!(grade, expected);
    }

    #[rstest]
    #[case::from_ircra_1(Ircra::One, Font::One)]
    #[case::from_ircra_2(Ircra::Two, Font::One)]
    #[case::from_ircra_3(Ircra::Three, Font::One)]
    #[case::from_ircra_4(Ircra::Four, Font::One)]
    #[case::from_ircra_5(Ircra::Five, Font::One)]
    #[case::from_ircra_6(Ircra::Six, Font::One)]
    #[case::from_ircra_7(Ircra::Seven, Font::One)]
    #[case::from_ircra_8(Ircra::Eight, Font::One)]
    #[case::from_ircra_9(Ircra::Nine, Font::One)]
    #[case::from_ircra_10(Ircra::Ten, Font::Two)]
    #[case::from_ircra_11(Ircra::Eleven, Font::Three)]
    #[case::from_ircra_12(Ircra::Twelve, Font::Four)]
    #[case::from_ircra_13(Ircra::Thirteen, Font::FourPlus)]
    #[case::from_ircra_14(Ircra::Fourteen, Font::Five)]
    #[case::from_ircra_15(Ircra::Fifteen, Font::FivePlus)]
    #[case::from_ircra_16(Ircra::Sixteen, Font::SixAPlus)]
    #[case::from_ircra_17(Ircra::Seventeen, Font::SixB)]
    #[case::from_ircra_18(Ircra::Eighteen, Font::SixBPlus)]
    #[case::from_ircra_19(Ircra::Nineteen, Font::SixC)]
    #[case::from_ircra_20(Ircra::Twenty, Font::SevenA)]
    #[case::from_ircra_21(Ircra::TwentyOne, Font::SevenAPlus)]
    #[case::from_ircra_22(Ircra::TwentyTwo, Font::SevenB)]
    #[case::from_ircra_23(Ircra::TwentyThree, Font::SevenBPlus)]
    #[case::from_ircra_24(Ircra::TwentyFour, Font::SevenC)]
    #[case::from_ircra_25(Ircra::TwentyFive, Font::SevenCPlus)]
    #[case::from_ircra_26(Ircra::TwentySix, Font::EightA)]
    #[case::from_ircra_27(Ircra::TwentySeven, Font::EightAPlus)]
    #[case::from_ircra_28(Ircra::TwentyEight, Font::EightB)]
    #[case::from_ircra_29(Ircra::TwentyNine, Font::EightBPlus)]
    #[case::from_ircra_30(Ircra::Thirty, Font::EightBPlus)]
    #[case::from_ircra_31(Ircra::ThirtyOne, Font::EightC)]
    #[case::from_ircra_32(Ircra::ThirtyTwo, Font::EightCPlus)]
    #[case::from_ircra_33(Ircra::ThirtyThree, Font::NineA)]
    /// conversion eyballed from IRCRA Reporting Scale Table
    fn converts_from_ircra(#[case] ircra: Ircra, #[case] expected: Font) {
        let grade: Grade = Grade::from(ircra);
        let font_grade: Font = Font::from(grade);
        assert_eq!(font_grade, expected);
    }

    #[rstest]
    #[case::from_fr_1(French::One, Font::One)]
    #[case::from_fr_2(French::Two, Font::One)]
    #[case::from_fr_3a(French::ThreeA, Font::One)]
    #[case::from_fr_3a_plus(French::ThreeAPlus, Font::One)]
    #[case::from_fr_3b(French::ThreeB, Font::One)]
    #[case::from_fr_3b_plus(French::ThreeBPlus, Font::One)]
    #[case::from_fr_3c(French::ThreeC, Font::One)]
    #[case::from_fr_3c_plus(French::ThreeCPlus, Font::One)]
    #[case::from_fr_4a(French::FourA, Font::One)]
    #[case::from_fr_4a_plus(French::FourAPlus, Font::One)]
    #[case::from_fr_4b(French::FourB, Font::One)]
    #[case::from_fr_4b_plus(French::FourBPlus, Font::One)]
    #[case::from_fr_4c(French::FourC, Font::One)]
    #[case::from_fr_4c_plus(French::FourCPlus, Font::One)]
    #[case::from_fr_5a(French::FiveA, Font::One)]
    #[case::from_fr_5a_plus(French::FiveAPlus, Font::One)]
    #[case::from_fr_5b(French::FiveB, Font::One)]
    #[case::from_fr_5b_plus(French::FiveBPlus, Font::One)]
    #[case::from_fr_5c(French::FiveC, Font::Two)]
    #[case::from_fr_5c_plus(French::FiveCPlus, Font::Two)]
    #[case::from_fr_6a(French::SixA, Font::Three)]
    #[case::from_fr_6a_plus(French::SixAPlus, Font::Four)]
    #[case::from_fr_6b(French::SixB, Font::FourPlus)]
    #[case::from_fr_6b_plus(French::SixBPlus, Font::Five)]
    #[case::from_fr_6c(French::SixC, Font::FivePlus)]
    #[case::from_fr_6c_plus(French::SixCPlus, Font::SixAPlus)]
    #[case::from_fr_7a(French::SevenA, Font::SixB)]
    #[case::from_fr_7a_plus(French::SevenAPlus, Font::SixBPlus)]
    #[case::from_fr_7b(French::SevenB, Font::SixC)]
    #[case::from_fr_7b_plus(French::SevenBPlus, Font::SevenA)]
    #[case::from_fr_7c(French::SevenC, Font::SevenAPlus)]
    #[case::from_fr_7c_plus(French::SevenCPlus, Font::SevenB)]
    #[case::from_fr_8a(French::EightA, Font::SevenBPlus)]
    #[case::from_fr_8a_plus(French::EightAPlus, Font::SevenC)]
    #[case::from_fr_8b(French::EightB, Font::SevenCPlus)]
    #[case::from_fr_8b_plus(French::EightBPlus, Font::EightA)]
    #[case::from_fr_8c(French::EightC, Font::EightAPlus)]
    #[case::from_fr_8c_plus(French::EightCPlus, Font::EightB)]
    #[case::from_fr_9a(French::NineA, Font::EightBPlus)]
    #[case::from_fr_9a_plus(French::NineAPlus, Font::EightBPlus)]
    #[case::from_fr_9b(French::NineB, Font::EightC)]
    #[case::from_fr_9b_plus(French::NineBPlus, Font::EightCPlus)]
    #[case::from_fr_9c(French::NineC, Font::NineA)]
    /// conversion eyballed from IRCRA Reporting Scale Table
    fn converts_from_french(#[case] french: French, #[case] expected: Font) {
        let grade: Grade = Grade::from(french);
        let font_grade: Font = Font::from(grade);
        assert_eq!(font_grade, expected);
    }

    #[rstest]
    #[case(Font::One, "1")]
    #[case(Font::Two, "2")]
    #[case(Font::Three, "3")]
    #[case(Font::Four, "4")]
    #[case(Font::FourPlus, "4+")]
    #[case(Font::Five, "5")]
    #[case(Font::FivePlus, "5+")]
    #[case(Font::SixA, "6A")]
    #[case(Font::SixAPlus, "6A+")]
    #[case(Font::SixB, "6B")]
    #[case(Font::SixBPlus, "6B+")]
    #[case(Font::SixC, "6C")]
    #[case(Font::SixCPlus, "6C+")]
    #[case(Font::SevenA, "7A")]
    #[case(Font::SevenAPlus, "7A+")]
    #[case(Font::SevenB, "7B")]
    #[case(Font::SevenBPlus, "7B+")]
    #[case(Font::SevenC, "7C")]
    #[case(Font::SevenCPlus, "7C+")]
    #[case(Font::EightA, "8A")]
    #[case(Font::EightAPlus, "8A+")]
    #[case(Font::EightB, "8B")]
    #[case(Font::EightBPlus, "8B+")]
    #[case(Font::EightC, "8C")]
    #[case(Font::EightCPlus, "8C+")]
    #[case(Font::NineA, "9A")]
    fn font_display_returns_correct_grade(#[case] font: Font, #[case] expected: &str) {
        assert_eq!(font.to_string(), expected);
    }
}
