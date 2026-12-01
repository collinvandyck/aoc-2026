#![allow(unused)]

use std::collections::btree_map::Entry;
use std::collections::BTreeMap;
use itertools::Itertools;

pub fn run() -> anyhow::Result<()> {
    Ok(())
}

fn common_ids(nums: &[u64], n: usize) -> u64 {
    let mut counts = BTreeMap::new();
    nums.iter().for_each(|n| *counts.entry(n).or_insert(0_u64) += 1);
   0
}

#[cfg(test)]
mod test {
    use itertools::Itertools;
    use super::*;

    #[test]
    fn test_foo() {
        let nums = EX.trim().lines().map(|x| x.trim()).map(|x| x.parse::<u64>().unwrap()).collect_vec();
        let res = common_ids(&nums, 3);
        assert_eq!(res, 0)
    }

}

static EX: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

