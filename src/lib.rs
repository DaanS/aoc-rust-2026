pub mod template;

// Use this file to add helper functions and additional modules.

pub struct Grid<Tile: From<char> + Into<char> + Clone + Copy> {
    tiles: Vec<Vec<Tile>>,
    pub width: usize,
    pub height: usize,
}

impl<Tile: From<char> + Into<char> + Clone + Copy> Grid<Tile> {
    pub fn at(&self, x: usize, y: usize) -> Tile {
        self.tiles[y][x]
    }

    pub fn set(&mut self, x: usize, y: usize, tile: Tile) {
        self.tiles[y][x] = tile;
    }

    pub fn print(&self) {
        for row in &self.tiles {
            for &tile in row {
                print!("{}", tile.into());
            }
            println!();
        }
    }

    pub fn parse(input: &str) -> Self {
        let tiles = input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.chars().map(|c| Tile::from(c)).collect::<Vec<Tile>>())
            .collect::<Vec<Vec<Tile>>>();
        let height = tiles.len();
        let width = if height > 0 { tiles[0].len() } else { 0 };
        Self {
            tiles,
            width,
            height,
        }
    }
}
