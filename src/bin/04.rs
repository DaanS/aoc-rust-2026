advent_of_code::solution!(4);

fn parse_input(input: &str) -> Vec<&str> {
    input.trim().lines().map(str::trim).collect()
}

fn chars_compatible(a: u8, b: u8) -> bool {
    a == b || a == b'?' || b == b'?'
}

fn merge_stamp(s1: &[u8], s2: &[u8]) -> Option<Vec<u8>> {
    let mut merged = Vec::with_capacity(s1.len().min(s2.len()));
    for (&c1, &c2) in s1.iter().zip(s2.iter()) {
        if !chars_compatible(c1, c2) {
            return None;
        }
        merged.push(if c1 != b'?' { c1 } else { c2 });
    }
    Some(merged)
}

fn subslices_compatible(line: &str, subslice_len: usize) -> bool {
    if subslice_len == 0 || subslice_len > line.len() { panic!("Invalid length for subslices_compatible"); }

    let subslice_count = line.len() / subslice_len + if line.len() % subslice_len != 0 { 1 } else { 0 };
    for len in 1..=subslice_len {
        let mut stamp = line.as_bytes()[0..len].to_vec();
        for j in 1..subslice_count {
            if let Some(new_stamp) = merge_stamp(&stamp, &line.as_bytes()[j * subslice_len..((j + 1) * subslice_len).min(line.len())]) {
                stamp = new_stamp;
            } else {
                return false;
            }
        }
    }

    true
}

fn shortest_compatible_subslices(line: &str) -> usize {
    for subslice_len in 1..=line.len() {
        if subslices_compatible(line, subslice_len) {
            return subslice_len;
        }
    }
    line.len()
}

pub fn part_one(input: &str) -> Option<u64> {
    let lines = parse_input(input);
    let mut total = 0;
    for line in lines {
        total += shortest_compatible_subslices(line);
    }
    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let line = parse_input(input).concat();
    Some(shortest_compatible_subslices(&line) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("rgbrgbrgbr"), Some(3));
        assert_eq!(part_one("??bg?v??"), Some(4));
        assert_eq!(part_one("?rv"), Some(2));
        assert_eq!(part_one("o??v???y"), Some(5));
        assert_eq!(part_one("???"), Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
