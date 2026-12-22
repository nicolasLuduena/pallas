//! `network-cddl <dir>` validates the `<schema> <hex>` lines on stdin against `<dir>/<schema>.cddl`.

fn check(dir: &str) {
    let mut bad = 0;
    let mut good = 0;
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let (file, bytes) = line.split_once(' ').unwrap();
        let cddl = std::fs::read_to_string(format!("{dir}/{file}.cddl")).unwrap();
        match cddl::validate_cbor_from_slice(&cddl, &hex::decode(bytes).unwrap(), None) {
            Ok(()) => good += 1,
            Err(e) => {
                bad += 1;
                println!("{file} {bytes}: {e}");
            }
        }
    }
    println!("{good} valid, {bad} invalid");
}

fn main() {
    check(&std::env::args().nth(1).expect("a folder of schemas"));
}
