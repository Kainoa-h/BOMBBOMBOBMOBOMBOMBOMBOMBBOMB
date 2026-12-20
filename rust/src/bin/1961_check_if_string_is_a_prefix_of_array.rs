impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut remaining = s.as_str();
        for word in &words {
            remaining = match remaining.strip_prefix(word) {
                Some(r) => r,
                None => return false,
            };
            if remaining.is_empty() {
                return true;
            }
        }
        false
    }
}

struct Solution {}
