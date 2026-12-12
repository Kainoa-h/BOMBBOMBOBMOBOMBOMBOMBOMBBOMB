impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        nums.iter()
            .map(|n| n.abs() as i64)
            .fold([-1; 2], |[first, second], n| {
                if n >= first {
                    [n, first]
                } else if n > second {
                    [first, n]
                } else {
                    [first, second]
                }
            })
            .iter().cloned()
            .product::<i64>()
            * 100_000
    }
}

struct Solution {}
