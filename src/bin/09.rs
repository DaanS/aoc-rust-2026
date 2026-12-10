advent_of_code::solution!(9);

use advent_of_code::Grid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Open,
    Obstructed,
    Vert,
    Hor,
    F,
    S,
    J,
    L,
}

impl Tile {
    pub fn base_score(&self) -> u64 {
        match self {
            Tile::Vert => 2,
            Tile::Hor => 3,
            Tile::F => 5,
            Tile::S => 7,
            Tile::J => 13,
            Tile::L => 11,
            _ => 0,
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Open,
            '#' => Tile::Obstructed,
            'F' => Tile::F,
            '7' => Tile::S,
            'J' => Tile::J,
            'L' => Tile::L,
            '|' => Tile::Vert,
            '-' => Tile::Hor,
            _ => panic!("Invalid tile character"),
        }
    }
}

impl From<Tile> for char {
    fn from(tile: Tile) -> Self {
        match tile {
            Tile::Open => '.',
            Tile::Obstructed => '#',
            Tile::F => 'F',
            Tile::S => '7',
            Tile::J => 'J',
            Tile::L => 'L',
            Tile::Vert => '|',
            Tile::Hor => '-',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl From<Direction> for (isize, isize) {
    fn from(dir: Direction) -> Self {
        match dir {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}

fn get_tile_options((up, down, left, right): (bool, bool, bool, bool)) -> Vec<Tile> {
    let mut options = Vec::new();
    if up && down {
        options.push(Tile::Vert);
    }
    if left && right {
        options.push(Tile::Hor);
    }
    if down && right {
        options.push(Tile::F);
    }
    if down && left {
        options.push(Tile::S);
    }
    if up && left {
        options.push(Tile::J);
    }
    if up && right {
        options.push(Tile::L);
    }
    options
}

fn get_neighbour((x, y): (usize, usize), grid: &Grid<Tile>, dir: Direction) -> Tile {
    let (dx, dy): (isize, isize) = dir.into();
    let nx = x as isize + dx;
    let ny = y as isize + dy;
    if nx < 0 || ny < 0 || nx >= grid.width as isize || ny >= grid.height as isize {
        return Tile::Obstructed;
    }
    grid.at(nx as usize, ny as usize)
}

fn is_open((x, y): (usize, usize), grid: &Grid<Tile>, dir: Direction) -> bool {
    let tile = get_neighbour((x, y), grid, dir);
    match tile {
        Tile::Open => true,
        Tile::Obstructed => false,
        Tile::Vert => dir == Direction::Up || dir == Direction::Down,
        Tile::Hor => dir == Direction::Left || dir == Direction::Right,
        Tile::F => dir == Direction::Up || dir == Direction::Left,
        Tile::S => dir == Direction::Up || dir == Direction::Right,
        Tile::J => dir == Direction::Down || dir == Direction::Right,
        Tile::L => dir == Direction::Down || dir == Direction::Left,
    }
}

fn is_needed((x, y): (usize, usize), grid: &Grid<Tile>, dir: Direction) -> bool {
    let tile = get_neighbour((x, y), grid, dir);
    tile != Tile::Open && is_open((x, y), grid, dir)
}

fn try_fill_tile((x, y): (usize, usize), grid: &mut Grid<Tile>) -> Option<Tile> {
    let options = get_tile_options((
        is_open((x, y), grid, Direction::Up),
        is_open((x, y), grid, Direction::Down),
        is_open((x, y), grid, Direction::Left),
        is_open((x, y), grid, Direction::Right),
    ));
    if options.is_empty() {
        None
    } else if options.len() > 1 {
        let options = get_tile_options((
            is_needed((x, y), grid, Direction::Up),
            is_needed((x, y), grid, Direction::Down),
            is_needed((x, y), grid, Direction::Left),
            is_needed((x, y), grid, Direction::Right),
        ));
        if options.is_empty() {
            None
        } else {
            Some(options[0])
        }
    } else {
        Some(options[0])
    }
}

fn try_fill_grid(grid: &mut Grid<Tile>) -> u64 {
    let mut filled = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.at(x, y) != Tile::Open {
                continue;
            }
            if let Some(tile) = try_fill_tile((x, y), grid) {
                grid.set(x, y, tile);
                filled += 1;
            }
        }
    }
    filled
}

fn score(grid: &Grid<Tile>) -> u64 {
    let mut score = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            let pos_factor = 1 + y as u64 + (x * 1000) as u64;
            let base_score = grid.at(x, y).base_score();
            score += pos_factor * base_score;
        }
    }
    score
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = Grid::parse(input);
    let mut done = false;
    while !done {
        let filled = try_fill_grid(&mut grid);
        done = filled == 0;
    }
    Some(score(&grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score() {
        let input = "\
        F-7\n\
        |#|\n\
        L-J";
        let grid = Grid::parse(input);
        assert_eq!(score(&grid), 50104); // Example calculation
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
