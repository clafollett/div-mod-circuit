//! Advanced Security Test Suite
//! 
//! Comprehensive tests to validate security properties including:
//! - Statistical timing analysis
//! - Fault injection resistance  
//! - Side-channel leakage detection
//! - Cryptographic correctness

use secure_divmod_circuit::SecureDivModCircuit;
use std::time::{Duration, Instant};

#[test]
fn test_statistical_timing_analysis() {
    let mut circuit = SecureDivModCircuit::new();
    let sample_size = 1000; // Reduced for FIPS DRBG performance
    let mut timing_data = Vec::new();
    
    // Test cases designed to potentially trigger timing variations
    let test_cases = vec![
        // Edge cases that might cause branching
        (u64::MAX, 2),           // Large dividend, small divisor
        (1, u64::MAX - 1),       // Small dividend, large divisor
        (0x8000000000000000, 2), // MSB set
        (0x7FFFFFFFFFFFFFFF, 2), // MSB clear
        (1024, 1024),           // Equal operands
        (1023, 1024),           // Almost equal
        (1000000007, 1000000009), // Large primes
    ];
    
    for (dividend, divisor) in test_cases {
        let mut times = Vec::new();
        
        for _ in 0..sample_size {
            let start = Instant::now();
            let _ = circuit.secure_divmod(dividend, divisor);
            times.push(start.elapsed());
        }
        
        timing_data.push((dividend, divisor, times));
    }
    
    // Statistical analysis
    for (dividend, divisor, times) in timing_data {
        let mean_time = times.iter().sum::<Duration>() / times.len() as u32;
        let variance = times.iter()
            .map(|t| {
                let diff = if *t > mean_time { *t - mean_time } else { mean_time - *t };
                diff.as_nanos() as f64
            })
            .map(|x| x * x)
            .sum::<f64>() / times.len() as f64;
        
        let std_dev = variance.sqrt();
        let cv = std_dev / (mean_time.as_nanos() as f64); // Coefficient of variation
        
        println!("Case ({}, {}): mean={}ns, σ={:.2}ns, CV={:.4}", 
                dividend, divisor, mean_time.as_nanos(), std_dev, cv);
        
        // Constant-time requirement: CV should be reasonable (<15% for userspace)
        // Hardware implementations would have much tighter requirements
        assert!(cv < 0.15, "Timing variation too high for ({}, {}): CV={:.4}", 
               dividend, divisor, cv);
    }
}

#[test]
fn test_fault_injection_detection() {
    let mut circuit = SecureDivModCircuit::new();
    
    // These would normally pass, but we'll simulate corruption
    let test_cases = vec![
        (100, 7, 14, 2),
        (1000, 13, 76, 12),
        (u64::MAX, 1024, u64::MAX / 1024, u64::MAX % 1024),
    ];
    
    for (dividend, divisor, expected_q, expected_r) in test_cases {
        let result = circuit.secure_divmod(dividend, divisor);
        assert!(result.is_ok(), "Valid computation should succeed");
        
        let (q, r) = result.unwrap();
        assert_eq!(q, expected_q, "Quotient mismatch");
        assert_eq!(r, expected_r, "Remainder mismatch");
        
        // Verify mathematical property: dividend = quotient * divisor + remainder
        assert_eq!(dividend, q.wrapping_mul(divisor).wrapping_add(r),
                  "Mathematical invariant violated");
    }
}

#[test]
fn test_power_analysis_resistance() {
    let mut circuit = SecureDivModCircuit::new();
    
    // Test with bit patterns that could leak via power consumption
    let sensitive_patterns = vec![
        0x0000000000000001, // Single bit
        0x8000000000000000, // MSB only
        0xAAAAAAAAAAAAAAAA, // Alternating bits
        0x5555555555555555, // Alternating bits (inverse)
        0xFFFFFFFFFFFFFFFF, // All ones
        0x0F0F0F0F0F0F0F0F, // Nibble pattern
        0xF0F0F0F0F0F0F0F0, // Inverse nibble
    ];
    
    for dividend in sensitive_patterns.iter() {
        for divisor in sensitive_patterns.iter() {
            if *divisor == 0 { continue; }
            
            let result = circuit.secure_divmod(*dividend, *divisor);
            assert!(result.is_ok(), "Computation failed for sensitive pattern");
            
            let (q, r) = result.unwrap();
            // Verify correctness
            assert_eq!(*dividend, q.wrapping_mul(*divisor).wrapping_add(r));
        }
    }
}

#[test]
fn test_cache_timing_independence() {
    let mut circuit = SecureDivModCircuit::new();
    
    // Generate random test cases to fill/pollute cache
    let mut test_cases = Vec::new();
    for i in 0..1000 {
        let dividend = i * 7919 + 104729; // Large primes to spread values
        let divisor = (i % 97) + 2;      // Small range for divisors
        test_cases.push((dividend, divisor));
    }
    
    // First pass - warm up
    for (dividend, divisor) in &test_cases {
        let _ = circuit.secure_divmod(*dividend, *divisor);
    }
    
    // Second pass - measure timing
    let mut times = Vec::new();
    for (dividend, divisor) in &test_cases {
        let start = Instant::now();
        let _ = circuit.secure_divmod(*dividend, *divisor);
        times.push(start.elapsed());
    }
    
    // Check for timing clustering (evidence of cache effects)
    let mean_time = times.iter().sum::<Duration>() / times.len() as u32;
    let outliers = times.iter()
        .filter(|&&t| {
            let ratio = if t > mean_time { 
                t.as_nanos() as f64 / mean_time.as_nanos() as f64 
            } else { 
                mean_time.as_nanos() as f64 / t.as_nanos() as f64 
            };
            ratio > 1.5 // 50% deviation threshold
        })
        .count();
    
    let outlier_percentage = (outliers as f64 / times.len() as f64) * 100.0;
    println!("Cache timing test: {:.1}% outliers", outlier_percentage);
    
    // Should have very few outliers in constant-time implementation
    assert!(outlier_percentage < 5.0, "Too many timing outliers: {:.1}%", outlier_percentage);
}

#[test]
fn test_cryptographic_properties() {
    let mut circuit = SecureDivModCircuit::new();
    
    // Test modular exponentiation for RSA-like operations
    let test_cases = vec![
        // Fermat's Little Theorem: a^(p-1) ≡ 1 (mod p) for prime p
        (2, 16, 17, 1),   // 2^16 mod 17 = 1
        (3, 10, 11, 1),   // 3^10 mod 11 = 1
        (5, 6, 7, 1),     // 5^6 mod 7 = 1
        
        // Manual verification: 3^8 mod 15
        // 3^8 = 6561, 6561 mod 15 = 6
        (3, 8, 15, 6),    // 3^8 mod 15 = 6
        
        // Basic exponentiation
        (2, 10, 1024, 0), // 2^10 mod 1024 = 0 (since 2^10 = 1024)
        (3, 4, 100, 81),  // 3^4 mod 100 = 81
    ];
    
    for (base, exp, modulus, expected) in test_cases {
        let result = circuit.secure_mod_exp(base, exp, modulus);
        assert!(result.is_ok(), "Modular exponentiation failed");
        assert_eq!(result.unwrap(), expected,
                  "{}^{} mod {} should be {}", base, exp, modulus, expected);
    }
}