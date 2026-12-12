impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let (mut first, mut second) = (-1, -1);
        for &n in &nums {
            let n = n.abs();
            if n >= first {
                second = first;
                first = n;
            } else if n > second {
                second = n;
            }
        }
        first as i64 * second as i64 * 100_000
    }
}

struct Solution {}
