pub fn fibonacci(n: usize) {
    let mut a = 0;
    let mut b = 1;
    for _ in 0..n {
        print!("{} ", a);
        let c = a + b;
        a = b;
        b = c;
    }
    println!();
}