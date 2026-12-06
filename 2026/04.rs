use advent::prelude::*;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

type Input = Vec<String>;

fn parse_input(input: &str) -> Input {
    input.lines().map(str::to_owned).collect()
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 04));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(input: Input) -> i64 {
    input.iter().map(|s| min_instructions(&s)).sum()
}

fn part2(input: Input) -> i64 {
    min_instructions(&input.join(""))
}

fn min_instructions(input: &str) -> i64 {
    const THREAD_CUTOFF: usize = 16;

    for len in 1..input.len().min(THREAD_CUTOFF) {
        for offset in 0..len {
            if try_print(input, len, offset) {
                return len as i64;
            }
        }
    }

    for len in THREAD_CUTOFF..input.len() {
        let found = (0..len)
            .into_par_iter()
            .any(|offset| try_print(input, len, offset));

        if found {
            return len as i64;
        }
    }

    input.len() as i64
}

fn try_print(input: &str, len: usize, offset: usize) -> bool {
    let mut pattern: Vec<u8> = vec![b'?'; len];
    let bytes = input.as_bytes();

    let prefix_len = (len - offset) % len;
    let (prefix, rest) = bytes.split_at(prefix_len);
    pattern[offset..offset + prefix_len].copy_from_slice(prefix);

    for chunk in rest.chunks(len) {
        for (&chunk_ch, pattern_ch) in chunk.iter().zip(pattern.iter_mut()) {
            if chunk_ch != b'?' {
                if *pattern_ch == b'?' {
                    *pattern_ch = chunk_ch;
                } else if *pattern_ch != chunk_ch {
                    return false;
                }
            }
        }
    }

    true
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
        assert_eq!(part1(input.clone()), 8066);
        assert_eq!(part2(input), 1959);
    }

    #[test]
    fn example_1() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn example_2() {
        assert_eq!(min_instructions("?rv"), 2);
    }

    #[test]
    fn example_3() {
        assert!(try_print("o??v???y", 5, 0));
        assert_eq!(min_instructions("o??v???y"), 5);
    }

    #[test]
    fn example_4() {
        assert_eq!(min_instructions("??bg?v??"), 4);
    }

    #[test]
    fn example_5() {
        assert_eq!(min_instructions("??b?????"), 1);
    }

    #[test]
    fn example_6() {
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn examples() {
        let input = parse_input(
            "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        );
        assert_eq!(part1(input.clone()), 16);
    }

    #[test]
    fn examples_part2() {
        let input = parse_input(
            "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        );
        assert_eq!(part2(input), 16);
    }
}
