use advent::prelude::*;

type Input = Vec<u64>;

const NUM_MOVES: usize = 6;

fn parse_input(input: &str) -> Input {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        })
        .collect()
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 02));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(input: Input) -> u64 {
    input.into_iter().fold(0, next_pos)
}

fn part2(input: Input) -> u64 {
    let mut counts = [0; NUM_MOVES];
    for i in &input {
        counts[*i as usize] += 1;
    }

    let mut pos = 0;
    for cur_move in [0u64, 5, 4, 3, 2, 1] {
        if counts[cur_move as usize] == 0 {
            continue;
        }

        pos = next_pos(pos, cur_move);
        pos += (counts[cur_move as usize] - 1) * NUM_MOVES as u64;
    }

    pos
}

fn next_pos(mut pos: u64, cur_move: u64) -> u64 {
    let local_pos = pos % NUM_MOVES as u64;
    if local_pos >= cur_move {
        pos = (pos + 1).next_multiple_of(NUM_MOVES as u64);
        pos += cur_move;
    } else {
        pos += cur_move - local_pos;
    }
    pos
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
        assert_eq!(part1(input.clone()), 3883);
        assert_eq!(part2(input), 6367);
    }

    #[test]
    fn examples_1() {
        let input = parse_input("obbvb");
        assert_eq!(part1(input.clone()), 16);
    }

    #[test]
    fn examples_2() {
        let input = parse_input("roygbv");
        assert_eq!(part1(input.clone()), 11);
    }

    #[test]
    fn examples_3() {
        let input = parse_input("vbgyor");
        assert_eq!(part1(input.clone()), 30);
    }

    #[test]
    fn examples_4() {
        let input = parse_input("vvvvvv");
        assert_eq!(part1(input.clone()), 35);
    }

    #[test]
    fn examples_5() {
        let input = parse_input("rybryb");
        assert_eq!(part2(input.clone()), 32);
    }

    #[test]
    fn examples_6() {
        let input = parse_input("vrvbvg");
        assert_eq!(part2(input.clone()), 33);
    }

    #[test]
    fn examples_7() {
        let input = parse_input("groovyyoyo");
        assert_eq!(part2(input.clone()), 55);
    }

    #[test]
    fn examples_8() {
        let input = parse_input("roygbvroygbvroygbv");
        assert_eq!(part2(input.clone()), 103);
    }
}
