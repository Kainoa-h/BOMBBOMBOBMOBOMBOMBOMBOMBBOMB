impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        if hamsters == "H" {
            return -1;
        }
        if hamsters == "." {
            return 0;
        }
        let mut bytes = hamsters.into_bytes();
        if (bytes[0] == b'H' && bytes[1] == b'H')
            || (bytes[bytes.len() - 2] == b'H' && bytes[bytes.len() - 1] == b'H')
            || bytes
                .windows(3)
                .any(|w| w[0] == b'H' && w[0] == w[1] && w[1] == w[2])
        {
            return -1;
        }

        let mut food = 0;
        for idx in 1..bytes.len() - 1 {
            if bytes[idx] == b'.' && bytes[idx - 1] == b'H' && bytes[idx + 1] == b'H' {
                bytes[idx] = b'F';
                bytes[idx+1] = b'E';
                bytes[idx-1] = b'E';
                food += 1;
            }
        }
        food += i32::from(bytes[0] == b'H' && bytes[1] == b'.');
        food += i32::from(bytes[bytes.len() - 1] == b'H' && bytes[bytes.len() - 2] == b'.');
        for idx in 1..bytes.len() - 1 {
            if bytes[idx] == b'H' && bytes[idx - 1] != b'F' && bytes[idx + 1] != b'F' {
                food += 1;
            }
        }

        food
    }
}

struct Solution {}
