pub struct Grid {
    cells: Vec<Vec<bool>>,
}

impl Grid {
    pub fn parse(input: &str) -> Self {
        Grid {
            cells: input
                .lines()
                .map(|line| line.chars().map(|c| c == '#').collect())
                .collect(),
        }
    }
    pub fn is_tree(&self, (x, y): (usize, usize)) -> bool {
        self.cells
            .get(y)
            .and_then(|row| row.get(x))
            .copied()
            .unwrap_or(false)
    }
    pub fn get_tree_columns(&self, y: usize) -> Vec<usize> {
        self.cells[y]
            .iter()
            .enumerate()
            .filter(|&(_, &tree)| tree)
            .map(|(x, __)| x)
            .collect()
    }
    pub fn height(&self) -> usize {
        self.cells.len()
    }
    pub fn width(&self) -> usize {
        self.cells[0].len()
    }

    pub fn trees(&self) -> Vec<(i32, i32)> {
        let mut trees: Vec<(i32, i32)> = Vec::new();
        for i in 0..self.width() {
            for j in 0..self.height() {
                if self.is_tree((i, j)) {
                    trees.push((i as i32, j as i32))
                }
            }
        }
        trees
    }
    pub fn uis_tree(&self, (x, y): (i32, i32)) -> bool {
        // Wrapper for is_tree that supports signed integers ugh
        x >= 0 && y >= 0 && self.is_tree((x as usize, y as usize))
    }
}

pub fn part1(input: &str) -> String {
    let grid = Grid::parse(input);
    let mut count = 0;

    for i in 0..grid.height() {
        let trees = grid.get_tree_columns(i);
        // If there's only one tree in a row square not possible
        if trees.len() <= 1 {
            continue;
        }
        // Otherwise find the start+offset and check for corners
        for (j, &x1) in trees.iter().enumerate() {
            for &x2 in &trees[j + 1..] {
                // find each of the tree pairs
                // for each pair, see if their two corners exist by jumping to the row
                // that corresponds with this row + the distance between them and then checking
                // the 0th and nth index locations
                let new_row = (x2 - x1) + i;
                if grid.is_tree((x1, new_row)) && grid.is_tree((x2, new_row)) {
                    count += 1
                }
            }
        }
    }

    count.to_string()
}

pub fn part2(input: &str) -> String {
    let grid = Grid::parse(input);
    //let mut count = 0;

    let trees = grid.trees();

    trees
        .iter() // for x in trees
        .flat_map(|p| trees.iter().map(move |&q| (p, q)))
        .filter(|&((x1, y1), (x2, y2))| {
            let (dx, dy) = (x2 - x1, y2 - y1);
            dx > 0
                && dy >= 0
                && (true || dy == 0)
                && grid.uis_tree((x1 - dy, y1 + dx))
                && grid.uis_tree((x2 - dy, y2 + dx))
        })
        .count()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day03-example.txt");
    const EXAMPLE2: &str = include_str!("../../inputs/day03-example2.txt");
    const EXAMPLE3: &str = include_str!("../../inputs/day03-example-three.txt");
    const SOLUTION_ONE: &str = "5";
    const SOLUTION_TWO: &str = "30";
    const SOLUTION_THREE: &str = "5";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), SOLUTION_ONE.to_string())
    }

    #[test]
    fn part1_example_two() {
        assert_eq!(part1(EXAMPLE2), SOLUTION_TWO.to_string())
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE3), SOLUTION_THREE.to_string())
    }
}
