fn main() {
    /*
    
    format!     - write format text to String
    print!      - write it to stdout
    println!
    eprint!     - write it to stderr
    eprintln!
    
    https://doc.rust-lang.org/std/fmt/

     */
    
    // print line
    println!("{} days", 31);

    // positional args
    println!("{0} this is {1}, {1} this is {0}", "Alice", "Bob");
    // named args
    println!(
        "{subject} {verb} {object}.",
        object="the lazy dog",
        subject="the quick brown \t fox",
        verb="jumps over"
    );

    // formatting base
    println!("Base 10: {}",   1234);
    println!("Binary:  {:b}", 1234);
    println!("Octal:   {:o}", 1234);
    println!("Hex:     {:x}", 1234);

    // right-justify text with spaces
    println!("{number:>5}", number=123);
    // pad with 0s
    println!("{number:0>5}", number=123); // 00123
    println!("{number:0<5}", number=123); // 12300
    // use named args on the limits too with $
    println!("{number:0>width$}", number=145, width=6);
    // directly from a variable too
    let number: f64 = 1.3;
    let width: usize = 5;
    println!("{number:>width$}");

    // structures need to implement fmt::Display to be used on print
    // otherwise they won't work

    #[allow(dead_code)] // allow dead code without showing a warn
    struct Structure(i32);

    // println!("non printable struct: {}", Structure(6));
    // error[E0277]: `Structure` doesn't implement `std::fmt::Display`

    // fmt::Debug uses {:?}
    // fmt::Display uses {}

    // task
    let pi = 3.141592;
    println!("Pi is roughly {:.3}", pi);
    println!("Hello {:1$}", 5, 3);          // use param 1 as width for param 0
    println!("Hello {:0$}", 5);             // use param 0 as width for param 0
    println!("{:-<7}", "u");                // pad with -
    println!("{:^10}", "centered");         // center text
    // {:[fill]<[width]}
    // {:+}                                 // sign
    // {:#x} {:#b} {:#o}                    // prepend 0x, 0b, 0o respectively
    // {:0[width]}                          // padding with 0
}