// Smol Rust Project From a C dev
// From stdin stream, read and store the strings, normalize every unique appearence from [1,0], given delimeters.

// char const* ptr = "First";
// puts(ptr);
//
// ptr = "Seconds";
// puts(ptr);
// C equivalent: String literals are baked into the binary, making them exists throughout the entire
// runtime of the process.
// Q: How does rust do it?
fn string_experiment() {
    let ptr = &mut String::from("Anonymous 1"); // <- Where does this live?
    println!("{}", *ptr);
    // There are 3 runtime objects at play here.
    // String struct, lives in the stack. Contains a pointer and the length (capacity? too. why is that need? Allows growths without realloc?) 
    // The pointer referencing that struct. 
    // Lastly, the pointer in the struct, points to heap of the actual value of the string literals.
    // Which is why I can do this:

    *ptr = String::from("Anonymous 2");
    println!("{}", *ptr);
} // Everything gets cleaned, automatically. (RAII like from C++). Almost. 
  // Anonymous 1 and 2. Lives in .rodata too. String::from() copies it into heap. Making it "safer"
  // But that doesn't make it equivalent to my snippet. Is that possible in rust? Unsafe?

use std::io;

fn do_IO() -> io::Result<usize> {
    let bufptr = &mut String::new(); // <- What happens here?
    // String::new() does two things.
    // 1) Creates the String struct in stack.
    // 2) That struct points to heap memory, allowing growth. (Kindof, nullptr typeshit is happening is happening here)
    // &mut references the anonymous struct, and allowing writing to it. But pointer is immutable.
    let stdin = io::stdin();

    let result = stdin.read_line(bufptr); // stdin is a global buffer. 
                                          // Ergo, many readers. read_line acts like a mutex. Docs say "lock"

    let bytes_read = result?;
    println!("Bytes read: {bytes_read}");
    println!("Content: {}", bufptr);

    Ok(bytes_read)
}

// Infinite Loop IO
fn do_io_inf(buf: &mut String) -> io::Result<usize> {
    // buf.clear(); Doesn't actually need to clear it, since bufferptr is inside loop. Which answers my rant.
    // Doesn't actually clear(free) it, just makes the length virtually zero.

    // let bufptr = &mut String::new(); Now that It's in a loop, doing this is stupid. Or can rust's compiler infer not to create every call? 
    let bytes_read = io::stdin().read_line(buf)?;

    if bytes_read > 0 {
        println!("Content Stored: {}", buf.trim());
    }

    Ok(bytes_read)
}

use std::collections::HashMap;
use std::collections::hash_map::Entry;

fn tokenize_view(value: &str, delim: char) -> Vec<&str> {
    return value.split(delim).collect()
}

fn populate_map(inputs: Vec<String>, map: &mut HashMap<String, usize>) {
    let tokens = inputs.iter().flat_map(|input| tokenize_view(input, ' '));
    // ^ tokens are view slices of Vec<String>

    for token in tokens {

        match map.entry(token.to_owned()) {
            //          ^ Capture the data within the view                
            // memcpy(output, token, token.len - 1) essentially
            Entry::Occupied(mut e) => *e.get_mut() += 1,
            Entry::Vacant(e) => { e.insert(1); }
        }
    }
}

fn print_normalized_from_map(map: &HashMap<String, usize>) {
    let total: usize = map.values().sum();
    if total == 0 { return; }

    let mut pairs: Vec<(&String, &usize)> = map.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1));

    for (token, count) in pairs {
        let normalized = *count as f64 / total as f64;
        println!("{token}: {count}/{total} ({:.2}%)", normalized * 100.0);
    }
}

fn normalize(inputs: Vec<String>) {
    let length = inputs.len();
    let mut map: HashMap<String, usize> = HashMap::with_capacity(length);

    populate_map(inputs, &mut map);
    print_normalized_from_map(&map);
}

// No delims so far
fn normalize_old(inputs: Vec<String>) -> io::Result<usize>{
    let length = inputs.len(); // Kinda nice, ngl
    let mut map: HashMap<String, usize> = HashMap::with_capacity(length);

    for i in 0..length { // kinda shit ngl. I want my: for (size_t i ..)
                         // I know for item in inputs, fixes shit. I don't care.
        let deep_copy = inputs[i].clone(); // Will fix when normalized is also within loop. Proper
                                            // ownership.. yayyyy.

        match map.entry(deep_copy) {
            Entry::Occupied(mut entry) => { // Bruh, this is just gleam.
                                            // *map.entry(deep_copy).or_insert(0) += 1; Is
                                            // digsuting, Not at all elegant. No wonder Rust gets
                                            // called a lanugage a human shouldn't look at.
                                            // (*get_or_insert(map, key))++ Is also fucking
                                            // disgusting
                *entry.get_mut() += 1; 
            }
            Entry::Vacant(entry) => {
                entry.insert(1);
            }
        }
    }

    for (key, value) in map {
        println!("{} {}", key, value);
    }

    Ok(length)
}

fn main() -> io::Result<()> {
    string_experiment();

    let total = do_IO()?;
    println!("Finished reading {total} bytes.");

    let mut history: Vec<String> = Vec::new(); // See bitchess. My way's loop allocation is GOATED.

    loop {
        let bufferptr = &mut String::new();// Some are bitching at me that this should be in a loop?
                                            // Why? can't rustc infer it? Why spill out the local scope
                                            // more than we need to? Seems rather a bad design?
                                            //
                                            // I found out why. But, (in linux) we are not
                                            // requesting resources every loop. May look like it,
                                            // but no. I like it this way. Book-keeping cost is
                                            // nothing compared to a stdin from a user.


        let total_loop = do_io_inf(bufferptr)?;

        if total_loop == 0 {
            println!("EOF reached.");
            break;
        }
        
        // Basic Filtering
        let trimmed_len = bufferptr.trim_end().len();
        bufferptr.truncate(trimmed_len);

        history.push(bufferptr.clone()); // Some are, again, bitching at me. A second allocation. oh nooooo... not a problem guys. holy.
                                         // Let me have my fucking pointer. Plus. Semantically, We
                                         // are cloning INTO the buffer, think about it.
    }

    println!("Saved {} entries: {:?}", history.len(), history);
    
    normalize(history);
    // normalize_old(history);

    Ok(())
}
