use std::fmt;

struct Coords(f64, f64);

impl fmt::Display for Coords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}° N, {}° E", self.0, self.1)
    }
}

fn main() {
    println!("hello {}", 123);
    println!("hello {:0x}", 123);
    println!("hello {num:#x}", num=123);
    println!("hello {:0>1$}", 123, 5);
    println!("hello {:ñ<5}", 123);
    println!("hello {:ñ^5}", 123);
    println!("hello {:ñ>5}", 123);
    println!("hello {:?}", (1,3));
    println!("hello {}", Coords(3.5, 8.5));

    let myvarx: f64 = 6.0;
    let myarr: [i16; 5] = [500; 5]; 
    println!("hello {myvarx} {:?}", &myarr[1..3]);
}