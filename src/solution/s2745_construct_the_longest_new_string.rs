/**
 * [2745] Construct the Longest New String
 *
 * You are given three integers x, y, and z.
 * You have x strings equal to "AA", y strings equal to "BB", and z strings equal to "AB". You want to choose some (possibly all or none) of these strings and concatenate them in some order to form a new string. This new string must not contain "AAA" or "BBB" as a substring.
 * Return the maximum possible length of the new string.
 * A substring is a contiguous non-empty sequence of characters within a string.
 *  
 * Example 1:
 *
 * Input: x = 2, y = 5, z = 1
 * Output: 12
 * Explanation: We can concatenate the strings "BB", "AA", "BB", "AA", "BB", and "AB" in that order. Then, our new string is "BBAABBAABBAB".
 * That string has length 12, and we can show that it is impossible to construct a string of longer length.
 *
 * Example 2:
 *
 * Input: x = 3, y = 2, z = 2
 * Output: 14
 * Explanation: We can concatenate the strings "AB", "AB", "AA", "BB", "AA", "BB", and "AA" in that order. Then, our new string is "ABABAABBAABBAA".
 * That string has length 14, and we can show that it is impossible to construct a string of longer length.
 *
 *  
 * Constraints:
 *
 * 	1 <= x, y, z <= 50
 *
 */
pub struct Solution {}

// problem: https://leetcode.com/problems/construct-the-longest-new-string/
// discuss: https://leetcode.com/problems/construct-the-longest-new-string/discuss/?currentPage=1&orderBy=most_votes&query=

// submission codes start here

impl Solution {
    pub fn longest_string(x: i32, y: i32, z: i32) -> i32 {
        0
    }
}

// submission codes end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_2745_example_1() {
        let x = 2;
        let y = 5;
        let z = 1;

        let result = 12;

        assert_eq!(Solution::longest_string(x, y, z), result);
    }

    #[test]
    #[ignore]
    fn test_2745_example_2() {
        let x = 3;
        let y = 2;
        let z = 2;

        let result = 14;

        assert_eq!(Solution::longest_string(x, y, z), result);
    }
}
