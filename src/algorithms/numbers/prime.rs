pub fn simple_is_prime(n:  i32) -> bool {
    if n <= 1 {
        return false;
    }

    let mut  i =2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    return true;
}

// pub fn root_is_prime(n: i32) -> bool {

// }