pub(crate) fn fib(n: i32) -> i32 {
    if n < 2  { n }
    else { fib(n - 1) + fib(n - 2) }
}

#[test]
fn test_fib() { assert_eq!(fib(10), 55) }

// fn main() {
//     for i in 0..10 {
//         println!("u32 : {}", fib(i))
//     }
// }
