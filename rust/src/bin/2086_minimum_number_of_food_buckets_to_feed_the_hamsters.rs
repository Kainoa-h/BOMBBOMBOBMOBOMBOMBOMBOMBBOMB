impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let mut bytes = hamsters.into_bytes();
        let len = bytes.len();
        let mut food = 0;
        for idx in 0..bytes.len() {
            if bytes[idx] != b'H' {
                continue;
            }

            if idx + 1 < len && bytes[idx + 1] == b'.' {
                if idx + 2 < len && bytes[idx + 2] == b'H' {
                    bytes[idx + 2] = b'E';
                }
            } else if idx == 0 || bytes[idx - 1] != b'.' {
                return -1;
            }
            food += 1;
        }
        food
    }
}

struct Solution {}
