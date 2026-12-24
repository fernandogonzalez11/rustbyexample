# Rust by Example — practice set (chapters 3–24)

* One small program per top-level chapter
* Use only concepts from that chapter and earlier
* Target: ~20 minutes each

---

## 3. Custom Types

**Program:** A small geometry program for a point-and-rectangle toolkit.

1. Define a classic struct `Point { x: f32, y: f32 }`, a nested classic struct `Rectangle { top_left: Point, bottom_right: Point }`, a tuple struct `Pair(i32, f32)`, and a unit struct `Unit`. Add `#[derive(Debug)]` where you want to print.
2. In `main`, create a `Point` with field init shorthand (bind `x` and `y` to variables first), print its `.x` and `.y`, and create a second point from a `Point { x: 10.3, ..another_point }` update expression.
3. Destructure the first point with `let Point { x: left_edge, y: top_edge } = point;` and use those bindings to build a `Rectangle` whose `top_left` and `bottom_right` are inline struct literals.
4. Write `fn rect_area(rect: Rectangle) -> f32` that computes the area, using a nested `let` destructuring of the rectangle into its corners. Also write `fn square(p: Point, side: f32) -> Rectangle` that returns a rectangle with `p` as `top_left`, and `side` as width and height.
5. Instantiate a `Pair`, print its `.0` and `.1`, then destructure it with `let Pair(integer, decimal) = pair;` and print both parts. Also instantiate `Unit`.
6. Call `square` with a side of `2.0` and print the rectangle's area, the square's area (use `{:.2}`), and all the point/pair values.

**Must use:** all three struct kinds, field init shorthand, struct update syntax, nested struct fields, struct literals as expressions, classic and tuple destructuring in `let`, nested destructuring, functions taking/returning structs.

**Expected output (shape):**
```
point coordinates: (5.2, 0.4)
second point: (10.3, 5.2)
pair contains 1 and 0.1
rectangle area: 24.48
square area: 4.00
pair contains 1 and 0.1
```

---

## 4. Variable Bindings

**Program:** A "binding states" demo: a mutable counter you increment; an inner scope that shadows an outer variable without changing it; a second `let` that shadows one binding with a value of a different type (number → `&str`); a frozen mutable binding re-declared as immutable inside a block; and a variable declared `let later;` then assigned once before use. Print every stage.

**Must use:** `let`, `mut`, block scope, shadowing (same type and different type), freeze-by-shadowing, declare-without-initialize.

---

## 5. Types

**Program:** A unit converter using a type alias `type Celsius = f64;`, casts with `as` (float → int truncation, int → char, signed/unsigned wrap-around), and literals with suffixes and context inference. Print each conversion and the intermediate values.

**Must use:** `type` alias, `as` casts, typed literal suffixes, inference from context.

---

## 6. Conversion

**Program:** Define `struct Celsius(f64)` with `From<f64>` (use `.into()`); `struct Even(i32)` with `TryFrom<i32>` returning an error type; and `struct Point { x: i32, y: i32 }` with `FromStr` parsing `"3,4"` and `Display` printing `(3, 4)`. In `main`, convert values, print one failed `TryFrom`, and parse one good and one bad string.

**Must use:** `From`/`Into`, `TryFrom`/`TryInto`, `FromStr`, `Display`/`ToString`, `.parse()`.

---

## 7. Expressions

**Program:** Compute a total price with a block expression assigned to a variable (`let total = { ...; ... }`), then show that adding a trailing `;` makes the block evaluate to `()` by printing both variables with `{:?}`. Use nested blocks on both sides of an arithmetic expression.

**Must use:** block expressions producing values, tail expression vs trailing semicolon, statements and expressions.

---

## 8. Flow of Control

**Program:** A number utility: classify `1..=20` with `if`/`else if`/`else` and separately with `match`; count down with `while`; use `loop` with a `break value`; iterate a range with `for`; look up an array element with `if let Some(x)`; pop a `Vec` with `while let Some(x)`.

**Must use:** `if`/`else`, `loop` + `break value`, `while`, `for` + range, `match`, `if let`, `while let`.

---

## 9. Functions

