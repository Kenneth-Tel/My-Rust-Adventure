enum Bit {
    High,
    Low,
}

fn bit_to_char(bit: &Bit) -> char {
    match bit {
        Bit::Low => return '0',
        Bit::High => return '1',
    }
}

// Maybe make a wrapper, which pre allocated the memory
// The recursive side effects are pissing me off.
fn bits_to_str(bits: &[Bit]) -> String {
    match bits {
        [] => return String::new(),
        [xs @ .., x] => format!("{}{}", bits_to_str(xs), bit_to_char(x)),
    }
}

// Maybe make a wrapper, which pre allocated the memory
// The recursive side effects are pissing me off.
fn usize_to_bits(decimal: usize) -> Vec<Bit> {
    let is_odd = |x:usize| x % 2 == 1;
    match decimal {
        0 => return vec![Bit::Low],
        1 => return vec![Bit::High],
        n => {
            let bit = if is_odd(n) { Bit::High } else { Bit::Low };

            // Rust BS since it's functional properties are garbage.
            let mut bits = usize_to_bits(n / 2);
            bits.push(bit); 
            return bits;
        }
    }
}

// Genuinly nice FP here.
fn bits_to_usize(bits: &[Bit]) -> usize {
    let to_num = |bit: &Bit| -> usize {
        match bit {
            Bit::Low => 0,
            Bit::High => 1,
        }
    };

    match bits {
        [] => return 0,
        [xs @ .., x] => {
            return to_num(x) + 2 * bits_to_usize(xs);
        }
    }
}

fn and(bits: &[Bit]) -> Bit {
    match bits {
        [] => return Bit::High,
        [Bit::Low, ..] => return Bit::Low,
        [Bit::High, xs @ ..] => return and(xs),
    }
}

fn main() {
    let bits1 = [Bit::High, Bit::Low, Bit::High, Bit::High, Bit::Low];
    let bits2 = [Bit::High, Bit::High, Bit::High];

    println!("bits1      = {} ({})", bits_to_str(&bits1), bits_to_usize(&bits1));
    println!("bits2      = {} ({})", bits_to_str(&bits2), bits_to_usize(&bits2));
    println!("and(bits1) = {}", bit_to_char(&and(&bits1)));
    println!("and(bits2) = {}", bit_to_char(&and(&bits2)));

    println!("\nround trips:");
    for n in [0, 1, 7, 8, 10] {
        let bits = usize_to_bits(n);
        println!("{:>2} -> {:>4} -> {}", n, bits_to_str(&bits), bits_to_usize(&bits));
    }

    let add = |bits: &[Bit], n: usize| usize_to_bits(bits_to_usize(bits) + n);
    let eight = usize_to_bits(8);
    println!("\n{} + 2 = {}", bits_to_str(&eight), bits_to_str(&add(&eight, 2)));}
