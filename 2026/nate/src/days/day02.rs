const MOVES: [i32; 6] = [6, 1, 2, 3, 4, 5];
const ROYGBV: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part1(input: &str) -> String {
    let mut positions = ROYGBV.to_vec();

    let mut distance: i32 = 0;
    for lines in input.lines() {
        for c in lines.chars() {
            let travel = positions.iter().position(|&p| p == c).unwrap();
            let t = MOVES[travel];
            distance += t;
            positions.rotate_left(travel)
        }
    }
    distance.to_string()
}

pub fn part2(input: &str) -> String {
    // Add the rust version of itertools.counter from python

    let len = input.lines().next().unwrap().chars().count() as i32;

    let x = len * 6 - 5;
    x.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day02-example.txt");
    const SOLUTION_ONE: &str = "11";
    const SOLUTION_TWO: &str = "31";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), SOLUTION_ONE.to_string())
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), SOLUTION_TWO)
    }
}
