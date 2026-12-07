#![allow(unused)]

use itertools::Itertools;

static IN: &str = include_str!("data/day04.txt");
static COLORS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() {
    println!("pt1: {}", instrs(IN));
}

fn instrs(s: &str) -> usize {
    let mut chars = s.trim().chars().collect_vec();
    let mut seq = vec![];
    min_instructions(&mut chars, &mut seq)
}

fn mi(s: &str) -> usize {
    let chs = s.trim().chars().collect_vec();
    for i in 0..chs.len() {
        let ch = chs[i];
    }
    todo!()
}

fn min_instructions(chars: &mut Vec<char>, seq: &mut Vec<char>) -> usize {
    for i in 0..chars.len() {
        let ch = chars[i];
        if ch != '?' {
            seq.push(ch);
            if check_prefix(&chars, &seq) {
                break;
            }
        } else {
            COLORS.iter().fold(0, |acc, ch| {
                //acc
                acc
            });
            for &cand in COLORS {
                chars[i] = cand;
                seq.push(cand);
                seq.pop();
            }
        }
    }
    seq.len()
}

fn check_prefix(chs: &[char], seq: &[char]) -> bool {
    for i in 0..chs.len() {
        if &chs[i] != &seq[i % seq.len()] {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pt1() {
        assert_eq!(instrs("rgbrgbrgbr"), 3);
        assert_eq!(instrs("?rv"), 2);
    }
}
