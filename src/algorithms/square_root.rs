pub fn simple_square_root(n: u8) {
    let mut result: u8 = 1;
    while result * result <= n {
        result += 1;
    }
    println!("square root of {:?} is {:?}", n, result - 1);
}


/*
 O(1)
*/

pub fn exp_square_root(n: f64) { 
    let result: f64 = (0.5 * n.ln()).exp();
    println!("square root of {:?} is {:?}", n, result);
}