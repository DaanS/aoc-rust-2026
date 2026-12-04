advent_of_code::solution!(2);

use std::collections::HashMap;

fn precompute_distance(order: &str) -> HashMap<(char, char), usize> {
    let char_positions = order.chars().enumerate().map(|(idx, ch)| (ch, idx)).collect::<HashMap<_, _>>();

    let mut distances = HashMap::new();
    for (&from_char, &from_pos) in &char_positions {
        for (&to_char, &to_pos) in &char_positions {
            let mut distance = to_pos as isize - from_pos as isize;
            if distance <= 0 { distance += order.len() as isize; }
            distances.insert((from_char, to_char), distance as usize);
        }
    }
    distances
}

pub fn part_one(input: &str) -> Option<u64> {
    let distances = precompute_distance("roygbv");
    let mut cur_char = 'r';
    let mut total_distance = 0;
    for next_char in input.chars() {
        if !next_char.is_alphabetic() { continue; }
        total_distance += distances[&(cur_char, next_char)];
        cur_char = next_char;
    }
    Some(total_distance as u64)
}

fn find_farthest_char(cur_char: char, counts: &HashMap<char, usize>, distances: &HashMap<(char, char), usize>) -> char {
    let mut farthest_char = cur_char;
    let mut max_distance = 0;
    for &ch in counts.keys() {
        let distance = distances[&(cur_char, ch)];
        if distance > max_distance {
            max_distance = distance;
            farthest_char = ch;
        }
    }
    farthest_char
}

pub fn part_two(input: &str) -> Option<u64> {
    let order = "roygbv";
    let distances = precompute_distance(order);
    let mut counts = order.chars().map(|ch| (ch, input.chars().filter(|c| *c == ch).count())).filter(|(_, count)| *count > 0).collect::<HashMap<_, _>>();

    let mut total_distance = 0;
    let mut cur_char = 'r';
    while !counts.is_empty() {
        if !counts.is_empty() {
            let prev_char = cur_char;
            cur_char = find_farthest_char(cur_char, &counts, &distances);
            total_distance += distances[&(prev_char, cur_char)];
        }
        total_distance += (counts[&cur_char] - 1) * 6;
        counts.remove(&cur_char);
    }
    Some(total_distance as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));

        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
