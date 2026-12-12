impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let (first, second) = nums
            .iter()
            .map(|n| n.abs() as i64)
            .fold((-1, -1), |(first, second), n| {
                (first.max(n), (second.max(first.min(n))))
            });
        first * second * 100_000
    }
}

struct Solution {}
