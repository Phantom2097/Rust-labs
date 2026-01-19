pub(crate) fn collatz_length(n: i32, len: u32) -> u32 {
    if n == 1 { return len }
    collatz_length(if n % 2 == 0 { n / 2 } else { 3 * n + 1 }, len + 1)
}

#[test]
fn test_collatz_length() {
    assert_eq!(collatz_length(11, 1), 15)
}