pub fn two_non_repeating(nums: Vec<usize>) -> (usize, usize) {
    let mut xor_all: usize = 0;
    for i in 0..nums.len() {
        xor_all ^= nums[i];
    }
    let rsb = xor_all & (!xor_all + 1);
    let mut x= 0;
    let mut y = 0;
    for i in 0..nums.len() {
        if nums[i] & rsb ==0 {
            x ^=nums[i];
        } else {
            y ^=nums[i];
        }
    }
    (x, y)
}