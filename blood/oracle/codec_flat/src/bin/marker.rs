//! Rust Pallas takes an array head declaring 2^64 - 1 items for an indefinite one: a break ends it.
fn main() {
    let mut data = vec![0x9b];
    data.extend([0xff; 9]);
    println!("{:?}", pallas_codec::scan::Scanner::default().scan(&data));
}
