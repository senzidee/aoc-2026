advent_of_code::solution!(1);

use std::cmp::Reverse;
use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u64> {
    let mut top_three: HashMap<u64, u64> = HashMap::new();
    input.split('\n').for_each(|line| {
        let key: u64 = line.parse().unwrap();
        top_three.entry(key).and_modify(|e| *e += 1).or_insert(1);
    });
    let mut v: Vec<_> = top_three.iter().map(|(&k, &v)| (k, v)).collect();
    v.sort_by_key(|&(_, val)| Reverse(val));
    Some(v[0].0 * v[1].0 * v[2].0)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut top_three: HashMap<u64, u64> = HashMap::new();
    input.split('\n').for_each(|line| {
        let key: u64 = line.parse().unwrap();
        top_three.entry(key).and_modify(|e| *e += 1).or_insert(1);
    });
    let mut v: Vec<_> = top_three.iter().map(|(&k, &v)| (k, v)).collect();
    v.sort_by_key(|&(_, val)| val);
    Some(v[0].0 * v[1].0 * v[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
