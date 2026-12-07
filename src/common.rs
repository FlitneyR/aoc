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

pub struct Array2D<T> {
    width: usize,
    height: usize,
    data: Vec<T>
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

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }

    fn index_from_coords(&self, coords: (usize, usize)) -> usize {
        coords.0 + self.width * coords.1
    }

    pub fn get(&self, coords: (usize, usize)) -> Option<&T> {
        let index = self.index_from_coords(coords);
        self.data.get(index)
    }

    pub fn get_mut(&mut self, coords: (usize, usize)) -> Option<&mut T> {
        let index = self.index_from_coords(coords);
        self.data.get_mut(index)
    }
}

impl<T> std::ops::Index<(usize, usize)> for Array2D<T> {
    type Output = T;

    fn index(&self, coords: (usize, usize)) -> &Self::Output {
        self.get(coords).unwrap()
    }
}

impl<T> std::ops::IndexMut<(usize, usize)> for Array2D<T> {
    fn index_mut(&mut self, coords: (usize, usize)) -> &mut Self::Output {
        self.get_mut(coords).unwrap()
    }
}
