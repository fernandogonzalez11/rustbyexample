// implement a display output for a custom struct

use std::fmt;

struct Structure(i32);

impl fmt::Display for Structure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // one instruction only + no semicolon
        // = auto return????
        write!(f, "{}", self.0)
    }
}