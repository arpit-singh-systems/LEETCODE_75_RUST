mod algorithms;
mod data_structure;
use algorithms::numbers::simple_square_root;
use algorithms::numbers::exp_square_root;
use algorithms::numbers::simple_is_prime;
use algorithms::numbers::round_robin;
use algorithms::numbers::reverse_number;
use algorithms::numbers::fibonacci;
use data_structure::arrays::pivot_index;
use data_structure::arrays::second_largest_m1;
use data_structure::arrays::second_largest_m2;
use data_structure::arrays::merge_alternative_string;
use data_structure::bit_manipulation::on_method;
use data_structure::bit_manipulation::off_method;
use data_structure::bit_manipulation::check_method;
use data_structure::bit_manipulation::right_bit_mask;
use data_structure::bit_manipulation::toggle_method;
use data_structure::bit_manipulation::total_set_bit_count;
use data_structure::bit_manipulation::survivel;
use data_structure::bit_manipulation::single_non_repeating;
use data_structure::bit_manipulation::two_non_repeating;
use data_structure::bit_manipulation::missing_duplicate;
use data_structure::string::longest_substring_non_repeating;
use data_structure::string::longest_palindrome;
use std::io;
use std::io::Read;
fn main() {
    // square_root.rs: simple_square_root
    // Input:   n = 4
    // Output:  prints "square root of 4 is 2"
    // Example: simple_square_root(10) prints "square root of 10 is 3"
    simple_square_root(4);

    // square_root.rs: exp_square_root
    // Input:   n = 4.0
    // Output:  prints "square root of 4.0 is 2.0"
    // Example: exp_square_root(9.0) prints approximately "square root of 9.0 is 3.0"
    exp_square_root(4.0);

    // prime.rs: simple_is_prime
    // Input:   n = 6
    // Output:  false (divisible by 2)
    // Example: simple_is_prime(7) returns true
    let is_prime: bool = simple_is_prime(6);
    println!("{:?}", is_prime);

    // round_robin.rs: round_robin
    // Input:   none (fixed pools ["Server-1".."Server-4"] and [1..=5])
    // Output:  for 5 cycles over the servers, prints Server-1, Server-2, Server-3, Server-4, Server-1
    //          for 5 cycles over the ids, prints 1, 2, 3, 4, 5
    // Example: with a pool of 4 items, cycle 5 wraps back to the first item
    round_robin();

    // pivot_index.rs: pivot_index
    // Input:   none (fixed array [1, 7, 3, 6, 5, 6])
    // Output:  3 (left sum 1 + 7 + 3 = 11, right sum 5 + 6 = 11)
    // Example: returns -1 when no index balances the two sides
    let pivot: i32 = pivot_index();
    println!("pivot index is = {:?}", pivot);

    // merge_alternative.rs: merge_alternative_string
    // Input:   word1 = "abcdef", word2 = "ghi"
    // Output:  "agbhcidef"
    // Example: ("ab", "wxyz") returns "awbxyz"
    let word1 = String::from("abcdef");
    let word2 = String::from("ghi");
    let merged = merge_alternative_string(word1, word2);
    println!("merged string is = {:?}", merged);

    // on_off_check_toggle.rs: on_method
    // Input:   num = 11 (1011), position = 1
    // Output:  prints 11 (bit 1 is already set)
    // Example: on_method(8, 0) prints 9 (1000 becomes 1001)
    on_method(11, 1);

    // on_off_check_toggle.rs: off_method
    // Input:   num = 11 (1011), position = 1
    // Output:  prints 9 (1011 becomes 1001)
    // Example: off_method(8, 3) prints 0 (1000 becomes 0000)
    off_method(11, 1);

    // on_off_check_toggle.rs: check_method
    // Input:   num = 11 (1011), position = 1
    // Output:  prints ON
    // Example: check_method(11, 2) prints OFF (bit 2 of 1011 is 0)
    check_method(11, 1);

    // on_off_check_toggle.rs: toggle_method
    // Input:   num = 11 (1011), position = 1
    // Output:  prints 9 (1011 becomes 1001)
    // Example: toggle_method(8, 0) prints 9 (1000 becomes 1001)
    toggle_method(11, 1);

    // rsb_mask.rs: right_bit_mask
    // Input:   num = 72 (1001000)
    // Output:  prints the 32-bit forms of 72, 8 (1000), and 8 again
    // Example: right_bit_mask(12) isolates the rightmost set bit 4 (1100 gives 0100)
    right_bit_mask(72);

    // kernighans_algorithm.rs: total_set_bit_count
    // Input:   num = 10 (1010)
    // Output:  prints the 32-bit form of 10 and 2
    // Example: total_set_bit_count(7) prints 3 (111)
    total_set_bit_count(10);

    // josephus_p1.rs: survivel
    // Input:   n = 7
    // Output:  prints "survivel in the game is: 7"
    // Example: survivel(10) prints "survivel in the game is: 5"
    survivel(7);

    let nums = vec![1,2,4,7,7,5];

    // second_largest.rs: second_largest_m1
    // Input:   nums = [1, 2, 4, 7, 7, 5]
    // Output:  5
    // Example: [3, 3, 3] returns usize::MAX (no second distinct value)
    let second_largest = second_largest_m1(nums.clone());
    println!("second largest is = {:?}", second_largest);

    // second_largest.rs: second_largest_m2
    // Input:   nums = [1, 2, 4, 7, 7, 5]
    // Output:  5
    // Example: [3, 3, 3] returns usize::MAX (no second distinct value)
    let second_largest = second_largest_m2(nums);
    println!("second largest (method 2) is = {:?}", second_largest);

    // single_non_repeating.rs: single_non_repeating
    // Input:   nums = [1, 1, 4, 7, 7, 5, 5]
    // Output:  4
    // Example: [2, 3, 2] returns 3
    let nums = vec![1,1,4,7,7,5,5];
    let single = single_non_repeating(nums);
    println!("single non-repeating element is = {:?}", single);

    // two_non_repeating.rs: two_non_repeating
    // Input:   nums = [1, 1, 4, 7, 7, 5, 5, 8]
    // Output:  (8, 4)
    // Example: [2, 4, 2, 6] returns (4, 6)
    let nums = vec![1,1,4,7,7,5,5,8];
    let (a, b) = two_non_repeating(nums);
    println!("two non-repeating elements are = {:?} and {:?}", a, b);

    // missing_duplicate.rs: missing_duplicate
    // Input:   nums = [1, 2, 3, 4, 4, 6, 7], n = 7
    // Output:  prints "Duplicate: 4" and "Missing: 5"
    // Example: missing_duplicate(vec![2, 2], 2) prints "Duplicate: 2" and "Missing: 1"
    let nums = vec![1,2,3,4,4,6,7];
    missing_duplicate(nums, 7);

    // longest_substring_01.rs: longest_substring_non_repeating
    // Input:   s = "abcabcbb"
    // Output:  prints "maximum non repeating substring length: 3"
    // Example: "bbbbb" gives a length of 1
    let s = String::from("abcabcbb");
    longest_substring_non_repeating(s);
    
    // longest_palindrome_substring.rs: longest_palindrome
    // Input:   s = "cbbd"
    // Output:  prints the longest palindrome, "bb"
    // Example: "babad" gives "bab"
    let s = String::from("cbbd");
    longest_palindrome(s);

    /*
    reverse the integer
    */
    let integer_num = 234567;
    let rev_num = reverse_number(integer_num);
    println!("number is {:?} and reverse num is {:?}", integer_num, rev_num);

    /*
    Iterative fibonacci series
     */
    let mut nf = String::new();
    println!("Enter the number of fibonacci series to print: ");
    io::stdin().read_line(&mut nf).unwrap();
    let input_nf: usize = nf.trim().parse().unwrap(); 
    fibonacci(input_nf);
}
