//! <https://adventofcode.com/2026/day/1>
framework::advent_def!(2026 day 1, part_1, part_2);

use std::collections::HashMap;
use std::num::ParseIntError;

// Desc: Find the 3 most common integers in a list and multiply them
fn part_1(input: &str) -> Result<i32, ParseIntError> {
    let mut tally = HashMap::new();

    for line in input.lines() {
        match line.parse::<i32>() {
            Ok(n) => {
                let count = tally.entry(n).or_insert(1);
                // println!("Count for {n} is {count}");
                *count += 1;
            }
            Err(e) => return Err(e),
        }
    }

    // Sort a hashmap by value?
    let mut sorted: Vec<(&i32, &i32)> = tally.iter().collect();
    sorted.sort_by_key(|a| a.1);
    // Reverse to get _descending_ order (i.e largest values first)
    sorted.reverse();

    // println!(
    //     "Three most common values: {:?} (count {:?}) {:?} (count {:?}) {:?} (count {:?})",
    //     sorted[0].0, sorted[0].1, sorted[1].0, sorted[1].1, sorted[2].0, sorted[2].1
    // );

    Ok(sorted[0].0 * sorted[1].0 * sorted[2].0)
}

// Desc: Find the 3 least common integers in a list and multiply them
// Same as above, just without the reversal
fn part_2(input: &str) -> Result<i32, ParseIntError> {
    let mut tally = HashMap::new();

    for line in input.lines() {
        // Alternative syntax for `match`
        let n = line.parse::<i32>()?;
        let count = tally.entry(n).or_insert(1);
        *count += 1;
    }

    let mut sorted: Vec<(&i32, &i32)> = tally.iter().collect();
    sorted.sort_by_key(|a| a.1);

    Ok(sorted[0].0 * sorted[1].0 * sorted[2].0)
}
