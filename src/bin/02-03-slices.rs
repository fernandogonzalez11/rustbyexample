fn slice_stats(slice: &[i32]) {
    println!("first elem: {}", slice[0]);
    println!("{} elements", slice.len());
}

fn main() {
    let xs: [i32; 5] = [1,2,3,4,5];
    let ys: [i32; 500] = [0; 500];

    slice_stats(&xs);       // also considered a slice for some reason
    slice_stats(&ys[1..4]); // [start, end[

    // prevent out of bounds
    for i in 0..xs.len() +1 { // off by one!!
        match xs.get(i) {
            Some(xval) => println!("{}: {}", i, xval),
            None => println!("out of bounds lil vro"),
        }
    }

    println!("{}", xs[5]);  // **compiler** error!
}