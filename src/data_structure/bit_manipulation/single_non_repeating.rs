pub fn single_non_repeating(nums : Vec<usize>) -> usize  {
    let mut result = 0;
    for i in 0..nums.len() {
        result ^=nums[i];
    }
    result
}