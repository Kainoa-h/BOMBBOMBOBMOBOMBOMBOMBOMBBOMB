impl Solution {
    pub fn replace_digits(mut s: String) -> String {
        unsafe {
            for chunk in s.as_bytes_mut().chunks_exact_mut(2) {
                chunk[1] = chunk[0] + (chunk[1] - b'0');
            }
        }
        s
    }
}

struct Solution {}
