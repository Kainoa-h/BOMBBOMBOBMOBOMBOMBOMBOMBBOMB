impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let len = nums.len();
        let mut left_sum = nums[0] as usize;
        let mut right_sum = nums.iter().skip(1).map(|&x| x as usize).sum::<usize>();
        let mut min_diff = (
            left_sum.abs_diff(right_sum.checked_div(len - 1).unwrap_or_default()),
            0,
        );
        for (idx, &left) in nums.iter().enumerate().skip(1) {
            left_sum += left as usize;
            right_sum -= left as usize;
            let left_avg = left_sum / (idx + 1);
            let right_avg = right_sum.checked_div(len - idx - 1).unwrap_or_default();
            let diff = (left_avg.abs_diff(right_avg), idx);
            if diff.0 < min_diff.0 {
                min_diff = diff;
            }
        }

        min_diff.1 as i32
    }
}

struct Solution {}
