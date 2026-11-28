/**
 * [2734] Lexicographically Smallest String After Substring Operation
 *
 * Given a string s consisting of lowercase English letters. Perform the following operation:
 *
 * 	Select any non-empty substring then replace every letter of the substring with the preceding letter of the English alphabet. For example, 'b' is converted to 'a', and 'a' is converted to 'z'.
 *
 * Return the lexicographically smallest string after performing the operation.
 *  
 * Example 1:
 *
 * Input: s = "cbabc"
 * Output: "baabc"
 * Explanation:
 * Perform the operation on the substring starting at index 0, and ending at index 1 inclusive.
 *
 * Example 2:
 *
 * Input: s = "aa"
 * Output: "az"
 * Explanation:
 * Perform the operation on the last letter.
 *
 * Example 3:
 *
 * Input: s = "acbbc"
 * Output: "abaab"
 * Explanation:
 * Perform the operation on the substring starting at index 1, and ending at index 4 inclusive.
 *
 * Example 4:
 *
 * Input: s = "leetcode"
 * Output: "kddsbncd"
 * Explanation:
 * Perform the operation on the entire string.
 *
 *  
 * Constraints:
 *
 * 	1 <= s.length <= 3 * 10^5
 * 	s consists of lowercase English letters
 *
 */
pub struct Solution {}

// problem: https://leetcode.com/problems/lexicographically-smallest-string-after-substring-operation/
// discuss: https://leetcode.com/problems/lexicographically-smallest-string-after-substring-operation/discuss/?currentPage=1&orderBy=most_votes&query=

// submission codes start here

impl Solution {
    pub fn smallest_string(s: String) -> String {
        String::new()
    }
}

// submission codes end

#[cfg(test)]
mod tests {
    use std::result;

    use super::*;

    #[test]
    #[ignore]
    fn test_2734_example_1() {
        let s = "cbabc".to_string();

        let result = "baabc".to_string();

        assert_eq!(Solution::smallest_string(s), result);
    }

    #[test]
    #[ignore]
    fn test_2734_example_2() {
        let s = "aa".to_string();

        let result = "az".to_string();

        assert_eq!(Solution::smallest_string(s), result);
    }

    #[test]
    #[ignore]
    fn test_2734_example_3() {
        let s = "acbbc".to_string();

        let result = "abaab".to_string();

        assert_eq!(Solution::smallest_string(s), result);
    }

    #[test]
    #[ignore]
    fn test_2734_example_4() {
        let s = "leetcode".to_string();

        let result = "kddsbncd".to_string();

        assert_eq!(Solution::smallest_string(s), result);
    }
}
