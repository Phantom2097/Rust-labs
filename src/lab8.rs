use std::cmp::Ordering;

/*
Функция должна вычислять минимальное из двух значений используя трейт Ord.
https://doc.rust-lang.org/stable/std/cmp/trait.Ord.html
https://doc.rust-lang.org/stable/std/cmp/enum.Ordering.html
 */

fn min<T : Ord> (a: T, b: T) -> T {
    match a.cmp(&b) {
        Ordering::Less | Ordering::Equal => a,
        Ordering::Greater => b,
    }
}

#[test]
fn test() {
    assert_eq!(min(0, 10), 0);
    assert_eq!(min(500, 123), 123);

    assert_eq!(min('a', 'z'), 'a');
    assert_eq!(min('7', '1'), '1');

    assert_eq!(min("hello", "goodbye"), "goodbye");
    assert_eq!(min("bat", "armadillo"), "armadillo");
}