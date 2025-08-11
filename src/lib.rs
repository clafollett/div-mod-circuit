//! Secure Division-Modulus Circuit Library
//! 
//! High-performance cryptographic circuit implementation providing
//! constant-time division and modular arithmetic operations resistant
//! to side-channel attacks.
//!
//! # Security Features
//! - **Constant-time execution**: No data-dependent branches or memory access patterns
//! - **Boolean masking**: Protects against power analysis and electromagnetic attacks  
//! - **Fault detection**: Redundant computation detects injection attacks
//! - **Cache independence**: Memory access patterns independent of operand values
//!
//! # Example
//! ```rust
//! use secure_divmod_circuit::SecureDivModCircuit;
//! 
//! let mut circuit = SecureDivModCircuit::new();
//! let (quotient, remainder) = circuit.secure_divmod(100, 7).unwrap();
//! assert_eq!(quotient, 14);
//! assert_eq!(remainder, 2);
//! ```

mod secure_divmod;
pub use secure_divmod::{SecureDivModCircuit, MaskedU64};