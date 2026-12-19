use serde::Deserialize;
use serde::Serialize;

use crate::grade::ClimbingGrade;
use crate::grade::Grade;
use crate::grade::GradeContext;
use std::fmt;

/// The French-Grade by Francois Lambande 1980
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum French {
    #[default]
    One,
    Two,
    ThreeA,
    ThreeAPlus,
    ThreeB,
    ThreeBPlus,
    ThreeC,
    ThreeCPlus,
    FourA,
    FourAPlus,
    FourB,
    FourBPlus,
    FourC,
    FourCPlus,
    FiveA,
    FiveAPlus,
    FiveB,
    FiveBPlus,
    FiveC,
    FiveCPlus,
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
    NineAPlus,
    NineB,
    NineBPlus,
    NineC,
}

impl French {
    pub fn from<G: ClimbingGrade>(grade: G) -> Self {
        Self::from_grade(&Self::default(), &grade.to_grade())
    }
}

impl fmt::Display for French {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let grade = match self {
            French::One => "1",
            French::Two => "2",
            French::ThreeA => "3a",
            French::ThreeAPlus => "3a+",
            French::ThreeB => "3b",
            French::ThreeBPlus => "3b+",
            French::ThreeC => "3c",
            French::ThreeCPlus => "3c+",
            French::FourA => "4a",
            French::FourAPlus => "4a+",
            French::FourB => "4b",
            French::FourBPlus => "4b+",
            French::FourC => "4c",
            French::FourCPlus => "4c+",
            French::FiveA => "5a",
            French::FiveAPlus => "5a+",
            French::FiveB => "5b",
            French::FiveBPlus => "5b+",
            French::FiveC => "5c",
            French::FiveCPlus => "5c+",
            French::SixA => "6a",
            French::SixAPlus => "6a+",
            French::SixB => "6b",
            French::SixBPlus => "6b+",
            French::SixC => "6c",
            French::SixCPlus => "6c+",
            French::SevenA => "7a",
            French::SevenAPlus => "7a+",
            French::SevenB => "7b",
            French::SevenBPlus => "7b+",
            French::SevenC => "7c",
            French::SevenCPlus => "7c+",
            French::EightA => "8a",
            French::EightAPlus => "8a+",
            French::EightB => "8b",
            French::EightBPlus => "8b+",
            French::EightC => "8c",
            French::EightCPlus => "8c+",
            French::NineA => "9a",
            French::NineAPlus => "9a+",
            French::NineB => "9b",
            French::NineBPlus => "9b+",
            French::NineC => "9c",
        };
        write!(f, "{grade}")
    }
}

impl GradeContext for French {
    type ClimbingGrade = French;
    fn from_grade(&self, difficulty: &Grade) -> French {
        match difficulty.mid_value() {
            0..150 => French::One,
            150..350 => French::Two,
            350..400 => French::ThreeA,
            400..450 => French::ThreeAPlus,
            450..500 => French::ThreeB,
            500..550 => French::ThreeBPlus,
            550..600 => French::ThreeC,
            600..650 => French::ThreeCPlus,
            650..667 => French::FourA,
            667..683 => French::FourAPlus,
            683..700 => French::FourB,
            700..717 => French::FourBPlus,
            717..733 => French::FourC,
            733..750 => French::FourCPlus,
            750..800 => French::FiveA,
            800..850 => French::FiveAPlus,
            850..900 => French::FiveB,
            900..950 => French::FiveBPlus,
            950..1000 => French::FiveC,
            1000..1050 => French::FiveCPlus,
            1050..1150 => French::SixA,
            1150..1250 => French::SixAPlus,
            1250..1350 => French::SixB,
            1350..1450 => French::SixBPlus,
            1450..1550 => French::SixC,
            1550..1650 => French::SixCPlus,
            1650..1750 => French::SevenA,
            1750..1850 => French::SevenAPlus,
            1850..1950 => French::SevenB,
            1950..2050 => French::SevenBPlus,
            2050..2150 => French::SevenC,
            2150..2250 => French::SevenCPlus,
            2250..2350 => French::EightA,
            2350..2450 => French::EightAPlus,
            2450..2550 => French::EightB,
            2550..2650 => French::EightBPlus,
            2650..2750 => French::EightC,
            2750..2850 => French::EightCPlus,
            2850..2950 => French::NineA,
            2950..3050 => French::NineAPlus,
            3050..3150 => French::NineB,
            3150..3250 => French::NineBPlus,
            3250.. => French::NineC,
        }
    }
}

