use std::println;

pub fn pivot_index() -> i32 {
    let nums: Vec<i32> = vec![1, 7, 3, 6, 5, 6];
    let mut pref_sum = vec![0; nums.len()];
    pref_sum[0] = 0;
    let mut total_sum = nums[0];
    for i in 1..nums.len() {
        total_sum += nums[i];
        pref_sum[i] = pref_sum[i - 1] + nums[i - 1];
    }
    for i in 0..nums.len() {
        println!("{:?}", pref_sum[i]);
        if pref_sum[i] == (total_sum - pref_sum[i] - nums[i]) {
            return i as i32;
        }
    }
    return -1;
}