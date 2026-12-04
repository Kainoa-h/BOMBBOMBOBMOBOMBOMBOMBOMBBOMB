impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        s.chars()
            .enumerate()
            .zip(s.chars().rev())
            .find(|((_, l), r)| l == r)
            .map(|((idx, _), _)| idx as i32)
            .unwrap_or(-1)
    }
}
