use advent::prelude::*;
use itertools::Itertools;

type Input = Vec<(i64, i64)>;

fn parse_input(input: &str) -> Input {
    let mut trees = Vec::new();

    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.trim().chars().enumerate() {
            if ch == '#' {
                trees.push((i64::try_from(x).unwrap(), i64::try_from(y).unwrap()));
            }
        }
    }

    trees
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 03));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(input: Input) -> i64 {
    let mut count = 0;
    let s = HashSet::from_iter(input.clone());

    for [&(x1, y1), &(x2, y2)] in Itertools::array_combinations(input.iter()) {
        if x1 != x2 && y1 != y2 && x2 - x1 == y2 - y1 {
            let (x3, y3) = (x1, y2);
            let (x4, y4) = (x2, y1);

            if s.contains(&(x3, y3)) && s.contains(&(x4, y4)) {
                count += 1;
            }
        }
    }

    count
}

fn part2(input: Input) -> i64 {
    let mut count = part1(input.clone());
    let s = HashSet::from_iter(input.clone());

    for [&(x1, y1), &(x2, y2)] in Itertools::array_combinations(input.iter()) {
        if x2 > x1 && y2 > y1 {
            let diff_x = x2 - x1;
            let diff_y = y2 - y1;

            let (x3, y3) = (x1 - diff_y, y1 + diff_x);
            let (x4, y4) = (x3 + diff_x, y3 + diff_y);

            if s.contains(&(x3, y3)) && s.contains(&(x4, y4)) {
                count += 1;
            }
        }
    }

    count
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn default() {
        let input = default_input();
        assert_eq!(part1(input.clone()), 279);
        assert_eq!(part2(input), 1110);
    }

    #[test]
    fn examples_0() {
        let input = parse_input(
            "#...#
.....
.....
.....
#...#",
        );
        assert_eq!(part1(input.clone()), 1);
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn examples_1() {
        let input = parse_input(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        );
        assert_eq!(part1(input.clone()), 2);
    }

    #[test]
    fn examples_2() {
        let input = parse_input(
            "#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(part1(input.clone()), 1);
    }

    #[test]
    fn examples_3() {
        let input = parse_input(
            "#.#.#
.....
#.#.#
.....
#.#.#",
        );
        assert_eq!(part1(input.clone()), 5);
    }

    #[test]
    fn examples_4() {
        let input = parse_input(
            "#####
#####
#####
#####
#####",
        );
        assert_eq!(part1(input.clone()), 30);
    }

    #[test]
    fn examples_5() {
        let input = parse_input(
            "..#..
.....
#...#
.....
..#..",
        );
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn examples_6() {
        let input = parse_input(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        );
        assert_eq!(part2(input), 6);
    }

    #[test]
    fn examples_7() {
        let input = parse_input(
            "#######
#######
#######
#######
#######
#######
#######",
        );
        assert_eq!(part2(input), 196);
    }
}
