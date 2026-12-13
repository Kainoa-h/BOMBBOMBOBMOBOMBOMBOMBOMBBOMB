impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut bytes = s.into_bytes();
        for chunk in bytes.chunks_exact_mut(2) {
            chunk[1] = chunk[0] + (chunk[1] - b'0');
        }
        unsafe { String::from_utf8_unchecked(bytes) }
    }
}

struct Solution {}
