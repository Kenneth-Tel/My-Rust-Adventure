// Refer to old_main.rs
//
// Design
// Within the hot loop, there exists a stdin stream which saves the data(string) into an epheremeral buffer.
// Outside the hot loop, exists 2 persistent dynamic arrays
// 1) Vec<String>
// Each entry is unique
// 2) Vec<usize>
// Every apperance(count) seen from the epheremeral buffer.

// Libs
use std::io::{self, BufWriter, Write};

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
                                    
    // Dummy Algo, Believe it's O(n²) kinda shit
    // Maybe pop? That would be a neat algo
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

// Rather ass algo.
fn filter_and_count(dst: &mut Vec<String>, dst_count: &mut Vec<usize>, src_raw: String) {
    let tokens = tokenize_view(&src_raw, ' ');

    let mut sorted_tokens = normalize_view(tokens.clone());
    sorted_tokens.sort_unstable();

    for token in sorted_tokens {
        // if token.is_empty() {
        //     continue;
        // }

        let count = tokens.iter().filter(|&&t| t == token).count();

        match dst.binary_search_by(|existing| existing.as_str().cmp(token)) {
            Ok(idx) => dst_count[idx] += count,
            Err(idx) => {
                dst.insert(idx, token.to_owned());
                dst_count.insert(idx, count);
            }
        }
    }}

fn printout(str_buffer: Vec<String>, count_buffer: Vec<usize>) -> io::Result<()> {
    let total: usize = count_buffer.iter().sum();
    if total == 0 { return Ok(()); }

    // Everything below is very neat, I like it
    let total = total as f64; // Could be optimized to 1/total, I think, that's atleast a IEEE-754
                              // trick in C. No idea in rust
    let normalize = |c: usize| c as f64 / total; // Optimal. Do not bulk cast
    let count_buffer: Vec<f64> = count_buffer.into_iter().map(normalize).collect();

    return print_bulk(str_buffer, count_buffer);
}

fn print_bulk(str_buffer: Vec<String>, count_buffer_normalized: Vec<f64>) -> io::Result<()> {
    let stdout = io::stdout().lock(); // We lock the stdout buffer, so no one else can write to it.
    let mut out = BufWriter::new(stdout); // The stream

    for (token, ratio) in str_buffer.iter().zip(count_buffer_normalized) {
        writeln!(out, "{token}: {:.2}%", ratio * 100.0)?;
    }
    
    return out.flush();

}

fn main() -> io::Result<()> {
    let mut str_buffer: Vec<String> = Vec::new();
    let mut count_buffer: Vec<usize> = Vec::new();

    loop {
        let mut ephemeral_buffer = String::new(); // <- Intentional you rustic sh*ts. It's
                                                  // essentially free, cleaner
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
        
        filter_and_count(&mut str_buffer, &mut count_buffer, ephemeral_buffer);
    }

    printout(str_buffer, count_buffer)?;

    Ok(())
}
