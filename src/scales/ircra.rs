use serde::Deserialize;
use serde::Serialize;

use crate::grade::ClimbingGrade;
use crate::grade::Grade;
use crate::grade::GradeContext;
use std::fmt;

/// The IRCRA Reporting Scale by the international rock climbing research association 2016
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Ircra {
    #[default]
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Eleven,
    Twelve,
    Thirteen,
    Fourteen,
    Fifteen,
    Sixteen,
    Seventeen,
    Eighteen,
    Nineteen,
    Twenty,
    TwentyOne,
    TwentyTwo,
    TwentyThree,
    TwentyFour,
    TwentyFive,
    TwentySix,
    TwentySeven,
    TwentyEight,
    TwentyNine,
    Thirty,
    ThirtyOne,
    ThirtyTwo,
    ThirtyThree,
}

impl Ircra {
    pub fn from<G: ClimbingGrade>(grade: G) -> Self {
        Self::from_grade(&Self::default(), &grade.to_grade())
    }
}

impl fmt::Display for Ircra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let grade = match self {
            Ircra::One => 1,
            Ircra::Two => 2,
            Ircra::Three => 3,
            Ircra::Four => 4,
            Ircra::Five => 5,
            Ircra::Six => 6,
            Ircra::Seven => 7,
            Ircra::Eight => 8,
            Ircra::Nine => 9,
            Ircra::Ten => 10,
            Ircra::Eleven => 11,
            Ircra::Twelve => 12,
            Ircra::Thirteen => 13,
            Ircra::Fourteen => 14,
            Ircra::Fifteen => 15,
            Ircra::Sixteen => 16,
            Ircra::Seventeen => 17,
            Ircra::Eighteen => 18,
            Ircra::Nineteen => 19,
            Ircra::Twenty => 20,
            Ircra::TwentyOne => 21,
            Ircra::TwentyTwo => 22,
            Ircra::TwentyThree => 23,
            Ircra::TwentyFour => 24,
            Ircra::TwentyFive => 25,
            Ircra::TwentySix => 26,
            Ircra::TwentySeven => 27,
            Ircra::TwentyEight => 28,
            Ircra::TwentyNine => 29,
            Ircra::Thirty => 30,
            Ircra::ThirtyOne => 31,
            Ircra::ThirtyTwo => 32,
            Ircra::ThirtyThree => 33,
        };
        write!(f, "{grade}")
    }
}

impl GradeContext for Ircra {
    type ClimbingGrade = Ircra;
    fn from_grade(&self, difficulty: &Grade) -> Ircra {
        match difficulty.mid_value() {
            0..150 => Ircra::One,
            150..250 => Ircra::Two,
            250..350 => Ircra::Three,
            350..450 => Ircra::Four,
            450..550 => Ircra::Five,
            550..650 => Ircra::Six,
            650..750 => Ircra::Seven,
            750..850 => Ircra::Eight,
            850..950 => Ircra::Nine,
            950..1050 => Ircra::Ten,
            1050..1150 => Ircra::Eleven,
            1150..1250 => Ircra::Twelve,
            1250..1350 => Ircra::Thirteen,
            1350..1450 => Ircra::Fourteen,
            1450..1550 => Ircra::Fifteen,
            1550..1650 => Ircra::Sixteen,
            1650..1750 => Ircra::Seventeen,
            1750..1850 => Ircra::Eighteen,
            1850..1950 => Ircra::Nineteen,
            1950..2050 => Ircra::Twenty,
            2050..2150 => Ircra::TwentyOne,
            2150..2250 => Ircra::TwentyTwo,
            2250..2350 => Ircra::TwentyThree,
            2350..2450 => Ircra::TwentyFour,
            2450..2550 => Ircra::TwentyFive,
            2550..2650 => Ircra::TwentySix,
            2650..2750 => Ircra::TwentySeven,
            2750..2850 => Ircra::TwentyEight,
            2850..2950 => Ircra::TwentyNine,
            2950..3050 => Ircra::Thirty,
            3050..3150 => Ircra::ThirtyOne,
            3150..3250 => Ircra::ThirtyTwo,
            3250.. => Ircra::ThirtyThree,
        }
    }
}

