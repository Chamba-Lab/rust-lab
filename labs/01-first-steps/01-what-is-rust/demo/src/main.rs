// Lab 1.1 demo: a small program that counts prime numbers.
// The guide (README.md) tells you when to run it and what to change.

use std::time::Instant;

fn main() {
    println!("Hola desde Rust");

    let limit = 20_000_000;
    let start = Instant::now();
    let primes = count_primes(limit);
    let elapsed = start.elapsed();

    println!("Primos menores que {limit}: {primes}");
    println!("Tiempo: {} ms", elapsed.as_millis());
}

/// Counts the prime numbers below `limit` with the sieve of Eratosthenes:
/// it crosses out every multiple of each prime, and what is left is prime.
fn count_primes(limit: usize) -> usize {
    let mut is_prime = vec![true; limit];
    let mut count = 0;
    for n in 2..limit {
        if is_prime[n] {
            count += 1;
            let mut multiple = n * n;
            while multiple < limit {
                is_prime[multiple] = false;
                multiple += n;
            }
        }
    }
    count
}
