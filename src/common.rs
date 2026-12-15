use std::fmt::{Debug, Formatter};
use thiserror::Error;

pub type Solution = fn(&str) -> anyhow::Result<String>;

#[derive(Debug, Clone, Copy)]
pub struct SolutionWrapper {
    pub solution: Solution,
    pub name: &'static str,
    pub day_index: usize,
}

#[macro_export]
macro_rules! declare_day {
    ($index:literal) => {
        #[allow(unused)]
        pub const DAY_INDEX: usize = $index;
    };
}

#[macro_export]
macro_rules! solution {
    ($day:ident::$part:ident) => {
        SolutionWrapper {
            solution: $day::$part,
            name: concat!(stringify!($day), "::", stringify!($part)),
            day_index: $day::DAY_INDEX,
        }
    };
}

#[derive(Debug, Clone, PartialEq)]
pub struct Array2D<T> {
    width: usize,
    height: usize,
    data: Vec<T>
}

pub struct Array2DIterator<'a, T> {
    array: &'a Array2D<T>,
    coords: Vector<usize, 2>
}

pub struct Array2DRowIterator<'a, T> {
    array: &'a Array2D<T>,
    row: usize,
}

impl<'a, T> Iterator for Array2DIterator<'a, T> {
    type Item = (Vector<usize, 2>, &'a T);
    fn next(&mut self) -> Option<Self::Item> {
        if self.coords[1] >= self.array.height() {
            None
        } else {
            let coords = self.coords.clone();
            let data = &self.array[coords];

            self.coords[0] += 1;
            if self.coords[0] >= self.array.width() {
                self.coords[0] = 0;
                self.coords[1] += 1;
            }

            Some((coords, data))
        }
    }
}

impl<'a, T> Iterator for Array2DRowIterator<'a, T> {
    type Item = &'a [T];
    fn next(&mut self) -> Option<Self::Item> {
        if self.row >= self.array.height() {
            None
        } else {
            let row = self.row;
            self.row += 1;
            Some(&self.array.data[row * self.array.width..(row + 1) * self.array.width])
        }
    }
}

#[derive(Debug, Error)]
pub enum Array2DConstructionError {
    #[error("Number of data elements({num_elements}) doesn't match width({width}) * height({height})")]
    WrongSize {
        num_elements: usize,
        width: usize,
        height: usize,
    },
}

#[allow(unused)]
impl<T> Array2D<T> {
    pub fn new(width: usize, height: usize) -> Self
    where T: Default {
        let mut data = Vec::with_capacity(width * height);
        for _ in 0..data.capacity() {
            data.push(T::default());
        }

        Self {
            width,
            height,
            data
        }
    }

    pub fn try_from_fn<Err>(width: usize, height: usize, mut f: impl FnMut(Vector<usize, 2>) -> Result<T, Err>) -> Result<Self, Err> {
        let mut data = Vec::with_capacity(width * height);
        for row in 0..height {
            for col in 0..width {
                data.push(f([col, row].into())?)
            }
        }

        Ok(Self { width, height, data })
    }

    pub fn from_fn(width: usize, height: usize, mut f: impl FnMut(Vector<usize, 2>) -> T) -> Self {
        Self::try_from_fn(width, height, |coords| Ok::<T, ()>(f(coords))).unwrap()
    }

    pub fn new_with_value(width: usize, height: usize, value: T) -> Self
    where T: Clone {
        Self {
            width,
            height,
            data: vec![value; width * height]
        }
    }

    pub fn new_from_iterator(width: usize, height: usize, data: impl Iterator<Item=T>) -> Result<Self, Array2DConstructionError> {
        let data = data.collect::<Vec<T>>();
        if data.len() != width * height {
            return Err(Array2DConstructionError::WrongSize { width, height, num_elements: data.len() });
        }

        Ok(Self {
            width,
            height,
            data
        })
    }

    pub fn new_from_array<const N: usize>(width: usize, height: usize, data: [T; N]) -> Self {
        Self::new_from_iterator(width, height, data.into_iter()).unwrap()
    }

    pub fn size(&self) -> Vector<usize, 2> { [self.width(), self.height()].into() }
    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }

    fn is_in_bounds(&self, coords: Vector<usize, 2>) -> bool {
        coords[0] < self.width && coords[1] < self.height
    }

    fn index_from_coords(&self, coords: Vector<usize, 2>) -> usize {
        coords[0] + self.width * coords[1]
    }

    pub fn get(&self, coords: Vector<usize, 2>) -> Option<&T> {
        if !self.is_in_bounds(coords) { None? }
        let index = self.index_from_coords(coords);
        self.data.get(index)
    }

    pub fn get_mut(&mut self, coords: Vector<usize, 2>) -> Option<&mut T> {
        if !self.is_in_bounds(coords) { None? }
        let index = self.index_from_coords(coords);
        self.data.get_mut(index)
    }

    pub fn iter(&self) -> Array2DIterator<'_, T> {
        Array2DIterator {
            array: self,
            coords: [0, 0].into(),
        }
    }

    pub fn rows(&self) -> Array2DRowIterator<'_, T> {
        Array2DRowIterator {
            array: self,
            row: 0,
        }
    }

    pub fn map<S>(&self, mut f: impl FnMut(&Vector<usize, 2>, &T) -> S) -> Array2D<S> {
        Array2D::<S>::new_from_iterator(
            self.width,
            self.height,
            self.iter()
                .map(|(coords, value)| f(&coords, value))
        ).unwrap()
    }

    pub fn swap_rows(&mut self, first_row: usize, second_row: usize) where T: Clone {
        for col in 0..self.width {
            (
                self[[col, first_row].into()],
                self[[col, second_row].into()],
            ) = (
                self[[col, second_row].into()].clone(),
                self[[col, first_row].into()].clone(),
            )
        }
    }
}

