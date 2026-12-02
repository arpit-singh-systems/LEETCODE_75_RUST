pub fn longest_substring_non_repeating(s: String) {
    let mut max_len = 0;
    let mut curr_len = 0;
    let mut store = [false; 256];

    let mut i: isize = 0; 
    let mut j: isize = -1;

    while i < s.len() as isize {
        //get the char to take
        let ch_to_insert = s.chars().nth(i as usize);
        //check char already present
        while store[ch_to_insert.unwrap() as usize] == true {
            j+=1;
            let ch_to_release = s.chars().nth(j as usize);
            store[ch_to_release.unwrap() as usize] = false;
        }
        //calculate the substring len
        store[ch_to_insert.unwrap() as usize] = true;
        curr_len = i - j;
        if curr_len > max_len {
            max_len = curr_len;
        }
        i +=1;
    }
    println!("maximum non repeating substring length: {}",max_len);
}