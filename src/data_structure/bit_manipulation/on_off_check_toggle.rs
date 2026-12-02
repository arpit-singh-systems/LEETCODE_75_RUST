use std::println;

pub fn on_method(num: usize, position: usize) {
    let mask = 1 << position;
    let result = num | mask;
    println!("{:?}", result);

}

pub fn off_method(num: usize, position: usize) {
    let mask = !(1 << position);
    let result = num & mask;
    println!("{:?}", result);


}

pub fn check_method(num: usize, position: usize) {
    let mask = 1 << position;
    let result = num & mask;
    if result == 0 {
        println!("OFF");
    } else {
        println!("ON");
    }
}

pub fn toggle_method(num: usize, position: usize) {
    let mask = 1 << position;
    let result = num ^ mask;
    println!("{:?}", result);

}