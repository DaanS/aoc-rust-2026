advent_of_code::solution!(6);
use std::collections::HashMap;

fn parse_input(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut map = HashMap::new();
    for line in input.lines().map(str::trim) {
        let (start_str, conn_str) = line.split_once('-').unwrap();
        let start = start_str.parse::<u64>().unwrap();
        for conn in conn_str.trim().split(',').map(|c| c.parse::<u64>().unwrap()) {
            map.entry(start).or_insert_with(Vec::new).push(conn);
            map.entry(conn).or_insert_with(Vec::new).push(start);
        }
    }
    map
}

fn get_used_connections(grid: &Vec<Vec<u64>>, (x, y): (usize, usize)) -> Vec<u64> {
    let mut used = Vec::new();
    if x > 0 { used.push(grid[y][x - 1]); }
    if y > 0 { used.push(grid[y - 1][x]); }
    if x < grid[0].len() - 1 { used.push(grid[y][x + 1]); }
    // for now we only consider left, top, and right neighbors
    used
}

fn get_unused_connections(grid: &Vec<Vec<u64>>, (x, y): (usize, usize), map: &HashMap<u64, Vec<u64>>) -> Vec<u64> {
    let used = get_used_connections(grid, (x, y));
    map[&grid[y][x]].iter().filter(|c| !used.contains(c)).cloned().collect()
}

fn build_grid(map: &HashMap<u64, Vec<u64>>) -> Vec<Vec<u64>> {
    let side_len = map.len().isqrt();
    let mut grid = vec![vec![0u64; side_len]; side_len];
    
    for y in 0..side_len {
        for x in 0..side_len {
            if (x, y) == (0, 0) { // fix the first corner
                let mut corners = map.iter().filter(|(_, conns)| conns.len() == 2).collect::<Vec<_>>();
                corners.sort();
                grid[y][x] = *corners[0].0;
            } else if y == 0 {
                let mut candidates = map[&grid[y][x - 1]].iter().filter(|c| map[c].len() < 4);
                let mut pick = *candidates.next().unwrap();
                if x > 1 && grid[y][x - 2] == pick { pick = *candidates.next().unwrap(); }
                grid[y][x] = pick;
            } else {
                let candidates = get_unused_connections(&grid, (x, y - 1), &map);
                grid[y][x] = *candidates.first().unwrap();
            }
        }
    }
    grid
}

pub fn part_one(input: &str) -> Option<u64> {
    let map = parse_input(input);
    let grid = build_grid(&map);
    let mid_idx = grid.len() / 2;
    Some(grid[mid_idx][mid_idx])
}

fn get_coords(grid: &Vec<Vec<u64>>, value: u64) -> (isize, isize) {
    for (y, row) in grid.iter().enumerate() {
        for (x, &v) in row.iter().enumerate() {
            if v == value {
                return (x as isize, y as isize);
            }
        }
    }
    panic!("Value not found in grid");
}

fn distance(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (b.0 - a.0, b.1 - a.1)
}

fn translate(point: (isize, isize), offset: (isize, isize)) -> (isize, isize) {
    (point.0 + offset.0, point.1 + offset.1)
}

fn rotate_once(point: (isize, isize), center: (isize, isize)) -> (isize, isize) {
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    (center.0 - dy, center.1 + dx)
}

fn flip_vert(point: (isize, isize), center: (isize, isize)) -> (isize, isize) {
    let dy = point.1 - center.1;
    (point.0, center.1 - dy)
}

fn fix_grid(cur_1: (isize, isize), cur_2: (isize, isize), wanted_1: (isize, isize), wanted_2: (isize, isize), cur_mid: (isize, isize)) {
    let cur_dist = distance(cur_1, cur_2);
    let wanted_dist = distance(wanted_1, wanted_2);

    println!("cur_dist: {:?}, wanted_dist: {:?}", cur_dist, wanted_dist);

    let maybe_dist = rotate_once(cur_dist, (0, 0));

    println!("maybe_dist: {:?}", maybe_dist);
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = parse_input(input);
    let grid = build_grid(&map);

    fix_grid(
        get_coords(&grid, 1),
        get_coords(&grid, 2),
        (47, 30),
        (29, 59),
        (grid.len() as isize / 2, grid.len() as isize / 2)
    );
    fix_grid(
        get_coords(&grid, 1),
        get_coords(&grid, 3),
        (47, 30),
        (56, 35),
        (grid.len() as isize / 2, grid.len() as isize / 2)
    );

    let center = (grid.len() as isize / 2, grid.len() as isize / 2);
    let d = distance(rotate_once(get_coords(&grid, 1), center), (47, 30));
    let res = translate(rotate_once(get_coords(&grid, 2026), center), d);
    println!("res: {:?}", res);
    None
}

fn cross(a: (isize, isize), b: (isize, isize)) -> isize {
    a.0 * b.1 - a.1 * b.0
}

pub fn part_two_copilot(input: &str) -> Option<String> {
    let grid = build_grid(&parse_input(input));
    let (w1, w2, w3) = ((47, 30), (29, 59), (56, 35));

    let g1 = get_coords(&grid, 1);
    let u = distance(g1, get_coords(&grid, 2));
    let v = distance(g1, get_coords(&grid, 3));
    let t = distance(g1, get_coords(&grid, 2026));
    let (wu, wv) = (distance(w1, w2), distance(w1, w3));

    let det = cross(u, v);
    let (a, b) = (cross(t, v), cross(u, t));
    let x = w1.0 + (a * wu.0 + b * wv.0) / det;
    let y = w1.1 + (a * wu.1 + b * wv.1) / det;
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let map = parse_input(&advent_of_code::template::read_file("inputs", DAY));
        let light_count = map.len();
        assert_eq!(light_count % 2, 1);
        let side_len = light_count.isqrt();
        assert_eq!(side_len * side_len, light_count);
        assert_eq!(map.iter().filter(|(_, conns)| conns.len() == 2).count(), 4);
        assert_eq!(map.iter().filter(|(_, conns)| conns.len() == 3).count(), (side_len - 2) * 4);
        assert!(map.iter().all(|(_, conns)| conns.len() >= 2 && conns.len() <= 4));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two_copilot() {
        let result = part_two_copilot(&advent_of_code::template::read_file("inputs", DAY));
        println!("{:?}", result);
        assert!(result.is_some());
    }
}
