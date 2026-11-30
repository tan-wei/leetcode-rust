/**
 * [2736] Maximum Sum Queries
 *
 * You are given two 0-indexed integer arrays nums1 and nums2, each of length n, and a 1-indexed 2D array queries where queries[i] = [xi, yi].
 * For the i^th query, find the maximum value of nums1[j] + nums2[j] among all indices j (0 <= j < n), where nums1[j] >= xi and nums2[j] >= yi, or -1 if there is no j satisfying the constraints.
 * Return an array answer where answer[i] is the answer to the i^th query.
 *  
 * Example 1:
 *
 * Input: nums1 = [4,3,1,2], nums2 = [2,4,9,5], queries = [[4,1],[1,3],[2,5]]
 * Output: [6,10,7]
 * Explanation:
 * For the 1st query xi = 4 and yi = 1, we can select index j = 0 since nums1[j] >= 4 and nums2[j] >= 1. The sum nums1[j] + nums2[j] is 6, and we can show that 6 is the maximum we can obtain.
 * For the 2nd query xi = 1 and yi = 3, we can select index j = 2 since nums1[j] >= 1 and nums2[j] >= 3. The sum nums1[j] + nums2[j] is 10, and we can show that 10 is the maximum we can obtain.
 * For the 3rd query xi = 2 and yi = 5, we can select index j = 3 since nums1[j] >= 2 and nums2[j] >= 5. The sum nums1[j] + nums2[j] is 7, and we can show that 7 is the maximum we can obtain.
 * Therefore, we return [6,10,7].
 *
 * Example 2:
 *
 * Input: nums1 = [3,2,5], nums2 = [2,3,4], queries = [[4,4],[3,2],[1,1]]
 * Output: [9,9,9]
 * Explanation: For this example, we can use index j = 2 for all the queries since it satisfies the constraints for each query.
 *
 * Example 3:
 *
 * Input: nums1 = [2,1], nums2 = [2,3], queries = [[3,3]]
 * Output: [-1]
 * Explanation: There is one query in this example with xi = 3 and yi = 3. For every index, j, either nums1[j] < xi or nums2[j] < yi. Hence, there is no solution.
 *
 *  
 * Constraints:
 *
 * 	nums1.length == nums2.length
 * 	n == nums1.length
 * 	1 <= n <= 10^5
 * 	1 <= nums1[i], nums2[i] <= 10^9
 * 	1 <= queries.length <= 10^5
 * 	queries[i].length == 2
 * 	xi == queries[i][1]
 * 	yi == queries[i][2]
 * 	1 <= xi, yi <= 10^9
 *
 */
pub struct Solution {}

// problem: https://leetcode.com/problems/maximum-sum-queries/
// discuss: https://leetcode.com/problems/maximum-sum-queries/discuss/?currentPage=1&orderBy=most_votes&query=

// submission codes start here

impl Solution {
    pub fn maximum_sum_queries(
        nums1: Vec<i32>,
        nums2: Vec<i32>,
        queries: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        vec![]
    }
}

// submission codes end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_2736_example_1() {
        let nums1 = vec![4, 3, 1, 2];
        let nums2 = vec![2, 4, 9, 5];
        let queries = vec![vec![4, 1], vec![1, 3], vec![2, 5]];

        let result = vec![6, 10, 7];

        assert_eq!(Solution::maximum_sum_queries(nums1, nums2, queries), result);
    }

    #[test]
    #[ignore]
    fn test_2736_example_2() {
        let nums1 = vec![3, 2, 5];
        let nums2 = vec![2, 3, 4];
        let queries = vec![vec![4, 4], vec![3, 2], vec![1, 1]];

        let result = vec![9, 9, 9];

        assert_eq!(Solution::maximum_sum_queries(nums1, nums2, queries), result);
    }

    #[test]
    #[ignore]
    fn test_2736_example_3() {
        let nums1 = vec![2, 1];
        let nums2 = vec![2, 3];
        let queries = vec![vec![3, 3]];

        let result = vec![-1];

        assert_eq!(Solution::maximum_sum_queries(nums1, nums2, queries), result);
    }
}