impl ClimbingGrade for French {
    fn to_grade(&self) -> Grade {
        match self {
            French::One => Grade::new(0, 150),
            French::Two => Grade::new(150, 350),
            French::ThreeA => Grade::new(350, 400),
            French::ThreeAPlus => Grade::new(400, 450),
            French::ThreeB => Grade::new(450, 500),
            French::ThreeBPlus => Grade::new(500, 550),
            French::ThreeC => Grade::new(550, 600),
            French::ThreeCPlus => Grade::new(600, 650),
            French::FourA => Grade::new(650, 667),
            French::FourAPlus => Grade::new(667, 683),
            French::FourB => Grade::new(683, 700),
            French::FourBPlus => Grade::new(700, 717),
            French::FourC => Grade::new(717, 733),
            French::FourCPlus => Grade::new(733, 750),
            French::FiveA => Grade::new(750, 800),
            French::FiveAPlus => Grade::new(800, 850),
            French::FiveB => Grade::new(850, 900),
            French::FiveBPlus => Grade::new(900, 950),
            French::FiveC => Grade::new(950, 1000),
            French::FiveCPlus => Grade::new(1000, 1050),
            French::SixA => Grade::new(1050, 1150),
            French::SixAPlus => Grade::new(1150, 1250),
            French::SixB => Grade::new(1250, 1350),
            French::SixBPlus => Grade::new(1350, 1450),
            French::SixC => Grade::new(1450, 1550),
            French::SixCPlus => Grade::new(1550, 1650),
            French::SevenA => Grade::new(1650, 1750),
            French::SevenAPlus => Grade::new(1750, 1850),
            French::SevenB => Grade::new(1850, 1950),
            French::SevenBPlus => Grade::new(1950, 2050),
            French::SevenC => Grade::new(2050, 2150),
            French::SevenCPlus => Grade::new(2150, 2250),
            French::EightA => Grade::new(2250, 2350),
            French::EightAPlus => Grade::new(2350, 2450),
            French::EightB => Grade::new(2450, 2550),
            French::EightBPlus => Grade::new(2550, 2650),
            French::EightC => Grade::new(2650, 2750),
            French::EightCPlus => Grade::new(2750, 2850),
            French::NineA => Grade::new(2850, 2950),
            French::NineAPlus => Grade::new(2950, 3050),
            French::NineB => Grade::new(3050, 3150),
            French::NineBPlus => Grade::new(3150, 3250),
            French::NineC => Grade::new(3250, 3350),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grade::Grade;
    use crate::scales::font::Font;
    use crate::scales::ircra::Ircra;
    use rstest::rstest;

    #[rstest]
    #[case(French::SevenA, Grade::new(1650, 1750))]
    #[case(French::One, Grade::new(0, 150))]
    #[case(French::NineC, Grade::new(3250, 3350))]
    fn assigns_difficulty_on_creation(#[case] context: French, #[case] expected: Grade) {
        let grade = Grade::from(context);
        assert_eq!(grade, expected);
    }

    #[rstest]
    #[case::from_ircra_1(Ircra::One, French::One)]
    #[case::from_ircra_2(Ircra::Two, French::Two)]
    #[case::from_ircra_3(Ircra::Three, French::Two)]
    #[case::from_ircra_4(Ircra::Four, French::ThreeAPlus)]
    #[case::from_ircra_5(Ircra::Five, French::ThreeBPlus)]
    #[case::from_ircra_6(Ircra::Six, French::ThreeCPlus)]
    #[case::from_ircra_7(Ircra::Seven, French::FourBPlus)]
    #[case::from_ircra_8(Ircra::Eight, French::FiveAPlus)]
    #[case::from_ircra_9(Ircra::Nine, French::FiveBPlus)]
    #[case::from_ircra_10(Ircra::Ten, French::FiveCPlus)]
    #[case::from_ircra_11(Ircra::Eleven, French::SixA)]
    #[case::from_ircra_12(Ircra::Twelve, French::SixAPlus)]
    #[case::from_ircra_13(Ircra::Thirteen, French::SixB)]
    #[case::from_ircra_14(Ircra::Fourteen, French::SixBPlus)]
    #[case::from_ircra_15(Ircra::Fifteen, French::SixC)]
    #[case::from_ircra_16(Ircra::Sixteen, French::SixCPlus)]
    #[case::from_ircra_17(Ircra::Seventeen, French::SevenA)]
    #[case::from_ircra_18(Ircra::Eighteen, French::SevenAPlus)]
    #[case::from_ircra_19(Ircra::Nineteen, French::SevenB)]
    #[case::from_ircra_20(Ircra::Twenty, French::SevenBPlus)]
    #[case::from_ircra_21(Ircra::TwentyOne, French::SevenC)]
    #[case::from_ircra_22(Ircra::TwentyTwo, French::SevenCPlus)]
    #[case::from_ircra_23(Ircra::TwentyThree, French::EightA)]
    #[case::from_ircra_24(Ircra::TwentyFour, French::EightAPlus)]
    #[case::from_ircra_25(Ircra::TwentyFive, French::EightB)]
    #[case::from_ircra_26(Ircra::TwentySix, French::EightBPlus)]
    #[case::from_ircra_27(Ircra::TwentySeven, French::EightC)]
    #[case::from_ircra_28(Ircra::TwentyEight, French::EightCPlus)]
    #[case::from_ircra_29(Ircra::TwentyNine, French::NineA)]
    #[case::from_ircra_30(Ircra::Thirty, French::NineAPlus)]
    #[case::from_ircra_31(Ircra::ThirtyOne, French::NineB)]
    #[case::from_ircra_32(Ircra::ThirtyTwo, French::NineBPlus)]
    #[case::from_ircra_33(Ircra::ThirtyThree, French::NineC)]
    /// conversion eyballed from IRCRA Reporting Scale Table
    fn converts_from_ircra(#[case] ircra: Ircra, #[case] expected: French) {
        let grade = Grade::from(ircra);
        let french = French::from(grade);
        assert_eq!(french, expected);
    }

    #[rstest]
    #[case::from_font_one(Font::One, French::ThreeB)]
    #[case::from_font_two(Font::Two, French::FiveCPlus)]
    #[case::from_font_three(Font::Three, French::SixA)]
    #[case::from_font_four(Font::Four, French::SixAPlus)]
    #[case::from_font_four_plus(Font::FourPlus, French::SixB)]
    #[case::from_font_five(Font::Five, French::SixBPlus)]
    #[case::from_font_five_plus(Font::FivePlus, French::SixC)]
    #[case::from_font_six_a(Font::SixA, French::SixCPlus)]
    #[case::from_font_six_a_plus(Font::SixAPlus, French::SixCPlus)]
    #[case::from_font_six_b(Font::SixB, French::SevenA)]
    #[case::from_font_six_b_plus(Font::SixBPlus, French::SevenAPlus)]
    #[case::from_font_six_c(Font::SixC, French::SevenB)]
    #[case::from_font_six_c_plus(Font::SixCPlus, French::SevenBPlus)]
    #[case::from_font_seven_a(Font::SevenA, French::SevenBPlus)]
    #[case::from_font_seven_a_plus(Font::SevenAPlus, French::SevenC)]
    #[case::from_font_seven_b(Font::SevenB, French::SevenCPlus)]
    #[case::from_font_seven_b_plus(Font::SevenBPlus, French::EightA)]
    #[case::from_font_seven_c(Font::SevenC, French::EightAPlus)]
    #[case::from_font_seven_c_plus(Font::SevenCPlus, French::EightBPlus)]
    #[case::from_font_eight_a(Font::EightA, French::EightBPlus)]
    #[case::from_font_eight_a_plus(Font::EightAPlus, French::EightC)]
    #[case::from_font_eight_b(Font::EightB, French::NineA)]
    #[case::from_font_eight_b_plus(Font::EightBPlus, French::NineAPlus)]
    #[case::from_font_eight_c(Font::EightC, French::NineB)]
    #[case::from_font_eight_c_plus(Font::EightCPlus, French::NineBPlus)]
    #[case::from_font_nine_a(Font::NineA, French::NineC)]
    /// conversion eyballed from IRCRA Reporting Scale Table
    fn converts_from_font(#[case] font: Font, #[case] expected: French) {
        let grade = Grade::from(font);
        let french = French::from(grade);
        assert_eq!(french, expected);
    }

    #[rstest]
    #[case(French::One, "1")]
    #[case(French::Two, "2")]
    #[case(French::ThreeA, "3a")]
    #[case(French::ThreeAPlus, "3a+")]
    #[case(French::ThreeB, "3b")]
    #[case(French::ThreeBPlus, "3b+")]
    #[case(French::ThreeC, "3c")]
    #[case(French::ThreeCPlus, "3c+")]
    #[case(French::FourA, "4a")]
    #[case(French::FourAPlus, "4a+")]
    #[case(French::FourB, "4b")]
    #[case(French::FourBPlus, "4b+")]
    #[case(French::FourC, "4c")]
    #[case(French::FourCPlus, "4c+")]
    #[case(French::FiveA, "5a")]
    #[case(French::FiveAPlus, "5a+")]
    #[case(French::FiveB, "5b")]
    #[case(French::FiveBPlus, "5b+")]
    #[case(French::FiveC, "5c")]
    #[case(French::FiveCPlus, "5c+")]
    #[case(French::SixA, "6a")]
    #[case(French::SixAPlus, "6a+")]
    #[case(French::SixB, "6b")]
    #[case(French::SixBPlus, "6b+")]
    #[case(French::SixC, "6c")]
    #[case(French::SixCPlus, "6c+")]
    #[case(French::SevenA, "7a")]
    #[case(French::SevenAPlus, "7a+")]
    #[case(French::SevenB, "7b")]
    #[case(French::SevenBPlus, "7b+")]
    #[case(French::SevenC, "7c")]
    #[case(French::SevenCPlus, "7c+")]
    #[case(French::EightA, "8a")]
    #[case(French::EightAPlus, "8a+")]
    #[case(French::EightB, "8b")]
    #[case(French::EightBPlus, "8b+")]
    #[case(French::EightC, "8c")]
    #[case(French::EightCPlus, "8c+")]
    #[case(French::NineA, "9a")]
    #[case(French::NineAPlus, "9a+")]
    #[case(French::NineB, "9b")]
    #[case(French::NineBPlus, "9b+")]
    #[case(French::NineC, "9c")]
    fn french_display_returns_correct_grade(#[case] french: French, #[case] expected: &str) {
        assert_eq!(french.to_string(), expected);
    }
}