**Program:** A counter object: `struct Counter { count: i32 }` with `new`, `inc` (`&mut self`) and `value` methods. In `main`, create closures that capture a local by reference, a `move` closure, and pass a closure to a higher-order function `fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32`. Also write an uncalled diverging function returning `!`. Print all results.

**Must use:** methods on a struct, closures, reference capture, `move`, higher-order function taking a closure, early `return`, diverging function type.

---

## 10. Modules

**Program:** A multi-file crate: `main.rs` declares `mod math;` and an inline `mod greeting`; `math.rs` has `pub fn add`, a private helper, a `pub struct` with a private field and a public method, and a `pub use` re-export; `greeting.rs` uses `super::` to reach a shared constant. Import with `use`, call everything from `main`, and print results. Compile with `rustc main.rs`.

**Must use:** `mod` (inline and file), `pub`, private items, `use`, `pub use`, `super::`, `self::`.

---

## 11. Crates

**Program:** Write a tiny library `mathlib` (`pub fn square(n: i32) -> i32`), compile it with `rustc --crate-type lib`, then compile a binary that imports it via `extern crate mathlib;` and `--extern mathlib=libmathlib.rlib`. Run the binary and print the result.

**Must use:** library vs binary crate, `--crate-type lib`, `extern crate`, `--extern`, crate root.

---

## 12. Cargo

**Program:** Create a Cargo binary package `tools` with `src/main.rs` and `src/lib.rs`; create a second local library package `greeter` and add it as a `path` dependency in `tools/Cargo.toml`. Use the library from `main.rs`, add `examples/demo.rs`, add one `#[cfg(test)]` unit test, then run `cargo run`, `cargo run --example demo`, and `cargo test`.

**Must use:** `cargo new`, `Cargo.toml`, `[dependencies]` path entry, lib + bin convention, `examples/`, `cargo test`.

---

## 13. Attributes

**Program:** A build-info program: crate-level `#![allow(dead_code)]`, `#[cfg(target_os = "linux")]` and `#[cfg(target_os = "windows")]` functions that select a greeting, `#[derive(Debug)]` on a struct, `#[allow(unused_variables)]` on a function, and a `#[deprecated]` old function you don't call. Print the selected greeting and a struct value.

**Must use:** inner vs outer attributes, `#[cfg(...)]`, lint attributes, `#[derive(...)]`, `#[deprecated]`.

---

## 14. Generics

**Program:** Define `struct Pair<A, B>` with an `impl<A, B>` borrowing accessor and a `swap` function returning `Pair<B, A>`; a generic `fn max_of<T: PartialOrd + Copy>(a: T, b: T) -> T`; one function using a `where` clause; and two newtypes `Meters(f64)` / `Feet(f64)` with a method on each. Print a `Pair<i32, &str>`, its swap, maxes for two types, and the newtypes.

**Must use:** generic struct, generic `impl`, generic fn, trait bounds, multiple bounds, `where` clause, newtype.

---

## 15. Scoping Rules

**Program:** Define `struct Noisy(&'static str)` implementing `Drop` (prints on drop). Clone one, move another into a function, borrow one with `&`, take a mutable borrow inside a scope then use it again, and return a `Noisy` value to watch drop order at the end of `main`. Also write `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`, define `struct Holder<'a> { text: &'a str }`, and hold a `&'static str`. Print the results.

**Must use:** RAII + `Drop`, move semantics, shared and mutable borrows, `clone` on a non-`Copy` type, explicit lifetime in a function and a struct, `'static`.

---

## 16. Traits

**Program:** Define `trait Shape { fn area(&self) -> f64; fn describe(&self) -> String { ... } }` (default method). Implement it for `Circle` and `Rect`; put both in a `Vec<Box<dyn Shape>>` and print `describe()`. Also derive `Debug, Clone, PartialEq` on `Point`, implement `Add` for `Point`, implement `Drop` on a logging struct, and write `fn unit_circle() -> impl Shape`. Bonus: an `Iterator` impl over a countdown.

**Must use:** trait definition, default method, `impl Trait for Type`, `Box<dyn Trait>`, `derive`, operator overloading (`std::ops::Add`), `Drop`, `impl Trait` return.

---

## 17. Macros

