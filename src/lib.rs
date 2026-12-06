pub mod template;

// Use this file to add helper functions and additional modules.

pub fn fast_usize(str: &str) -> usize {
    let mut result = 0;

    for c in str.chars() {
        result *= 10;
        result += (c as usize) - ('0' as usize);
    }

    result
}
