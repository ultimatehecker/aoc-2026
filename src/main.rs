use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day1.txt").expect("Failed to read input for this part");
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let id: u64 = line.trim().parse().expect("Input contains invalid data");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut frequencies: Vec<(u64, u64)> = counts.into_iter().collect();
    frequencies.sort_by(|a, b| b.1.cmp(&a.1));

    let part_one_answer = frequencies[0].0 * frequencies[1].0 * frequencies[2].0;
    println!("The three most common ids are {}, {} and {}. The product between the three is: {}", frequencies[0].0, frequencies[1].0, frequencies[2].0, part_one_answer);

    frequencies.sort_by(|a, b| a.1.cmp(&b.1));

    let part_two_answer = frequencies[0].0 * frequencies[1].0 * frequencies[2].0;
    println!("The three least common ids are {}, {}, {}. The product between the three is: {}", frequencies[0].0, frequencies[1].0, frequencies[2].0, part_two_answer);
}
