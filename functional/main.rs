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

fn bits_to_str(bits: &[Bit]) -> String {
    match bits {
        [] => return String::new(),
        [first, rest @ ..] => format!("{}{}", bit_to_char(first), bits_to_str(rest)),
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
    println!("{}", bits_to_str(&bits1));

    let bits2 = [Bit::High, Bit::High, Bit::High];

    println!("{}", bit_to_char(&and(&bits1)));
    println!("{}", bit_to_char(&and(&bits2)));

}
