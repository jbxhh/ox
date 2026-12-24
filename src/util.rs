use std::{
    borrow::Cow,
    error::Error,
    fmt::{Debug, Display, Write},
    ops::Deref,
    str::FromStr,
};

use monero_wallet::{address::SubaddressIndex, ed25519::Scalar, interface::BlocksRequest};
use zeroize::Zeroizing;

use crate::MoneroBytes;

pub struct HexFormatted<'slice>(pub Cow<'slice, [u8]>);

impl<'slice> Display for HexFormatted<'slice> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const MASK: u8 = 0x0f;

        let mut print_4_bits = |bits: u8| match bits {
            0..=9 => f.write_char((b'0' + bits) as char),
            10..=15 => f.write_char((b'a' + bits - 10) as char),
            _ => unreachable!(),
        };

        for &byte in self.0.deref() {
            let high = (byte >> 4) & MASK;
            let low = byte & MASK;
            print_4_bits(high)?;
            print_4_bits(low)?;
        }

        Ok(())
    }
}

impl<'slice> Debug for HexFormatted<'slice> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("HexFormatted")
            .field(&self.to_string())
            .finish()
    }
}

impl<'slice> HexFormatted<'slice> {
    pub fn borrowed(bytes: &'slice [u8]) -> Self {
        Self(Cow::Borrowed(bytes))
    }
}

pub(crate) struct SubaddressIndexDisplay(pub Option<SubaddressIndex>);

impl Display for SubaddressIndexDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (account, address) = match self.0 {
            Some(subaddress_index) => (subaddress_index.account(), subaddress_index.address()),
            None => (0, 0),
        };

        write!(f, "{}", account)?;
        f.write_char('/')?;
        write!(f, "{}", address)?;

        Ok(())
    }
}

pub(crate) struct BlocksRequestDisplay<'slice>(pub &'slice BlocksRequest);

impl Display for BlocksRequestDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            BlocksRequest::Height(height) => write!(f, "Height({height})"),
            BlocksRequest::Hashes(hashes) => {
                write!(f, "Hashes([")?;
                for (index, hash) in hashes.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{}", HexFormatted::borrowed(hash))?;
                }
                f.write_str("])")
            }
        }
    }
}

pub(crate) fn bytes_to_scalar(bytes: &MoneroBytes) -> Option<Zeroizing<Scalar>> {
    curve25519_dalek::Scalar::from_canonical_bytes(*bytes)
        .into_option()
        .map(Scalar::from)
        .map(Zeroizing::new)
}

pub(crate) fn hex_to_bytes(hex: &str) -> Option<Zeroizing<Vec<u8>>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }

    let mut result = Vec::with_capacity(hex.len() / 2);

    for i in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[i..i + 2], 16).ok()?;
        result.push(byte);
    }

    Some(Zeroizing::new(result))
}

const ATOMIC_UNITS_DECIMALS: u32 = 12;
const ATOMIC_UNITS_PER_XMR: u64 = 10u64.pow(ATOMIC_UNITS_DECIMALS);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtomicUnits(pub u64);

impl From<u64> for AtomicUnits {
    fn from(atomic_units: u64) -> Self {
        Self(atomic_units)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AtomicUnitsParseError;

impl Display for AtomicUnitsParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Invalid XMR amount")
    }
}

impl Error for AtomicUnitsParseError {}

impl FromStr for AtomicUnits {
    type Err = AtomicUnitsParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (whole_str, fractional_str) = match s.split_once('.') {
            Some((whole, frac)) if !frac.is_empty() => (whole, frac),
            Some(_) => return Err(AtomicUnitsParseError),
            None => (s, ""),
        };
        if whole_str.is_empty() || !whole_str.bytes().all(|b| b.is_ascii_digit()) || fractional_str.len() > ATOMIC_UNITS_DECIMALS as usize || !fractional_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AtomicUnitsParseError);
        }

        let whole: u64 = whole_str
            .parse()
            .expect("Validated as digits above, so parsing cannot fail");
        let mut fractional = 0u64;
        for b in fractional_str.bytes() {
            fractional = fractional
                .checked_mul(10)
                .and_then(|acc| acc.checked_add((b - b'0') as u64))
                .ok_or(AtomicUnitsParseError)?;
        }
        fractional *= 10u64.pow(ATOMIC_UNITS_DECIMALS - fractional_str.len() as u32);
        whole
            .checked_mul(ATOMIC_UNITS_PER_XMR)
            .and_then(|total| total.checked_add(fractional))
            .map(Self)
            .ok_or(AtomicUnitsParseError)
    }
}

