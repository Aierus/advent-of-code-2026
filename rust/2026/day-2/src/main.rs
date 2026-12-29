//! <https://adventofcode.com/2026/day/2>
framework::advent_def!(2026 day 2, part_1, part_2);

// Desc: Navigate through a str roygbv by index and sum total distance
fn part_1(input: &str) -> usize {
    let mut absolute_pos = 0;
    let mut relative_pos = 0;

    let elements = ['r', 'o', 'y', 'g', 'b', 'v'];

    for char in input.trim_end().chars() {
        for _ in elements {
            absolute_pos += 1;
            relative_pos += 1;
            relative_pos %= 6;

            if char == elements[relative_pos] {
                break;
            }
        }
    }

    absolute_pos
}

// Desc: Navigate through a str roygbv by index and sum total distance
// But you can rearrange roygbv to get the largest answer
fn part_2(input: &str) -> usize {
    let mut absolute_pos = 0;
    let mut relative_pos = 0;

    let elements = ['r', 'o', 'y', 'g', 'b', 'v'];
    let max_dist_elements = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut chars: Vec<char> = input.trim_end().chars().collect();

    let rank = |c: &char| {
        max_dist_elements
            .iter()
            .position(|element| element == c)
            .expect("expected a character in roygbv")
    };

    chars.sort_by_key(rank);

    for char in chars {
        for _ in max_dist_elements {
            absolute_pos += 1;
            relative_pos += 1;
            relative_pos %= 6;

            if char == elements[relative_pos] {
                break;
            }
        }
    }

    absolute_pos
}
