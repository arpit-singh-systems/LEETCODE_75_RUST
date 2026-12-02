pub fn second_largest_m1(mut nums: Vec<usize>) -> usize{
    nums.sort();
    let larget = nums[nums.len() - 2];
    let mut second_largest = usize::MAX;
    for i in (0..(nums.len() -2)).rev() {
        if nums[i] != larget {
            second_largest = nums[i];
            break;
        }
    }
    second_largest
}

pub fn second_largest_m2(mut nums: Vec<usize>) -> usize {
    let mut largest = nums[0];
    let mut second_largest = usize::MAX;
    for i in 1..nums.len() {
        if nums[i] > largest {
            second_largest = largest;
            largest = nums[i];
        }
        else if nums[i] < largest && nums[i] > second_largest {
            second_largest = nums[i];
        }

    }
    second_largest
}