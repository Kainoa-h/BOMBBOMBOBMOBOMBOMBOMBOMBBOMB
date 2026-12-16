impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let mut iter = nums.chunk_by(|a, b| a <= b);
        let mut prev_chunk = iter.next().unwrap();
        let mut longest = prev_chunk.len();
        for chunk in iter {
            let replace_left_end =
                prev_chunk.len() > 1 && prev_chunk[prev_chunk.len() - 2] <= chunk[0];
            let replace_right_start =
                chunk.len() > 1 && prev_chunk[prev_chunk.len() - 1] <= chunk[1];
            let candidate = if replace_left_end || replace_right_start {
                prev_chunk.len() + chunk.len()
            } else {
                prev_chunk.len().max(chunk.len()) + 1
            };
            longest = longest.max(candidate);
            prev_chunk = chunk;
        }
        longest as i32
    }
}

struct Solution {}
