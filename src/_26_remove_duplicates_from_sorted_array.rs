//! Solution for https://leetcode.com/problems/remove-duplicates-from-sorted-array
//! 26. Remove Duplicates from Sorted Array

impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        nums.dedup();

        nums.iter().count() as i32
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    // cargo leet doesn't have a proper setup for these, so i did a quick version of the checks...
    #[rstest]
    #[case(&mut vec![1,1,2], 2)]
    #[case(&mut vec![0,0,1,1,1,2,2,3,3,4],5,)]
    fn case(#[case] nums: &mut Vec<i32>, #[case] expected_count: i32) {
        let actual = Solution::remove_duplicates(nums);
        assert_eq!(actual, expected_count);
    }
}