**Program:** Define and call three `macro_rules!` macros: `square!($e:expr)`; a variadic `sum!` accepting zero or more comma-separated expressions using `$(...),*`; and a `make!` macro with two arms (one argument vs name + value) to show overloading. Print all results.

**Must use:** `macro_rules!`, `$x:expr`, `=>` arms, repetition `$(...)*`, multiple arms/variadic interface.

---

## 18. Error Handling

**Program:** Write `fn parse_port(s: &str) -> Result<u16, String>` using `.parse::<u16>()` and `map_err`; define `enum ConfigError { Missing, BadPort }` with `Display`, and `fn load_port(s: &str) -> Result<u16, Box<dyn Error>>` using `?`; write `fn third(xs: &[i32]) -> Option<i32>` using `.get(2)`, and use `?` on an `Option` in a helper. In `main`, print results for good/bad input, use `unwrap_or`, and show one `expect` (commented or safe). 

**Must use:** `panic!`/`unwrap`/`expect` awareness, `Option` + `?`, `Result` + `?`, custom error type, `Box<dyn Error>`, `map_err`.

---

## 19. Std library types

**Program:** A "word stats" program over a fixed sentence: build a `String` with `push_str`/`format!`, collect words into a `Vec`, count frequencies in a `HashMap`, collect unique words in a `HashSet`, wrap a recursive `enum List { Nil, Node(i32, Box<List>) }` in `Box`, share a `String` through `Rc` (print `Rc::strong_count`) and clone an `Arc`, and demo `Option::unwrap_or`. Print the map, set, list length and counts.

**Must use:** `String`, `Vec`, `HashMap`, `HashSet`, `Box`, `Rc`, `Arc`, `Option`, `Result` (e.g. parse).

---

## 20. Std misc

**Program:** A file + thread demo: accept a filename from `std::env::args` (default `data.txt`), build the path with `Path`, write two lines with `fs::write`, read them with a `BufReader` and count lines, print file metadata length, then spawn a thread that sums `1..=1000` and sends the result over an `mpsc` channel; join and print it.

**Must use:** `std::env::args`, `Path`, `File`/`BufReader`, `fs` operations, `std::thread::spawn` + `join`, `mpsc::channel`.

---

## 21. Testing

**Program:** `cargo new --lib calc` with `pub fn add(a, b)` and `pub fn div(a, b) -> Option<f64>`. Add a `#[cfg(test)] mod tests` with `#[test]` functions using `assert_eq!`, `assert!`, and one `#[should_panic]`; add a doc-comment example on `add`; add `tests/integration.rs` with `use calc::...;`. Run `cargo test` and confirm unit, integration, and doc tests run.

**Must use:** `#[test]`, `#[cfg(test)]`, `assert_eq!`, `assert!`, `#[should_panic]`, doc tests, integration tests under `tests/`.

---

## 22. Unsafe Operations

**Program:** Build a `Vec<i32>`, get `.as_ptr()` and `.len()`, and inside an `unsafe` block rebuild a `&[i32]` with `std::slice::from_raw_parts` and assert it equals the original. Also take a raw `*const u32` to a local, dereference it in `unsafe`, and write an `unsafe fn read(p: *const i32) -> i32` that dereferences and call it. Print the values.

**Must use:** `*const T`, `unsafe { ... }`, raw pointer dereference, `unsafe fn`, `std::slice::from_raw_parts`.

---

## 23. Compatibility

**Program:** Write a small program that uses keywords as identifiers via raw identifiers: a struct field `r#type: &'static str`, a function `fn r#match(x: i32) -> i32`, and a variable `let r#let = ...;`. Construct the struct and print everything.

**Must use:** `r#` raw identifiers for field, function and variable names.

---

## 24. Meta

**Program:** Take a small library (`pub fn square`, `pub fn cube`) and document it: crate-level `//!` docs, `///` docs on functions with a Markdown `# Examples` fenced block that is a working doctest, `#[doc(hidden)]` internal helper, and `#[doc(inline)] pub use` re-export. Run `cargo doc --open` and `cargo test --doc`.

**Must use:** doc comments `///` and `//!`, `# Examples` doctest, `#[doc(hidden)]`, `#[doc(inline)]`, `cargo doc`, `cargo test --doc`.
