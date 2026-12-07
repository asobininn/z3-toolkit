//! The zebra puzzle. Five houses stand in a row, numbered 0 to 4 from the left.
//! Each house has its own color, and each owner their own nationality, drink, smoke and pet.
//!
//! 1. There are five houses.
//! 2. The Englishman lives in the red house.
//! 3. The Spaniard owns the dog.
//! 4. Coffee is drunk in the green house.
//! 5. The German drinks tea.
//! 6. The green house is immediately to the right of the ivory house.
//! 7. The Old Gold smoker owns snails.
//! 8. Kools are smoked in the yellow house.
//! 9. Milk is drunk in the middle house.
//! 10. The Norwegian lives in the first house.
//! 11. The Chesterfield smoker lives next to the man with the fox.
//! 12. Kools are smoked in the house next to the house where the horse is kept.
//! 13. The Lucky Strike smoker drinks orange juice.
//! 14. The Japanese smokes Parliaments.
//! 15. The Norwegian lives next to the blue house.
//!
//! Who drinks water? Who owns the zebra?

use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Color {
    Red,
    Green,
    Ivory,
    Yellow,
    Blue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Nation {
    English,
    Spanish,
    German,
    Norwegian,
    Japanese,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Drink {
    Coffee,
    Tea,
    Milk,
    Juice,
    Water,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Smoke {
    OldGold,
    Kools,
    Chesterfiled,
    LuckyStrike,
    Parliament,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Pet {
    Dog,
    Snails,
    Fox,
    Horse,
    Zebra,
}
use {Color::*, Drink::*, Nation::*, Pet::*, Smoke::*};

fn main() -> Result<(), Failure> {
    let houses = (0..5).domain();
    let color = Color::all().equiv("color", &houses);
    let nation = Nation::all().equiv("nation", &houses);
    let drink = Drink::all().equiv("drink", &houses);
    let smoke = Smoke::all().equiv("smoke", &houses);
    let pet = Pet::all().equiv("pet", &houses);

    let mut s = Solver::new();
    constraints!(s;
        "2": nation.to[English] == color.to[Red],
        "3": nation.to[Spanish] == pet.to[Dog],
        "4": color.to[Green] == drink.to[Coffee],
        "5": nation.to[German] == drink.to[Tea],
        "6": color.to[Green] == color.to[Ivory] + 1,
        "7": smoke.to[OldGold] == pet.to[Snails],
        "8": color.to[Yellow] == smoke.to[Kools],
        "9": drink.to[Milk] == 2,
        "10": nation.to[Norwegian] == 0,
        "11": smoke.to[Chesterfiled] - pet.to[Fox] in [-1, 1],
        "12": smoke.to[Kools] - pet.to[Horse] in [-1, 1],
        "13": smoke.to[LuckyStrike] == drink.to[Juice],
        "14": nation.to[Japanese] == smoke.to[Parliament],
        "15": nation.to[Norwegian] - color.to[Blue] in [-1, 1],
    );

    let m = s.solve()?;
    let (colors, nations, drinks, smokes, pets) = (
        m.get(&color.inv)?,
        m.get(&nation.inv)?,
        m.get(&drink.inv)?,
        m.get(&smoke.inv)?,
        m.get(&pet.inv)?,
    );
    for house in 0..5 {
        let row = [
            format!("{:?}", colors[&house]),
            format!("{:?}", nations[&house]),
            format!("{:?}", drinks[&house]),
            format!("{:?}", smokes[&house]),
            format!("{:?}", pets[&house]),
        ];
        println!(
            "{house}: {}",
            row.map(|ceil| format!("{ceil:<13}")).concat().trim_end()
        );
    }

    let water = m.get(&drink.to)?[&Water];
    // Compose the bijections: pet → house → nation is "the owner of each pet".
    let owner = pet.to.clone() >> nation.inv.clone();
    println!(
        "water: {:?}, zebra: {:?}",
        nations[&water],
        m.get(&owner[Zebra])?
    );
    Ok(())
}