impl<T> std::ops::Index<Vector<usize, 2>> for Array2D<T> {
    type Output = T;

    fn index(&self, coords: Vector<usize, 2>) -> &Self::Output {
        self.get(coords).unwrap()
    }
}

impl<T> std::ops::IndexMut<Vector<usize, 2>> for Array2D<T> {
    fn index_mut(&mut self, coords: Vector<usize, 2>) -> &mut Self::Output {
        self.get_mut(coords).unwrap()
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Vector<T, const N: usize> {
    data: [T; N]
}

impl<T: Default, const N: usize> Default for Vector<T, N> {
    fn default() -> Self {
        Self { data: core::array::from_fn(|_| T::default()) }
    }
}

impl<T, const N: usize> Vector<T, N> {
    pub fn new(data: [T; N]) -> Self { Self { data } }

    pub fn map<S>(&self, func: impl FnMut(T) -> S) -> Vector<S, N> where T: Clone {
        Vector::new(self.data.clone().map(func))
    }
}

impl<T: Copy, const N: usize> From<T> for Vector<T, N> {
    fn from(data: T) -> Self {
        Self { data: [data; N] }
    }
}

impl<T, const N: usize> From<[T; N]> for Vector<T, N> {
    fn from(data: [T; N]) -> Self {
        Self { data }
    }
}

impl<T, const N: usize> std::fmt::Display for Vector<T, N> where T: std::fmt::Display {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for index in 0..N {
            write!(f, "{}", self.data[index])?;
            if index != N - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")?;
        Ok(())
    }
}

impl<T, const N: usize> std::ops::Index<usize> for Vector<T, N> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl<T, const N: usize> std::ops::IndexMut<usize> for Vector<T, N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}

impl<T, const N: usize> std::ops::Add<Self> for Vector<T, N> where T: std::ops::Add<Output = T> + Clone {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(
            core::array::from_fn(|index| self.data[index].clone() + rhs.data[index].clone()),
        )
    }
}

impl<T, const N: usize> std::ops::AddAssign<Self> for Vector<T, N> where T: std::ops::AddAssign<T> + Clone {
    fn add_assign(&mut self, rhs: Self) {
        for index in 0..N {
            self[index] += rhs[index].clone()
        }
    }
}

impl<T, const N: usize> std::ops::Sub<Self> for Vector<T, N> where T: std::ops::Sub<Output = T> + Clone {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(
            core::array::from_fn(|index| self.data[index].clone() - rhs.data[index].clone()),
        )
    }
}

impl<T, const N: usize> std::ops::SubAssign<Self> for Vector<T, N> where T: std::ops::SubAssign<T> + Clone {
    fn sub_assign(&mut self, rhs: Self) {
        for index in 0..N {
            self[index] -= rhs.data[index].clone()
        }
    }
}

impl<T, const N: usize> std::ops::Mul<Self> for Vector<T, N> where T: std::ops::Mul<Output = T> + Clone {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(
            core::array::from_fn(|index| self.data[index].clone() * rhs.data[index].clone()),
        )
    }
}

impl<T, const N: usize> std::ops::MulAssign<Self> for Vector<T, N> where T: std::ops::MulAssign<T> + Clone {
    fn mul_assign(&mut self, rhs: Self) {
        for index in 0..N {
            self[index] *= rhs.data[index].clone()
        }
    }
}

impl<T, const N: usize> std::ops::Div<Self> for Vector<T, N> where T: std::ops::Div<Output = T> + Clone {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Self::new(
            core::array::from_fn(|index| self.data[index].clone() / rhs.data[index].clone()),
        )
    }
}

impl<T, const N: usize> std::ops::DivAssign<Self> for Vector<T, N> where T: std::ops::DivAssign<T> + Clone {
    fn div_assign(&mut self, rhs: Self) {
        for index in 0..N {
            self[index] /= rhs.data[index].clone()
        }
    }
}

impl<T, const N: usize> std::ops::Rem<Self> for Vector<T, N> where T: std::ops::Rem<Output = T> + Clone {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output {
        Self::new(
            core::array::from_fn(|index| self.data[index].clone() % rhs.data[index].clone()),
        )
    }
}

#[cfg(test)]
mod vector_tests {
    use super::Vector;

    #[test]
    fn can_construct_vector() {
        let vector = Vector::new([1, 2, 3]);
        assert_eq!(vector.data, [1, 2, 3]);
    }

    #[test]
    fn can_index_vector() {
        let vector = Vector::new([1, 2, 3]);
        assert_eq!(vector[0], 1);
        assert_eq!(vector[1], 2);
        assert_eq!(vector[2], 3);
    }

    #[test]
    fn can_add_vectors() {
        let a = Vector::new([1, 2, 3]);
        let b = Vector::new([4, 5, 6]);
        assert_eq!(a + b, Vector::new([5, 7, 9]));
    }

    #[test]
    fn can_sub_vectors() {
        let a = Vector::new([1, 2, 3]);
        let b = Vector::new([6, 5, 4]);
        assert_eq!(b - a, Vector::new([5, 3, 1]));
    }

    #[test]
    fn can_multiply_vectors() {
        let a = Vector::new([1, 2, 3]);
        let b = Vector::new([4, 5, 6]);
        assert_eq!(a * b, Vector::new([4, 10, 18]));
    }

    #[test]
    fn can_divide_vectors() {
        let a = Vector::new([1, 2, 3]);
        let b = Vector::new([4, 5, 6]);
        assert_eq!(b / a, Vector::new([4, 2, 2]));
    }

    #[test]
    fn can_scale_vectors() {
        let a = Vector::new([1, 2, 3]);
        assert_eq!(a * 2.into(), Vector::new([2, 4, 6]));
    }
}
