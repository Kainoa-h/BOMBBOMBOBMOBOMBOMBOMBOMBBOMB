impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut counts = s.as_bytes().iter().fold([0; 26], |mut acc, &c| {
            acc[(c - b'a') as usize] += 1;
            acc
        });
        counts.sort_unstable();
        counts.iter().rev().skip(k as usize).sum()
    }
}

struct Solution {}
