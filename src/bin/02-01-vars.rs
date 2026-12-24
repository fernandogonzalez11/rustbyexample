fn main() {
    let logical: bool = true;         // prefix annotation
    let an_int = 5i32;           // suffix annotation

    let mut inferred_type = 12;  // rust scans the code to realize this is actually i64 
    inferred_type = 4294967296i64;

    let inferred_type = true;   // vars can be overwritten with shadowing

    // array type: [type; len]
    let my_arr: [i32; 5] = [1,2,3,4,5];

    // tuple: takes different types
    let my_tup = (5u32, 1u8);

    /* literals */

    println!("{}", 1u32 + 2);
    println!("{}", 1i32 - 2);
    // println!("{}", 1u32 - 2); // overflow error!

    let underscore_num = 1_000_000;
    let my_expo = 1e6; // f64 tho

    // tuples can be printed up to 12 elements with fmt::Debug
}