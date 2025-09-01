use rand::Rng;
use std::thread::sleep;
use std::time::Duration;
use std::io::{self, Write};

const WIDTH: usize = 30;
const HEIGHT: usize = 15;
const GENERATIONS: usize = 100;
const ALIVE: char = '▪';
const DEAD: char = ' ';

fn main() {
    let mut grid = random_grid();
    for _ in 0..GENERATIONS {
        print!("\x1B[2J\x1B[1;1H");
        print_grid(&grid);
        grid = next_generation(&grid);
        sleep(Duration::from_millis(150));
    }
}

fn random_grid() -> Vec<Vec<bool>> {
    let mut rng = rand::thread_rng();
    (0..HEIGHT)
        .map(|_| (0..WIDTH).map(|_| rng.gen_bool(0.3)).collect())
        .collect()
}

fn print_grid(grid: &[Vec<bool>]) {
    for row in grid {
        for &cell in row {
            print!("{}", if cell {ALIVE} else { DEAD });
        }
        println!();
    }
    io::stdout().flush().unwrap();
}

fn next_generation(grid: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let mut new_grid = vec![vec![false; WIDTH]; HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let alive_neighbors = count_alive_neighbors(grid, x, y);
            new_grid[y][x] = match (grid[y][x], alive_neighbors) {
                (true, 2) | (true, 3) => true,
                (false, 3) => true,
                _ => false,
            }
        }
    }
    new_grid
}

fn count_alive_neighbors(grid: &[Vec<bool>], x: usize, y: usize) -> usize {
    let mut count = 0;
    for dy in [-1, 0, 1].iter().cloned() {
        for dx in [-1, 0, 1].iter().cloned() {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && nx < WIDTH as isize && ny >= 0 && ny < HEIGHT as isize {
                if grid[ny as usize][nx as usize] {
                    count += 1;
                }
            }
        }
    }
    count
}
