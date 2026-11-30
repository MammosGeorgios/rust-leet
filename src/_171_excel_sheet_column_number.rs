//! Solution for https://leetcode.com/problems/excel-sheet-column-number
//! 171. Excel Sheet Column Number

impl Solution {
    pub fn title_to_number(column_title: String) -> i32 {
        let normalized_ascii_title: Vec<_> = column_title
            .as_bytes()
            .iter()
            .map(|x| x - 64)
            // .collect_vec(); // collect_vec doesn't seem to be supported by leetcode :(
            .collect();

        println!("{:?}", normalized_ascii_title);

        let title_length: u32 = normalized_ascii_title.len() as u32;
        let mut value: u32 = 0;

        normalized_ascii_title
            .iter()
            .enumerate()
            .for_each(|(i, num)| value += (*num as u32) * 26_u32.pow(title_length - 1 - i as u32));

        println!("For {column_title} we calculated {value}");

        value as i32
    }
}

// << ---------------- Code below here is only for local use ---------------- >>

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("A", 1)]
    #[case("AB", 28)]
    #[case("ZY", 701)]
    fn case(#[case] column_title: String, #[case] expected: i32) {
        let actual = Solution::title_to_number(column_title);
        assert_eq!(actual, expected);
    }
}
