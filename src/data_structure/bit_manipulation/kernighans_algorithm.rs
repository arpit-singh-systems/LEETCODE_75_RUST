pub fn total_set_bit_count(mut num: i32) {
    let mut counter = 0;
    let n = num;
    while num != 0 {
        let rsb_mask = num & -num;
        num -= rsb_mask;
        counter +=1;
    }
    println!("{:032b}", n);
    println!("{:?}",counter);
}