impl ClimbingGrade for Ircra {
    fn to_grade(&self) -> Grade {
        match self {
            Ircra::One => Grade::new(0, 150),
            Ircra::Two => Grade::new(150, 250),
            Ircra::Three => Grade::new(250, 350),
            Ircra::Four => Grade::new(350, 450),
            Ircra::Five => Grade::new(450, 550),
            Ircra::Six => Grade::new(550, 650),
            Ircra::Seven => Grade::new(650, 750),
            Ircra::Eight => Grade::new(750, 850),
            Ircra::Nine => Grade::new(850, 950),
            Ircra::Ten => Grade::new(950, 1050),
            Ircra::Eleven => Grade::new(1050, 1150),
            Ircra::Twelve => Grade::new(1150, 1250),
            Ircra::Thirteen => Grade::new(1250, 1350),
            Ircra::Fourteen => Grade::new(1350, 1450),
            Ircra::Fifteen => Grade::new(1450, 1550),
            Ircra::Sixteen => Grade::new(1550, 1650),
            Ircra::Seventeen => Grade::new(1650, 1750),
            Ircra::Eighteen => Grade::new(1750, 1850),
            Ircra::Nineteen => Grade::new(1850, 1950),
            Ircra::Twenty => Grade::new(1950, 2050),
            Ircra::TwentyOne => Grade::new(2050, 2150),
            Ircra::TwentyTwo => Grade::new(2150, 2250),
            Ircra::TwentyThree => Grade::new(2250, 2350),
            Ircra::TwentyFour => Grade::new(2350, 2450),
            Ircra::TwentyFive => Grade::new(2450, 2550),
            Ircra::TwentySix => Grade::new(2550, 2650),
            Ircra::TwentySeven => Grade::new(2650, 2750),
            Ircra::TwentyEight => Grade::new(2750, 2850),
            Ircra::TwentyNine => Grade::new(2850, 2950),
            Ircra::Thirty => Grade::new(2950, 3050),
            Ircra::ThirtyOne => Grade::new(3050, 3150),
            Ircra::ThirtyTwo => Grade::new(3150, 3250),
            Ircra::ThirtyThree => Grade::new(3250, 3350),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grade::Grade,
        scales::{font::Font, french::French},
    };
    use rstest::rstest;

    #[rstest]
    #[case(Ircra::Seventeen, Grade::new(1650, 1750))]
    #[case(Ircra::One, Grade::new(0, 150))]
    #[case(Ircra::ThirtyThree, Grade::new(3250, 3350))]
    fn assigns_difficulty_on_creation(#[case] context: Ircra, #[case] expected: Grade) {
        let grade = Grade::from(context);
        assert_eq!(grade, expected);
    }

    #[rstest]
    #[case::from_font_one(Font::One, Ircra::Five)]
    #[case::from_font_two(Font::Two, Ircra::Ten)]
    #[case::from_font_three(Font::Three, Ircra::Eleven)]
    #[case::from_font_four(Font::Four, Ircra::Twelve)]
    #[case::from_font_four_plus(Font::FourPlus, Ircra::Thirteen)]
    #[case::from_font_five(Font::Five, Ircra::Fourteen)]
    #[case::from_font_five_plus(Font::FivePlus, Ircra::Fifteen)]
    #[case::from_font_six_a(Font::SixA, Ircra::Sixteen)]
    #[case::from_font_six_a_plus(Font::SixAPlus, Ircra::Sixteen)]
    #[case::from_font_six_b(Font::SixB, Ircra::Seventeen)]
    #[case::from_font_six_b_plus(Font::SixBPlus, Ircra::Eighteen)]
    #[case::from_font_six_c(Font::SixC, Ircra::Nineteen)]
    #[case::from_font_six_c_plus(Font::SixC, Ircra::Nineteen)]
    #[case::from_font_seven_a(Font::SevenA, Ircra::Twenty)]
    #[case::from_font_seven_a_plus(Font::SevenAPlus, Ircra::TwentyOne)]
    #[case::from_font_seven_b(Font::SevenB, Ircra::TwentyTwo)]
    #[case::from_font_seven_b_plus(Font::SevenBPlus, Ircra::TwentyThree)]
    #[case::from_font_seven_c(Font::SevenC, Ircra::TwentyFour)]
    #[case::from_font_seven_c_plus(Font::SevenCPlus, Ircra::TwentySix)]
    #[case::from_font_eight_a(Font::EightA, Ircra::TwentySix)]
    #[case::from_font_eight_a_plus(Font::EightAPlus, Ircra::TwentySeven)]
    #[case::from_font_eight_b(Font::EightB, Ircra::TwentyNine)]
    #[case::from_font_eight_b_plus(Font::EightBPlus, Ircra::Thirty)]
    #[case::from_font_eight_c(Font::EightC, Ircra::ThirtyOne)]
    #[case::from_font_eight_c_plus(Font::EightCPlus, Ircra::ThirtyTwo)]
    #[case::from_font_nine_a(Font::NineA, Ircra::ThirtyThree)]
    /// conversion eyballed from IRCRA Reporting Scale Table
    fn converts_from_font(#[case] font: Font, #[case] expected: Ircra) {
        let grade: Grade = Grade::from(font);
        let ircra_grade: Ircra = Ircra::from(grade);
        assert_eq!(ircra_grade, expected);
    }

    #[rstest]
    #[rstest]
    #[case::from_fr_1(French::One, Ircra::One)]
    #[case::from_fr_2(French::Two, Ircra::Three)]
    #[case::from_fr_3a(French::ThreeA, Ircra::Four)]
    #[case::from_fr_3a_plus(French::ThreeAPlus, Ircra::Four)]
    #[case::from_fr_3b(French::ThreeB, Ircra::Five)]
    #[case::from_fr_3b_plus(French::ThreeBPlus, Ircra::Five)]
    #[case::from_fr_3c(French::ThreeC, Ircra::Six)]
    #[case::from_fr_3c_plus(French::ThreeCPlus, Ircra::Six)]
    #[case::from_fr_4a(French::FourA, Ircra::Seven)]
    #[case::from_fr_4a_plus(French::FourAPlus, Ircra::Seven)]
    #[case::from_fr_4b(French::FourB, Ircra::Seven)]
    #[case::from_fr_4b_plus(French::FourBPlus, Ircra::Seven)]
    #[case::from_fr_4c(French::FourC, Ircra::Seven)]
    #[case::from_fr_4c_plus(French::FourCPlus, Ircra::Seven)]
    #[case::from_fr_5a(French::FiveA, Ircra::Eight)]
    #[case::from_fr_5a_plus(French::FiveAPlus, Ircra::Eight)]
    #[case::from_fr_5b(French::FiveB, Ircra::Nine)]
    #[case::from_fr_5b_plus(French::FiveBPlus, Ircra::Nine)]
    #[case::from_fr_5c(French::FiveC, Ircra::Ten)]
    #[case::from_fr_5c_plus(French::FiveCPlus, Ircra::Ten)]
    #[case::from_fr_6a(French::SixA, Ircra::Eleven)]
    #[case::from_fr_6a_plus(French::SixAPlus, Ircra::Twelve)]
    #[case::from_fr_6b(French::SixB, Ircra::Thirteen)]
    #[case::from_fr_6b_plus(French::SixBPlus, Ircra::Fourteen)]
    #[case::from_fr_6c(French::SixC, Ircra::Fifteen)]
    #[case::from_fr_6c_plus(French::SixCPlus, Ircra::Sixteen)]
    #[case::from_fr_7a(French::SevenA, Ircra::Seventeen)]
    #[case::from_fr_7a_plus(French::SevenAPlus, Ircra::Eighteen)]
    #[case::from_fr_7b(French::SevenB, Ircra::Nineteen)]
    #[case::from_fr_7b_plus(French::SevenBPlus, Ircra::Twenty)]
    #[case::from_fr_7c(French::SevenC, Ircra::TwentyOne)]
    #[case::from_fr_7c_plus(French::SevenCPlus, Ircra::TwentyTwo)]
    #[case::from_fr_8a(French::EightA, Ircra::TwentyThree)]
    #[case::from_fr_8a_plus(French::EightAPlus, Ircra::TwentyFour)]
    #[case::from_fr_8b(French::EightB, Ircra::TwentyFive)]
    #[case::from_fr_8b_plus(French::EightBPlus, Ircra::TwentySix)]
    #[case::from_fr_8c(French::EightC, Ircra::TwentySeven)]
    #[case::from_fr_8c_plus(French::EightCPlus, Ircra::TwentyEight)]
    #[case::from_fr_9a(French::NineA, Ircra::TwentyNine)]
    #[case::from_fr_9a_plus(French::NineAPlus, Ircra::Thirty)]
    #[case::from_fr_9b(French::NineB, Ircra::ThirtyOne)]
    #[case::from_fr_9b_plus(French::NineBPlus, Ircra::ThirtyTwo)]
    #[case::from_fr_9c(French::NineC, Ircra::ThirtyThree)]
    /// conversion eyballed from IRCRA Reporting Scale Table
    fn converts_from_french(#[case] french: French, #[case] expected: Ircra) {
        let grade: Grade = Grade::from(french);
        let ircra_grade: Ircra = Ircra::from(grade);
        assert_eq!(ircra_grade, expected);
    }

    #[rstest]
    #[case(Ircra::One, "1")]
    #[case(Ircra::Two, "2")]
    #[case(Ircra::Three, "3")]
    #[case(Ircra::Four, "4")]
    #[case(Ircra::Five, "5")]
    #[case(Ircra::Six, "6")]
    #[case(Ircra::Seven, "7")]
    #[case(Ircra::Eight, "8")]
    #[case(Ircra::Nine, "9")]
    #[case(Ircra::Ten, "10")]
    #[case(Ircra::Eleven, "11")]
    #[case(Ircra::Twelve, "12")]
    #[case(Ircra::Thirteen, "13")]
    #[case(Ircra::Fourteen, "14")]
    #[case(Ircra::Fifteen, "15")]
    #[case(Ircra::Sixteen, "16")]
    #[case(Ircra::Seventeen, "17")]
    #[case(Ircra::Eighteen, "18")]
    #[case(Ircra::Nineteen, "19")]
    #[case(Ircra::Twenty, "20")]
    #[case(Ircra::TwentyOne, "21")]
    #[case(Ircra::TwentyTwo, "22")]
    #[case(Ircra::TwentyThree, "23")]
    #[case(Ircra::TwentyFour, "24")]
    #[case(Ircra::TwentyFive, "25")]
    #[case(Ircra::TwentySix, "26")]
    #[case(Ircra::TwentySeven, "27")]
    #[case(Ircra::TwentyEight, "28")]
    #[case(Ircra::TwentyNine, "29")]
    #[case(Ircra::Thirty, "30")]
    #[case(Ircra::ThirtyOne, "31")]
    #[case(Ircra::ThirtyTwo, "32")]
    #[case(Ircra::ThirtyThree, "33")]
    fn ircra_display_returns_correct_grade(#[case] ircra: Ircra, #[case] expected: &str) {
        assert_eq!(ircra.to_string(), expected);
    }
}
