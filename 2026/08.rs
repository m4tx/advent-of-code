use advent::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> Input {
    let words: Vec<_> = input.split_whitespace().collect();

    let [
        "Seed:",
        seed,
        "Password",
        "start:",
        start,
        "Password",
        "length:",
        length,
    ] = words.as_slice()
    else {
        panic!("invalid input: {input}");
    };

    Input {
        seed: (*seed).to_owned(),
        start: start.parse().unwrap(),
        length: length.parse().unwrap(),
    }
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 08));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(input: Input) -> String {
    solve(&input.seed, input.start, input.length)
}

fn part2(input: Input) -> String {
    solve(&input.seed, input.start + 100000000000000, input.length)
}

fn solve(seed: &str, start: usize, len: usize) -> String {
    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    struct Step {
        orig_start: usize,
        start: usize,
        len: usize,
    }
    let mut steps = vec![];
    let mut password_len = seed.len();
    let mut step = 0;
    while password_len < start + len {
        steps.push(Step {
            orig_start: step,
            start: password_len,
            len: step + 1,
        });

        password_len += step + 1;
        step += 1;
    }

    let mut idx = vec![0; len];
    for i in 0..len {
        idx[i] = start + i - 1;
    }

    while idx.iter().any(|idx| *idx >= seed.len()) {
        let mut max_step_idx = 0;
        for idx in &mut idx {
            if *idx < seed.len() {
                continue;
            }

            let cur_step_idx = steps
                .binary_search_by(|s| {
                    if (s.start..s.start + s.len).contains(idx) {
                        Ordering::Equal
                    } else if *idx < s.start {
                        Ordering::Greater
                    } else {
                        Ordering::Less
                    }
                })
                .unwrap();
            max_step_idx = max_step_idx.max(cur_step_idx);

            let cur_step = &steps[cur_step_idx];
            let rel_idx = *idx - cur_step.start;
            let new_idx = cur_step.orig_start + cur_step.len - 1 - rel_idx;
            *idx = new_idx;
        }

        steps.truncate(max_step_idx);
    }
    let result: Vec<_> = idx.iter().map(|idx| seed.as_bytes()[*idx]).collect();
    String::from_utf8(result).unwrap()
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
        assert_eq!(part1(input.clone()), "ngtrwmtgjwmkktrw");
        assert_eq!(part2(input), "ggmkngjwrtkngjmw");
    }

    #[test]
    fn examples() {
        let input = parse_input(
            "Seed: abcde
Password start: 60
Password length: 8",
        );
        assert_eq!(part1(input.clone()), "dceacbed");
        assert_eq!(part2(input), "edebcaac");
    }
}
