impl Solution {
    pub fn resulting_string(s: String) -> String {
        let bytes = s.as_bytes();
        let mut stack = Vec::<u8>::new();

        for &b in bytes {
            if let Some(&last) = stack.last() {
                let diff = last.abs_diff(b);
                if diff == 1 || diff == 25 {
                    stack.pop();
                    continue;
                }
            }
            stack.push(b);
        }

        unsafe { String::from_utf8_unchecked(stack) }
    }
}

struct Solution {}
