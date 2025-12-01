use std::ops::*;

pub trait Integer<T>:
    Copy
  + From<u8>
  + PartialEq
  + PartialOrd
  + Add<Output=T>
  + Sub<Output=T>
  + Mul<Output=T>
  + Div<Output=T>
{
    const ZERO: T;
    const ONE:  T;
    const TEN:  T;
}

// Macro to implement Integer<T>
macro_rules! int_impl {
    ($($type:ty),*) => {
        $(
            impl Integer<$type> for $type {
                const ZERO: $type = 0;
                const ONE:  $type = 1;
                const TEN:  $type = 10;
            }
        )*
    };
}

// Macro to signify an empty trait
macro_rules! empty_trait {
    ($name:ident for $($type:ty)*) => ($(
        impl $name<$type> for $type {}
    )*)
}

pub trait Unsigned<T>: Integer<T> {}
pub trait Signed<T>: Integer<T> + Neg<Output = T> {}

int_impl!(u8, u16, u32, u64, u128, usize, i16, i32, i64, isize);
empty_trait!(Unsigned for u8 u16 u32 u64 u128 usize);
empty_trait!(Signed for i16 i32 i64 isize);
