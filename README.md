# climbing-grades
Rock climbing grades conversion utility based on the [IRCRA Reporting Grades](https://ircra.rocks/reporting-grades-in-climbing-research/) conversion table.

## Supported systems
### Universal
- [x] IRCRA Reporting Scale
- [x] Custom Gym Scale
### Sport & Traditional climbing
- [x] French
- [ ] Yosemite Decimal System
- [ ] UIAA
### Bouldering
- [x] Fontainebleau
- [ ] Vermin (V-scale)

## Installation
```toml
[dependencies]
climbing-grades = "0.1"
```

## Quick start
```rust
use climbing_grades::*;
use std::{collections::HashSet, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    // convert from other scales to the IRCRA Reporting Scale
    let french_seven_a = French::SevenA;
    println!("Converting {} to the IRCRA Reporting Scale ...", french_seven_a);
    let ircra_conversion_of_seven_a = Ircra::from(french_seven_a);
    println!("The IRCRA equivalent of {} is {}", french_seven_a, ircra_conversion_of_seven_a);

    // convert between any other scales
    println!("{} => {}", Font::SevenA, French::from(Font::SevenA));
    println!("{} => {}", Ircra::TwentyOne, Font::from(Ircra::TwentyOne));

    // You can also create a custom grading context i.e. the color coding of your local indoor gym.
    // Custom grading contexts must be derived from an established and supported grading context.
    // First you define the mappings from the "normal scale" to your custom one. The mappings are
    // "grade ranges" and are not allowed to overlap. In the example below the gym defines
    // everything from Font 1 to Font 4+ as EASY and then from Font 5 to Font 6B as HARD. With the
    // mapping you can build your custom grade context and use it to convert between any scales.
    let mappings = HashSet::from([
        CustomMapping::new(Font::One, Font::FourPlus, String::from("EASY")),
        CustomMapping::new(Font::Five, Font::SixB, String::from("HARD")),
    ]);
    let gym_context = CustomGradeContext::<Font>::new(mappings)?;

    // convert between custom scales and any other scales (note the difference in syntax .from and ::from)
    println!("{} => {}", Font::SixA, gym_context.from(Font::SixA));
    println!("{} => {}", gym_context.climbing_grade("EASY")?, Ircra::from(gym_context.climbing_grade("EASY")?));
    Ok(())
}
```


## License

Licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
