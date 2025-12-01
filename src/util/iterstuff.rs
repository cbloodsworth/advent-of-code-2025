use std::collections::HashMap;
use std::hash::Hash;

pub enum Either<L, R> {
    Left(L),
    Right(R),
}

pub trait Iterstuff: Iterator {
    /// Partitions an iterator into two collections, and applies a
    /// function to the elements.
    fn partition_map<L, R, F>(self, mut f: F) -> (Vec<L>, Vec<R>)
    where
        Self: Sized,
        F: FnMut(Self::Item) -> Either<L, R>,
    {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for item in self {
            match f(item) {
                Either::Left(l)  => left.push(l),
                Either::Right(r) => right.push(r),
            }
        }

        (left, right)
    }

    /// Counts the number of distinct elements in the array and returns a HashMap with their frequencies.
    fn frequencies(self) -> HashMap<Self::Item, usize>
    where
        Self: Sized,
        Self::Item: Eq + Hash,
    {
        let mut m = HashMap::new();
        self.for_each(|x| *m.entry(x).or_default() += 1);
        m
    }
}

impl<I: Iterator> Iterstuff for I {}