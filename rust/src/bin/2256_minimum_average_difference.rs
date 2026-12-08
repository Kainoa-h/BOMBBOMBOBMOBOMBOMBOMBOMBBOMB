impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let len = nums.len();
        let mut left_sum = 0;
        let mut right_sum = nums.iter().map(|&x| x as u64).sum::<u64>();
        let (mut min_diff, mut min_idx) = (u64::MAX, 0);
        for (idx, &left) in nums.iter().enumerate() {
            left_sum += left as u64;
            right_sum -= left as u64;
            let left_avg = left_sum / (idx + 1) as u64;
            let right_avg = right_sum
                .checked_div((len - idx - 1) as u64)
                .unwrap_or_default();
            let diff = left_avg.abs_diff(right_avg);
            if diff < min_diff {
                (min_diff, min_idx) = (diff, idx);
            }
        }

        min_idx as i32
    }
}

struct Solution {}
