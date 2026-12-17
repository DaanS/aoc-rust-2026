use std::{collections::HashMap, hash::Hash};

use advent_of_code::Grid;

advent_of_code::solution!(12, 1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Wall,
    Empty,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Tile::Wall,
            '.' => Tile::Empty,
            _ => panic!("Invalid tile character"),
        }
    }
}

impl From<Tile> for char {
    fn from(tile: Tile) -> Self {
        match tile {
            Tile::Wall => '#',
            Tile::Empty => '.',
        }
    }
}

fn parse_input(input: &str) -> HashMap<char, (Grid<char>, Grid<Tile>)> {
    let mut result = HashMap::new();

    // Each room consists of three blank-line separated blocks: header, symbol grid, tile grid.
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in input.lines().map(str::trim) {
        if line.is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }

    for room in blocks.chunks(3) {
        let [header, symbols, tiles] = room else {
            panic!("Incomplete room definition");
        };
        let name = header[0]
            .strip_prefix("Room \"")
            .and_then(|rest| rest.strip_suffix("\":"))
            .and_then(|name| name.chars().next())
            .expect("Invalid room header");
        result.insert(
            name,
            (
                Grid::parse(&symbols.join("\n")),
                Grid::parse(&tiles.join("\n")),
            ),
        );
    }

    result
}

enum Paths {
    Horizontal,
    Vertical,
    LeftUp,
    UpRight,
    RightDown,
    DownLeft,
}

fn precalc_mundane_costs(mundane: &Grid<Tile>) -> HashMap<Paths, Option<u64>> {
    let mut costs = HashMap::new();

    costs
}

pub fn part_one(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let rooms = parse_input(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(rooms.len(), 4);
        let (symbols, tiles) = &rooms[&'t'];
        assert_eq!((symbols.width, symbols.height), (5, 5));
        assert_eq!((tiles.width, tiles.height), (5, 5));
        assert_eq!(symbols.at(1, 0), '9');
        assert_eq!(char::from(tiles.at(3, 3)), '#');
        assert_eq!(char::from(tiles.at(2, 3)), '.');
    }

    #[test]
    fn test_all_doors_match() {
        let rooms = parse_input(&advent_of_code::template::read_file("inputs", DAY));
        for (_, mundane) in rooms.values() {
            assert_eq!(mundane.width, mundane.height);
            let mid = mundane.width / 2;
            assert_eq!(mundane.at(mid, 0), Tile::Empty);
            assert_eq!(mundane.at(mid, mundane.height - 1), Tile::Empty);
            assert_eq!(mundane.at(0, mid), Tile::Empty);
            assert_eq!(mundane.at(mundane.width - 1, mid), Tile::Empty);
        }
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
