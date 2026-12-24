struct UnPrintable(i32);

// implement fmt::Debug automatically
#[derive(Debug)]
struct DebugPrintable(i32);

fn main() {
    println!("{:?} {:?} {:?} {2:#?}", 12, "hi", DebugPrintable(7));
}