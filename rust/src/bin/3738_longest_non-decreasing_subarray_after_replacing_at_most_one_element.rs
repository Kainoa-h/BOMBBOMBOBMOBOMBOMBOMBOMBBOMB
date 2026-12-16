impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let mut dp = vec![[1, 1]];
        for (i, &now) in nums.iter().enumerate().skip(1) {
            let [mut actual_count, mut dp_count] = dp.last().unwrap().to_owned();
            if nums[i - 1] <= now {
                actual_count += 1;
                dp_count += 1;
            } else {
                if i + 1 < nums.len() {
                    if nums[i + 1] >= nums[i - 1] {
                        dp_count = actual_count;
                    } else {
                        dp_count = 1;
                    }
                } else {
                    dp_count = actual_count;
                }
                actual_count = 1;
            }

            dp.push([actual_count, dp_count]);
        }
        dp.iter().map(|x| x[0].max(x[1])).max().unwrap_or(0)
    }
}

struct Solution {}
