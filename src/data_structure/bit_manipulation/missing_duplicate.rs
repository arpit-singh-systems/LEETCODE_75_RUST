pub fn missing_duplicate(nums: Vec<usize>, n: usize) {
    let mut xor_all = 0;
    for &num in &nums {
        xor_all ^= num;
    }
    for i in 1..n+1 {
        xor_all ^= i;
    }
    let mut x = 0;
    let mut y = 0;
    let rsb = xor_all & (!xor_all + 1);
    for &num in &nums {
        if num & rsb == 0 {
            x = x^num;
        } else {
            y = y^num;
        }
    }
    for i in 1..n+1 {
        if i & rsb == 0 {
            x = x^i;
        } else {
            y = y^i;
        }
    }

    for &num in &nums {
        if num == x {
            println!("Duplicate: {}", x);
            println!("Missing: {}", y);
            return;
        }
        else if num == y {
            println!("Duplicate: {}", y);
            println!("Missing: {}", x);
            return;
        }
    }
}