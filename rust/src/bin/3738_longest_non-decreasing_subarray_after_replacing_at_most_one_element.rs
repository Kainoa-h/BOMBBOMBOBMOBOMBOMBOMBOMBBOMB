impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let mut iter = nums.chunk_by(|a, b| a <= b);
        let mut left = iter.next().unwrap();
        let mut longest = left.len();
        for right in iter {
            let replace_left_end = matches!(left, [.., sl, _] if *sl <= right[0]);
            let replace_right_start = matches!(right, [_, s, ..] if left[left.len()-1] <= *s);
            let candidate = if replace_left_end || replace_right_start {
                left.len() + right.len()
            } else {
                left.len().max(right.len()) + 1
            };
            longest = longest.max(candidate);
            left = right;
        }
        longest as i32
    }
}

struct Solution {}
