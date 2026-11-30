#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

fn is_prime(n: u32) -> bool {
    if n < 2 { return false; }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 { return false; }
        d += 1;
    }
    true
}

#[unsafe(no_mangle)]
fn main() -> i32 {
    for n in 2..=100 {
        if is_prime(n) { println!("{}", n); }
    }
    0
}