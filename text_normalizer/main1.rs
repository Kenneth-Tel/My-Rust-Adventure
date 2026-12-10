// Refer to old_main.rs
//
// Design
// Within the hot loop, there exists a stdin stream which saves the data(string) into an epheremeral buffer.
// Outside the hot loop, exists 2 persistent dynamic arrays
// 1) Vec<String>
// Each entry is unique
// 2) Vec<usize>
// Every apperance(count) seen from the epheremeral buffer.

use std::io;
fn get_line_inf(buf: &mut String) -> io::Result<usize> {
    let result = io::stdin().read_line(buf); // As per doc: 
    // This function is blocking and should be used carefully: it is possible for an attacker to continuously send bytes without ever sending a newline or EOF. 
    return result;
}

fn tokenize_view(value: &str, delim: char) -> Vec<&str> {
    return value.split(delim).collect();
}

fn normalize_view(values: Vec<&str>) -> Vec<&str> {
    let mut eager_buffer: Vec<&str> = Vec::with_capacity(values.len()); //
                                    // The Struct members include, among other things,
                                    // capacity and len
                                    // in this case len = 0. capacity = values.len()
                                    // Docs say "a collection"
                                    
    // Dummy Algo, Believe it's O(n²)
    for value in values {
        if eager_buffer.contains(&value) {
            continue;
        } else {
            eager_buffer.push(value);
        }
    }

    return eager_buffer.clone();
    // Concerned about with capacity, since clone capacity is <= values.len()
    // Docs say: "The capacity of the duplicate Vec is not forced to match the capacity of the original."
    // "not forced" Hope that means it only copies the slice of the actually used memory, via push in this case.
    // Look at: shrink_to_fit. Maybe more elegant
}

fn filter_and_count(dst: &mut Vec<String>, dst_count: &mut Vec<usize>, src_raw: String) {
    let tokens = tokenize_view(&src_raw, ' ');
    let unique_tokens = normalize_view(tokens);

    for token in unique_tokens {
        println!("{}", token);

    }
}

fn main() -> io::Result<()> {
    let mut str_buffer: Vec<String> = Vec::new();
    let mut count_buffer: Vec<usize> = Vec::new();

    loop {
        let mut ephemeral_buffer = String::new(); // <- Intentional you rustic sh*ts. It's
                                                  // essentailly free, cleaner
                                                  // and safer
                                                  //
        // "String::new() itself doesn't allocate, so it looks free on that line." No, I fucking know. I will not defend this, educate yourself, and you'll see why this is essentially free
        let result = get_line_inf(&mut ephemeral_buffer);

        match result {
            Ok(0) => {
                println!("EOF Detected");
                break;
            }
            Err(ref error) => {
                println!("Err: {error}");
                break;
            } 
            Ok(n) => println!("{n} Bytes Read"),
        }

        let trimmed_len = ephemeral_buffer.trim_end().len();
        ephemeral_buffer.truncate(trimmed_len); // remove \r\n or \n and trailing white space

        println!("{}", ephemeral_buffer);
        
        // Actual Data Structures and Algorithms now.
        filter_and_count(&mut str_buffer, &mut count_buffer, ephemeral_buffer);
    }

    Ok(())
}
