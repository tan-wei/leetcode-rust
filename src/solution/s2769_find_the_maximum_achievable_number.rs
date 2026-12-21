/**
 * [2769] Find the Maximum Achievable Number
 *
 * Given two integers, num and t. A number x is achievable if it can become equal to num after applying the following operation at most t times:
 *
 * 	Increase or decrease x by 1, and simultaneously increase or decrease num by 1.
 *
 * Return the maximum possible value of x.
 *  
 * Example 1:
 *
 * Input: num = 4, t = 1
 * Output: 6
 * Explanation:
 * Apply the following operation once to make the maximum achievable number equal to num:
 *
 * 	Decrease the maximum achievable number by 1, and increase num by 1.
 *
 * Example 2:
 *
 * Input: num = 3, t = 2
 * Output: 7
 * Explanation:
 * Apply the following operation twice to make the maximum achievable number equal to num:
 *
 * 	Decrease the maximum achievable number by 1, and increase num by 1.
 *
 *  
 * Constraints:
 *
 * 	1 <= num, t <= 50
 *
 */
pub struct Solution {}

// problem: https://leetcode.com/problems/find-the-maximum-achievable-number/
// discuss: https://leetcode.com/problems/find-the-maximum-achievable-number/discuss/?currentPage=1&orderBy=most_votes&query=

// submission codes start here

impl Solution {
    pub fn the_maximum_achievable_x(num: i32, t: i32) -> i32 {
        num + 2 * t
    }
}

// submission codes end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2769_example_1() {
        let num = 4;
        let t = 1;

        let result = 6;

        assert_eq!(Solution::the_maximum_achievable_x(num, t), result);
    }

    #[test]
    fn test_2769_example_2() {
        let num = 3;
        let t = 2;

        let result = 7;

        assert_eq!(Solution::the_maximum_achievable_x(num, t), result);
    }
}