impl Display for AtomicUnits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let whole = self.0 / ATOMIC_UNITS_PER_XMR;
        let fraction = self.0 % ATOMIC_UNITS_PER_XMR;
        if fraction == 0 {
            return write!(f, "{whole}");
        }

        let padded = format!("{:0>width$}", fraction, width = ATOMIC_UNITS_DECIMALS as usize);
        write!(f, "{whole}.{}", padded.trim_end_matches('0'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_roundtrip_32_bytes() {
        let original: Vec<u8> = (0..32).collect();
        let hex_string = HexFormatted::borrowed(&original).to_string();
        let recovered = hex_to_bytes(&hex_string).expect("Failed to recover bytes from hex");
        assert_eq!(original.as_slice(), recovered.as_slice());
    }

    #[test]
    fn test_hex_roundtrip_random_32_bytes() {
        let original: Vec<u8> = vec![0x1a, 0x2b, 0x3c, 0x4d, 0x5e, 0x6f, 0x70, 0x81, 0x92, 0xa3, 0xb4, 0xc5, 0xd6, 0xe7, 0xf8, 0x09, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00];
        let hex_string = HexFormatted::borrowed(&original).to_string();
        let recovered = hex_to_bytes(&hex_string).expect("Failed to recover bytes from hex");
        assert_eq!(original.as_slice(), recovered.as_slice());
    }

    #[test]
    fn test_hex_to_bytes_invalid_odd_length() {
        assert!(hex_to_bytes("123").is_none());
    }

    #[test]
    fn test_hex_to_bytes_invalid_chars() {
        assert!(hex_to_bytes("1zz").is_none());
    }

    #[test]
    fn test_blocks_request_display_height() {
        let request = BlocksRequest::from_height(42);
        assert_eq!(BlocksRequestDisplay(&request).to_string(), "Height(42)");
    }

    #[test]
    fn test_blocks_request_display_hashes() {
        let request = BlocksRequest::from_hashes([0x00; 32], &[[0xff; 32]]);
        assert_eq!(BlocksRequestDisplay(&request).to_string(), "Hashes([ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff, 0000000000000000000000000000000000000000000000000000000000000000])");
    }

    #[test]
    fn test_atomic_units_roundtrip() {
        const TEST_CASES: &[(u64, &[&str])] = &[(0, &["0", "0.0", "0.000000000000"]), (1, &["0.000000000001"]), (1_000, &["0.000000001", "0.000000001000"]), (500_000_000_000, &["0.5", "0.50", "0.500000000000"]), (1_000_000_000_000, &["1", "1.0", "1.000000000000"]), (1_500_000_000_000, &["1.5", "1.500000000000"]), (12_345_678_901_234, &["12.345678901234"]), (u64::MAX, &["18446744.073709551615"])];

        for (atomic_units, strings) in TEST_CASES {
            let expected = AtomicUnits::from(*atomic_units);

            assert_eq!(expected.to_string(), strings[0], "Display of {atomic_units}");

            for string in *strings {
                assert_eq!(string.parse::<AtomicUnits>().expect("Failed to parse"), expected, "{string:?} should parse to {atomic_units}");
            }
        }
    }

    #[test]
    fn test_atomic_units_parse_invalid() {
        let mut invalid: Vec<String> = vec!["", ".", ",", "1.", "1,", "1,5", "1..5", "1.5.2", "a.5", "+1", "+1.5", "-1", "-1.5", "1.5x", "1x", "1.5 ", " 1.5", "1 5", "1.5000000000001"]
            .into_iter()
            .map(String::from)
            .collect();
        invalid.push(format!("{}.0", u64::MAX / ATOMIC_UNITS_PER_XMR + 1));

        for string in invalid {
            assert!(string.parse::<AtomicUnits>().is_err(), "{string:?} should not parse");
        }
    }
}
