pub fn reverse_number(mut n: i32) -> i32 {
    let mut is_neg = false;
    if n < 0 {
        is_neg = true;
    }
    let mut result: i32 = 0;
    while n !=0 {
        let remender = n % 10;
        result = result * 10 + remender;
        n = n / 10;
    }
    if result > i32::MAX || result < i32::MIN {
        return 0;
    }
    if is_neg {
        result = - result;
    }
    result
}