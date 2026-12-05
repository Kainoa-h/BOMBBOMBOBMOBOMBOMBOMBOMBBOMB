impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut buffer = s.into_bytes();
        let mut write = 0;

        for read in 0..buffer.len() {
            if write > 0 {
                let diff = buffer[write - 1].abs_diff(buffer[read]);
                if diff == 1 || diff == 25 {
                    write -= 1;
                    continue;
                }
            }
            buffer[write] = buffer[read];
            write += 1;
        }
        buffer.truncate(write);
        unsafe { String::from_utf8_unchecked(buffer) }
    }
}

struct Solution {}
