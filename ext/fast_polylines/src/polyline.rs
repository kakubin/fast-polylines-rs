//! Pure Rust implementation of the [Google polyline algorithm].
//!
//! Nothing in here calls into Ruby.
//!
//! [Google polyline algorithm]: https://developers.google.com/maps/documentation/utilities/polylinealgorithm

use std::fmt;

/// Every character of a polyline is a 5 bits chunk shifted by this offset.
const OFFSET: u8 = 63;
const MAX_CHARACTER: u8 = 126;
const CHUNK_BITS: u32 = 5;
const CHUNK_MASK: u8 = 0x1f;
/// Set on every chunk of a number but the last one.
const CONTINUATION_BIT: u8 = 0x20;

/// Number of decimals retained in a polyline.
#[derive(Clone, Copy)]
pub struct Precision(u32);

impl Precision {
    /// Already smaller than a sand grain. <https://xkcd.com/2170/>
    /// At 15 decimals, there would be precision loss in the f64 conversion.
    const MAX: u32 = 13;

    fn factor(self) -> f64 {
        10_i64.pow(self.0) as f64
    }
}

impl Default for Precision {
    fn default() -> Self {
        Self(5)
    }
}

impl TryFrom<i32> for Precision {
    type Error = Error;

    fn try_from(value: i32) -> Result<Self, Error> {
        match u32::try_from(value) {
            Err(_) => Err(Error::NegativePrecision),
            Ok(value) if value > Self::MAX => Err(Error::PrecisionTooHigh),
            Ok(value) => Ok(Self(value)),
        }
    }
}

#[derive(Debug)]
pub enum Error {
    PrecisionTooHigh,
    NegativePrecision,
    InvalidCharacter(u8),
    NumberTooLong,
    OutOfBounds,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PrecisionTooHigh => f.write_str("precision too high (https://xkcd.com/2170/)"),
            Self::NegativePrecision => f.write_str("negative precision doesn't make sense"),
            Self::InvalidCharacter(c) if c.is_ascii() => {
                write!(f, "invalid character '{}'", char::from(*c))
            }
            Self::InvalidCharacter(c) => write!(f, "invalid character '\\x{c:02X}'"),
            Self::NumberTooLong => f.write_str("encoded number is too long"),
            Self::OutOfBounds => f.write_str("coordinates must be between -180.0 and 180.0"),
        }
    }
}

/// Decodes a polyline to a list of `[lat, lng]`.
pub fn decode(polyline: &[u8], precision: Precision) -> Result<Vec<[f64; 2]>, Error> {
    let factor = precision.factor();
    let mut points = Vec::new();
    let mut current = [0.0; 2];
    // Whether we are computing lat (0) or lng (1).
    let mut index = 0;
    let mut shift = 0;
    let mut delta = 0_i64;

    for &character in polyline {
        if !(OFFSET..=MAX_CHARACTER).contains(&character) {
            return Err(Error::InvalidCharacter(character));
        }
        if shift >= i64::BITS {
            return Err(Error::NumberTooLong);
        }
        let chunk = character - OFFSET;
        delta |= i64::from(chunk & CHUNK_MASK) << shift;
        shift += CHUNK_BITS;

        if chunk & CONTINUATION_BIT == 0 {
            let number = if delta & 1 == 1 {
                !(delta >> 1)
            } else {
                delta >> 1
            };
            current[index] += number as f64;
            if index == 1 {
                points.push(current.map(|value| value / factor));
            }
            index = 1 - index;
            delta = 0;
            shift = 0;
        }
    }
    Ok(points)
}

/// Builds a polyline one point at a time.
pub struct Encoder {
    factor: f64,
    previous: [i64; 2],
    output: String,
}

impl Encoder {
    pub fn new(precision: Precision, points_count: usize) -> Self {
        Self {
            factor: precision.factor(),
            previous: [0; 2],
            // Most points are close to the previous one, thus take few chunks.
            output: String::with_capacity(points_count.saturating_mul(8)),
        }
    }

    pub fn push(&mut self, point: [f64; 2]) -> Result<(), Error> {
        for (value, previous) in point.into_iter().zip(&mut self.previous) {
            if !(-180.0..=180.0).contains(&value) {
                return Err(Error::OutOfBounds);
            }
            let rounded = (value * self.factor).round() as i64;
            push_number(&mut self.output, rounded - *previous);
            *previous = rounded;
        }
        Ok(())
    }

    pub fn finish(self) -> String {
        self.output
    }
}

fn push_number(output: &mut String, number: i64) {
    let mut number = if number < 0 {
        !(number << 1)
    } else {
        number << 1
    };
    while number >= i64::from(CONTINUATION_BIT) {
        let chunk = number as u8 & CHUNK_MASK;
        output.push(char::from((CONTINUATION_BIT | chunk) + OFFSET));
        number >>= CHUNK_BITS;
    }
    output.push(char::from(number as u8 + OFFSET));
}
