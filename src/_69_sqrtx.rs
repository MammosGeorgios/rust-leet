//! Solution for https://leetcode.com/problems/sqrtx
//! 69. Sqrt(x)

impl Solution {
    pub fn my_sqrt(x: i32) -> i32 {
        // exercise rules say no usage of build in libraries, so something like the following fails
        // (x as f64).powf(0.5) as i32

        // naive solution, passes but is slow
        // let mut max_valid_value = 0;
        // for i in 1..=x as i64 {
        //     if i * i <= x as i64 {
        //         max_valid_value = i
        //     } else {
        //         break;
        //     }
        // }
        //
        // max_valid_value as i32

        if x < 2 {
            return x;
        }

        // binary search
        let mut left = 2;
        let mut right = x / 2; // safe with x < 2 check 
        let x: i64 = x as i64; // changing x to i64 to avoid annoying casts

        // without proper casting, we fail case 3 with overflow :(
        while left <= right {
            let num = left + (right - left) / 2;
            let powered_num: i64 = (num as i64) * (num as i64);

            if powered_num > x {
                right = num - 1
            } else if powered_num < x {
                left = num + 1
            } else {
                return num;
            }
        }

        right // this should be the biggest value and we can return it
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(4, 2)]
    #[case(8, 2)]
    #[case(2147395600, 46340)] // manually added this to check overflow
    fn case(#[case] x: i32, #[case] expected: i32) {
        let actual = Solution::my_sqrt(x);
        assert_eq!(actual, expected);
    }
}
