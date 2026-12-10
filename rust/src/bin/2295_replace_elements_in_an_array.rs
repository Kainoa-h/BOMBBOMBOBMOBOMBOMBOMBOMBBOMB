impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut state: [i32; 1_000_001] = std::array::from_fn(|i| i as i32);
        for ops in operations {
            for s in state.iter_mut() {
                if *s == ops[0] {
                    *s = ops[1];
                }
            }
        }
        for n in nums.iter_mut() {
            *n = state[*n as usize];
        }
        nums
    }
}

struct Solution {}
