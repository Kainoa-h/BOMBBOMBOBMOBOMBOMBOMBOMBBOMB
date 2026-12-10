impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut lookup = [0_u32; 1_000_001];
        for (idx, &n) in nums.iter().enumerate() {
            lookup[n as usize] = idx as u32;
        }
        for ops in operations {
            let (target, replacement) = (ops[0] as usize, ops[1]);
            let target_idx = lookup[target] as usize;
            nums[target_idx] = replacement;
            lookup[replacement as usize] = target_idx as u32;
        }
        nums
    }
}

struct Solution {}
