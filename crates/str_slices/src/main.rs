fn main() {
    let s = String::from("hello world");
    print_slice(&s);
}

fn print_slice(slice: &str) {
    println!("Slice: {}", slice);
}