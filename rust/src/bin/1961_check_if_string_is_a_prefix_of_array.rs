impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut chars = s.chars().peekable();
        for word in words {
            if chars.peek().is_none() {
                continue;
            }
            if !word.chars().all(|c| Some(c) == chars.next()) {
                return false;
            }
        }
        chars.next().is_none()
    }
}

struct Solution {}
