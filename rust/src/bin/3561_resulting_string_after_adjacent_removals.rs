impl Solution {
    pub fn resulting_string(s: String) -> String {
        let bytes = s.as_bytes();
        let mut stack = Vec::<u8>::with_capacity(bytes.len());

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

        let mut buffer = s.into_bytes();
        buffer.truncate(stack.len());
        for (new, old) in stack.into_iter().zip(buffer.iter_mut()) {
            *old = new;
        }
        unsafe { String::from_utf8_unchecked(buffer) }
    }
}

struct Solution {}
