use std::println;

pub fn right_bit_mask(num: i32) {
    let mask1 = !num + 1;
    let mask2 = -num;
    let result1 = num & mask1;
    let result2 = num & mask2;
    println!("{:032b}", num);
    println!("{:032b}", result1);
    println!("{:032b}", result2);
}