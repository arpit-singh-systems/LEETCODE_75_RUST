pub fn merge_alternative_string(word1: String, word2: String) -> String {
    let mut result = String::with_capacity(word1.len() + word2.len());
    let mut i = 0;
    let mut j = 0;
    let mut flag = true;
    while i < word1.len() && j < word2.len() {
        if flag {
            result.push(word1.chars().nth(i).unwrap());
            i += 1;
            flag = !flag;
        } else {
            result.push(word2.chars().nth(j).unwrap());
            j += 1;
            flag = !flag;
        }
    }
    while i < word1.len() {
        result.push(word1.chars().nth(i).unwrap());
        i += 1;
    } 
    while j < word2.len() {
        result.push(word2.chars().nth(j).unwrap());
        j += 1;
    }
    result
}