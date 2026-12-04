impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        s.bytes().take(s.len().div_ceil(2))
            .zip(s.bytes().rev())
            .position(|(l, r)| l == r)
            .map_or(-1, |i| i as i32)
    }
}
