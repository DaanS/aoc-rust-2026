advent_of_code::solution!(1);

use std::collections::HashMap;

fn parse_input(input: &str) -> Vec<u64> {
    input.lines().filter_map(|line| line.parse().ok()).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let numbers = parse_input(input);
    let mut number_counts = HashMap::new();
    for number in numbers {
        number_counts
            .entry(number)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut product = 1;
    for _ in 1..=3 {
        let max_count2 = number_counts.values().max().unwrap();
        let max_value = number_counts
            .iter()
            .find_map(|(&key, &value)| {
                if value == *max_count2 {
                    Some(key)
                } else {
                    None
                }
            })
            .unwrap();
        product *= max_value;
        number_counts.remove(&max_value);
    }
    Some(product)
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers = parse_input(input);
    let mut number_counts = HashMap::new();
    for number in numbers {
        number_counts
            .entry(number)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut product = 1;
    for _ in 1..=3 {
        let max_count2 = number_counts.values().min().unwrap();
        let max_value = number_counts
            .iter()
            .find_map(|(&key, &value)| {
                if value == *max_count2 {
                    Some(key)
                } else {
                    None
                }
            })
            .unwrap();
        product *= max_value;
        number_counts.remove(&max_value);
    }
    Some(product)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
