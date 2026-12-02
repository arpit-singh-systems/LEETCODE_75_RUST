pub fn longest_palindrome(s: String) {
    let mut result: &str = "";
    for ax in 0..s.len() {
        //even lenght
        let mut orb = 1;
        let mut len = 1;
        while orb <= ax && ax + orb < s.len() {
            if s.chars().nth(ax - orb) == s.chars().nth(ax + orb) {
                orb += 1;
                len += 2;
            } else {
                break;
            }
        }
        if len > result.len() {
            let si = ax - len/2;
            result = &s[si..si + len];
        }
    }

    for ax in 0..s.len() {
        //odd lenght
        let mut orb = 1;
        let mut len = 0;
        while orb <= ax + 1 && ax + orb < s.len() {
            if s.chars().nth(ax + 1 - orb) == s.chars().nth(ax + orb) {
                orb += 1;
                len += 2;
            } else {
                break;
            }
        }
        if len > result.len() {
            let si = ax + 1 - len/2;
            result = &s[si..si + len];
        }
    }
    println!("Longest Palindromic Substring for String {:?} is {:?}", s, result);
}