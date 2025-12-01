use std::{fmt, ops::{Index, IndexMut}};

use crate::util::point::*;

#[derive(Clone, Debug)]
pub struct Matrix<T> {
    pub width: i32,
    pub height: i32,
    pub elems: Vec<T>,
}

impl fmt::Display for Matrix<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut string = String::new();
        self.as_vec().iter().for_each(|row| {
            for ch in row {
                string += &format!("{}", **ch as char);
            }
            string += "\n";
        });

        write!(f, "{}", string)
    }
}

/// Byte-specific implementation of a Matrix.
/// Allows for things like parsing.
impl Matrix<u8> {
    pub fn parse(input: &str) -> Self {
        // Get 2D matrix of bytes
        let vec: Vec<&[u8]> = input
            .lines()
            .map(str::as_bytes)
            .collect();

        let (width, height) = (vec[0].len() as i32, vec.len() as i32);

        // Flatten it
        let elems = vec
            .into_iter()
            .flatten()
            .cloned()
            .collect();

        Matrix { width, height, elems }
    }
}

impl<T: Copy> Matrix<T> {
    pub fn new(width: i32, height: i32, value: T) -> Matrix<T> {
        Matrix {width, height, elems: vec![value; (width * height) as usize]}
    }
}

/// General methods for a Matrix.
/// Independent of any underlying type.
impl<T> Matrix<T> {
    /// Retrieves the element at index if it exists, None if not.
    pub fn get(&self, index: Point) -> Option<&T> {
        if self.contains(index) {
            self.elems.get((index.x + self.width * index.y) as usize)
        }
        else {
            None
        }
    }

    /// Predicate for whether the point is within the matrix's bounds.
    pub fn contains(&self, index: Point) -> bool {
        index.x >= 0 && index.x < self.width &&
        index.y >= 0 && index.y < self.height
    }

    /// Returns an iterator row-wise.
    pub fn iter_row(&self) -> MatrixIterator<T> {
        MatrixIterator {
            matrix: self,
            current: Point::new(0, 0),
            direction: IterDirection::Row,
        }
    }

    /// Returns an iterator column-wise.
    /// Warning: For large matrices, may be slow.
    pub fn iter_col(&self) -> MatrixIterator<T> {
        MatrixIterator {
            matrix: self,
            current: Point::new(0, 0),
            direction: IterDirection::Column,
        }
    }

    /// Returns a 2D vector containing references
    /// to the underlying elements.
    /// 
    /// Useful if you want to use vector operations,
    /// or operate on the matrix in parallel.
    pub fn as_vec<'a>(&'a self) -> Vec<Vec<&'a T>> {
        (0..self.height)
            .map(|i| {
                self.elems[(i * self.width) as usize..((i + 1) * self.width) as usize]
                    .iter()
                    .collect::<Vec<&'a T>>()
        })
        .collect()
    }
}

impl<T: PartialEq> Matrix<T> {
    pub fn find(&self, needle: T) -> Option<Point> {
        let idx = self.elems
            .iter()
            .position(|elem| *elem == needle)?;
        
        Some(Point::new((idx as i32) % self.width, 
                        (idx as i32) / self.width))
    }
}

/// Allows indexing
impl<T> Index<Point> for Matrix<T> {
    type Output = T;

    fn index(&self, index: Point) -> &Self::Output {
        &self.elems[(index.x + self.width * index.y) as usize]
    }
}

/// Allows mutable indexing
impl<T> IndexMut<Point> for Matrix<T> {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.elems[(index.x + self.width * index.y) as usize]
    }
}


pub struct MatrixIterator<'a, T> {
    matrix: &'a Matrix<T>,
    current: Point,
    direction: IterDirection,
}

enum IterDirection {
    Row,
    Column,
}

pub struct EnumMatrixIterator<'a, T> {
    inner: MatrixIterator<'a, T>
}

impl <'a, T: Clone> MatrixIterator<'a, T> {
    pub fn enumerate(self) -> EnumMatrixIterator<'a, T> {
        EnumMatrixIterator { inner: self }
    }
}

/// Iterator implementation for MatrixIterator
impl<'a, T: Clone> Iterator for MatrixIterator<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.matrix.get(self.current) {
            Some(elem) => {
                match self.direction {
                    IterDirection::Row => {
                        // Iterate to next
                        let curr = Some(elem.clone());

                        self.current.x += 1;
                        if self.current.x >= self.matrix.width {
                            self.current.x = 0;
                            self.current.y += 1;
                        }

                        curr
                    }
                    IterDirection::Column => {
                        // Iterate to next
                        let curr = Some(elem.clone());

                        self.current.y += 1;
                        if self.current.y >= self.matrix.height {
                            self.current.y = 0;
                            self.current.x += 1;
                        }

                        curr
                    }
                }
            }
            None => None
        }
    }
}

/// Iterator implementation for EnumMatrixIterator
impl<'a, T: Clone> Iterator for EnumMatrixIterator<'a, T> {
    type Item = (Point, T);

    fn next(&mut self) -> Option<Self::Item> {
        match self.inner.matrix.get(self.inner.current) {
            Some(elem) => {
                match self.inner.direction {
                    IterDirection::Row => {
                        // Iterate to next
                        let curr = Some((self.inner.current.to_owned(), elem.clone()));

                        self.inner.current.x += 1;
                        if self.inner.current.x >= self.inner.matrix.width {
                            self.inner.current.x = 0;
                            self.inner.current.y += 1;
                        }

                        curr
                    }
                    IterDirection::Column => {
                        // Iterate to next
                        let curr = Some((self.inner.current.to_owned(), elem.clone()));

                        self.inner.current.y += 1;
                        if self.inner.current.y >= self.inner.matrix.height {
                            self.inner.current.y = 0;
                            self.inner.current.x += 1;
                        }

                        curr
                    }
                }
            }
            None => None
        }
    }
}
