/**
 * [2765] Longest Alternating Subarray
 *
 * You are given a 0-indexed integer array nums. A subarray s of length m is called alternating if:
 *
 * 	m is greater than 1.
 * 	s1 = s0 + 1.
 * 	The 0-indexed subarray s looks like [s0, s1, s0, s1,...,s(m-1) % 2]. In other words, s1 - s0 = 1, s2 - s1 = -1, s3 - s2 = 1, s4 - s3 = -1, and so on up to s[m - 1] - s[m - 2] = (-1)^m.
 *
 * Return the maximum length of all alternating subarrays present in nums or -1 if no such subarray exists.
 * A subarray is a contiguous non-empty sequence of elements within an array.
 *  
 * Example 1:
 *
 * Input: nums = [2,3,4,3,4]
 * Output: 4
 * Explanation:
 * The alternating subarrays are [2, 3], [3,4], [3,4,3], and [3,4,3,4]. The longest of these is [3,4,3,4], which is of length 4.
 *
 * Example 2:
 *
 * Input: nums = [4,5,6]
 * Output: 2
 * Explanation:
 * [4,5] and [5,6] are the only two alternating subarrays. They are both of length 2.
 *
 *  
 * Constraints:
 *
 * 	2 <= nums.length <= 100
 * 	1 <= nums[i] <= 10^4
 *
 */
pub struct Solution {}

// problem: https://leetcode.com/problems/longest-alternating-subarray/
// discuss: https://leetcode.com/problems/longest-alternating-subarray/discuss/?currentPage=1&orderBy=most_votes&query=

// submission codes start here

impl Solution {
    pub fn alternating_subarray(nums: Vec<i32>) -> i32 {
        let mut l = 0;

        let result = nums
            .iter()
            .enumerate()
            .fold((0, 0), |(cur, ath), (r, &x)| {
                match (x == nums[l] + (((r - l) as i32) % 2)) {
                    true => (cur + 1, ath.max(cur + 1)),
                    false => {
                        l = r - 1;
                        if (x != (nums[l] + ((r - l) as i32) % 2)) {
                            l += 1;
                        }
                        ((r - l + 1) as i32, ath)
                    }
                }
            })
            .1;

        match result {
            1 => -1,
            _ => result,
        }
    }
}

// submission codes end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2765_example_1() {
        let nums = vec![2, 3, 4, 3, 4];

        let result = 4;

        assert_eq!(Solution::alternating_subarray(nums), result);
    }

    #[test]
    fn test_2765_example_2() {
        let nums = vec![4, 5, 6];

        let result = 2;

        assert_eq!(Solution::alternating_subarray(nums), result);
    }
}
