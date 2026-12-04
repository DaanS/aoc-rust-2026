advent_of_code::solution!(3);

use advent_of_code::Grid;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Tile {
    Open,
    Tree,

}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Open,
            '#' => Tile::Tree,
            _ => panic!("Invalid character for Tile"),
        }
    }
}
impl Into<char> for Tile {
    fn into(self) -> char {
        match self {
            Tile::Open => '.',
            Tile::Tree => '#',
        }
    }
}

fn check_rotated_square(grid: &Grid<Tile>, (x, y): (usize, usize), (x_offset, y_offset): (usize, usize)) -> bool {
    let (x, y, x_offset, y_offset) = (x as isize, y  as isize, x_offset as isize, y_offset as isize);
    let coords = [
        (x + x_offset, y + y_offset),
        (x - y_offset, y + x_offset),
        (x + x_offset - y_offset, y + x_offset + y_offset)
    ];

    if coords.iter().any(|&(x, y)| x < 0 || y < 0 || x >= grid.width as isize || y >= grid.height as isize) { return false; }
    coords.iter()
        .map(|&(x, y)| grid.at(x as usize, y as usize))
        .all(|tile| tile == Tile::Tree)
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = crate::Grid::<Tile>::parse(input);
    let mut squares = 0;
    for y in 0..grid.height - 1 {
        for x in 0..grid.width - 1 {
            if grid.at(x, y) == Tile::Tree {
                let max_x_offset = grid.width - x -1;
                let max_y_offset = grid.height - y - 1;
                let max_offset = max_x_offset.min(max_y_offset);
                for i in 1..=max_offset {
                    if [(x + i, y), (x, y + i), (x + i, y + i)]
                            .map(|(x, y)| grid.at(x, y))
                            .iter().all(|&tile| tile == Tile::Tree) {
                        squares += 1;
                    }
                }
            }
        }
    }
    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = crate::Grid::<Tile>::parse(input);
    let mut squares = 0;
    for y in 0..(grid.height - 1) {
        for x in (0..grid.width - 1) {
            if grid.at(x, y) == Tile::Tree {
                let max_x_offset = grid.width - x - 1;
                let max_y_offset = grid.height - y - 1;
                for y_offset in 0..=max_y_offset {
                    for x_offset in 1..=max_x_offset {
                        if check_rotated_square(&grid, (x, y), (x_offset, y_offset)) {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }
}
