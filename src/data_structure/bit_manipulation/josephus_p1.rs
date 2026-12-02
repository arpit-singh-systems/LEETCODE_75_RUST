pub fn highest_power_of_2(n: usize) -> usize {
    let mut i =1;
    while i*2 <= n {
        i = i *2;
    }
    i
}
pub fn survivel(n: usize) {
    let hp2 = highest_power_of_2(n);
    let remender = n - hp2;
    let survivel = 2 * remender + 1;
    println!("survivel in the game is: {:?}", survivel);
}