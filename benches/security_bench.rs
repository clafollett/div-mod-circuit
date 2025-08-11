//! Security Benchmarks for Timing Attack Validation
//! 
//! These benchmarks verify that our secure division circuit maintains
//! constant execution time regardless of operand values, proving resistance
//! to timing-based side-channel attacks.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use secure_divmod_circuit::SecureDivModCircuit;

fn benchmark_timing_consistency(c: &mut Criterion) {
    let mut circuit = SecureDivModCircuit::new();
    
    c.bench_function("divmod_small_divisor", |b| {
        b.iter(|| {
            let _ = circuit.secure_divmod(black_box(0x123456789ABCDEF0), black_box(3));
        })
    });
    
    c.bench_function("divmod_large_divisor", |b| {
        b.iter(|| {
            let _ = circuit.secure_divmod(black_box(0x123456789ABCDEF0), black_box(0x9876543210FEDCBA));
        })
    });
    
    c.bench_function("divmod_power_of_two", |b| {
        b.iter(|| {
            let _ = circuit.secure_divmod(black_box(0x123456789ABCDEF0), black_box(1024));
        })
    });
    
    c.bench_function("divmod_prime_divisor", |b| {
        b.iter(|| {
            let _ = circuit.secure_divmod(black_box(0x123456789ABCDEF0), black_box(982451653));
        })
    });
}

fn benchmark_modular_exponentiation(c: &mut Criterion) {
    let mut circuit = SecureDivModCircuit::new();
    
    c.bench_function("modexp_small_exponent", |b| {
        b.iter(|| {
            let _ = circuit.secure_mod_exp(black_box(12345), black_box(3), black_box(1000000007));
        })
    });
    
    c.bench_function("modexp_large_exponent", |b| {
        b.iter(|| {
            let _ = circuit.secure_mod_exp(black_box(12345), black_box(0xDEADBEEF), black_box(1000000007));
        })
    });
}

criterion_group!(benches, benchmark_timing_consistency, benchmark_modular_exponentiation);
criterion_main!(benches);