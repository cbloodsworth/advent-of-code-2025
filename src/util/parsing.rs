//! Helper module for parsing integers from surrounding text and whitespace.
use crate::util::numeric::*;
use std::marker::PhantomData;
use std::str::Bytes;

pub trait ParseByte {
    fn to_decimal(self) -> u8;
}

impl ParseByte for u8 {
    fn to_decimal(self) -> u8 {
        self.wrapping_sub(b'0')
    }
}

pub struct ParseInteger<'a, T: Signed<T>> {
    bytes: Bytes<'a>,
    phantom: PhantomData<T>
}

pub struct ParseUInteger<'a, T: Unsigned<T>> {
    bytes: Bytes<'a>,
    phantom: PhantomData<T>
}

pub trait ParseOps {
    fn pull_int<T: Signed<T>>(&self) -> T;
    fn pull_uint<T: Unsigned<T>>(&self) -> T;
    fn pull_int_iter<T: Signed<T>>(&self) -> ParseInteger<'_, T>;
    fn pull_uint_iter<T: Unsigned<T>>(&self) -> ParseUInteger<'_, T>;
}

impl ParseOps for &str {
    /// Pulls the first signed integer possible from the stream of text.
    fn pull_int<T: Signed<T>>(&self) -> T {
        match try_pull_int(&mut self.bytes()) {
            Some(t) => t,
            None => panic!("Unable to parse \"{self}\""),
        }
    }

    /// Pulls the first unsigned integer possible from the stream of text.
    fn pull_uint<T: Unsigned<T>>(&self) -> T {
        match try_pull_uint(&mut self.bytes()) {
            Some(t) => t,
            None => panic!("Unable to parse \"{self}\""),
        }
    }

    /// Returns a struct that can iterate over the signed integers in an input string.
    fn pull_int_iter<T: Signed<T>>(&self) -> ParseInteger<'_, T> {
        ParseInteger { bytes: self.bytes(), phantom: PhantomData }
    }

    /// Returns a struct that can iterate over the unsigned integers in an input string.
    fn pull_uint_iter<T: Unsigned<T>>(&self) -> ParseUInteger<'_, T> {
        ParseUInteger { bytes: self.bytes(), phantom: PhantomData }
    }
}

impl<T: Signed<T>> Iterator for ParseInteger<'_, T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        try_pull_int(&mut self.bytes)
    }
}

impl<T: Unsigned<T>> Iterator for ParseUInteger<'_, T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        try_pull_uint(&mut self.bytes)
    }
}

/// Attempts to pull the first integer possible out from a stream of text.
fn try_pull_int<T: Signed<T>>(bytes: &mut Bytes<'_>) -> Option<T> {
    let (mut number, sign): (T, i8) = loop {
        let byte = bytes.next()?;
        let digit = byte.to_decimal();

        // If it's a negative sign
        if byte == b'-' {
            break (T::ZERO, -1);
        }

        // If it's numeric
        if digit < 10 {
            break (digit.into(), 1)
        }
    };

    loop {
        let Some(byte) = bytes.next() else {
            // I tried to just multiply, but because number is generic I couldnt figure it out
            break Some(if sign == -1 {-number} else {number});
        };
        let digit = byte.to_decimal();
        if digit < 10 {
            number = (T::TEN * number) + T::from(digit);
        }
        else {
            break Some(if sign == -1 {-number} else {number});
        }
    }
}

/// Attempts to pull the first 32-bit unsigned integer possible out from a stream of text.
fn try_pull_uint<T: Unsigned<T>>(bytes: &mut Bytes<'_>) -> Option<T> {
    let mut number: T = loop {
        let byte = bytes.next()?;
        let digit = byte.to_decimal();

        // If it's numeric
        if digit < 10 {
            break (T::from(digit))
        }
    };

    loop {
        let Some(byte) = bytes.next() else {
            break Some(number);
        };
        let digit = byte.to_decimal();
        if digit < 10 {
            number = (T::TEN * number) + T::from(digit);
        }
        else {
            break Some(number);
        }
    }
}