//! Prints the size report (plan §3.9): `size_report <native dir>`.

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [native] = args.as_slice() else {
        return Err("usage: size_report <native dir>".to_owned());
    };
    print!("{}", garns_conformance::size::size_report(std::path::Path::new(native)));
    Ok(())
}
