//! Constants for the average-and-range method.
//!
//! Values follow the AIAG MSA Reference Manual, 4th Edition (2010).
//! K1 is indexed by trials, K2 by operators, K3 by parts, D4 by trials.

use crate::pyfmt::repr;

pub const K1: [(usize, f64); 2] = [(2, 0.8862), (3, 0.5908)];
pub const K2: [(usize, f64); 2] = [(2, 0.7071), (3, 0.5231)];
pub const K3: [(usize, f64); 9] = [
    (2, 0.7071),
    (3, 0.5231),
    (4, 0.4467),
    (5, 0.4030),
    (6, 0.3742),
    (7, 0.3534),
    (8, 0.3375),
    (9, 0.3249),
    (10, 0.3146),
];
pub const D4: [(usize, f64); 2] = [(2, 3.267), (3, 2.574)];

pub const NDC_FACTOR: f64 = 1.41;
pub const MAX_AVR_PARTS: usize = 10;

/// Find the constant for an index, if the table has it.
pub fn lookup(table: &[(usize, f64)], index: usize) -> Option<f64> {
    table.iter().find(|entry| entry.0 == index).map(|entry| entry.1)
}

/// Return the constant table as text.
pub fn table_text() -> String {
    let mut lines = vec![
        "constant  index  value".to_string(),
        "--------  -----  ------".to_string(),
    ];
    let tables: [(&str, &[(usize, f64)], &str); 4] = [
        ("K1", &K1[..], "trials"),
        ("K2", &K2[..], "operators"),
        ("K3", &K3[..], "parts"),
        ("D4", &D4[..], "trials"),
    ];
    for &(name, table, what) in tables.iter() {
        for &(index, value) in table.iter() {
            lines.push(format!("{:<8}  {:<5}  {}", name, index, repr(value)));
        }
        lines.push(format!("({} is indexed by {})", name, what));
    }
    lines.join("\n")
}
