use std::clone;
use std::ops::{Mul, Add};
use std::fmt::Display;
use crate::field::Field;
#[derive(Debug, Clone)]
pub struct Matrix <T : Field + Copy, const str_count : usize, const col_count : usize = str_count> {
	pub data : [[T ; col_count] ; str_count],
}

impl<T, const M : usize, const N: usize> Matrix<T, M, N> 
	where T : Field + Copy
{
	pub fn at(&self, i : usize, j : usize) -> T {
		self.data[i][j]
	}
	pub fn set(&mut self, i : usize, j : usize, val : T) {
		self.data[i][j] = val
	}
	pub fn zero() -> Self {
		Matrix{ data : [[T::zero();N];M] }
	}
}

impl<T, const N : usize> Matrix<T, N>
	where T : Field + Copy
{
	pub fn id_matrix() -> Self {
		let mut data = [[T::zero();N];N];
		for i in 0..N {
			data[i][i] = T::one();
		}
		Self { data }
	}
}

impl<T, const M : usize, const N : usize> 
	Add<Matrix<T, M, N>> for Matrix<T, M, N> 
where 
	T : Field + Copy
{
	type Output = Matrix<T, M, N>;
	fn add(self, rhs: Matrix<T, M, N>) -> Self::Output {
		let mut data = [[T::zero();N];M];
		for (i,index) in data.iter_mut().enumerate() {
			for (j, jndex) in index.iter_mut().enumerate() {
				*jndex =
					self.data[i][j].plus(&rhs.data[i][j])
			}
		}
		Self::Output { data }
	}
}

impl<T, const M: usize, const N: usize, const L: usize> 
    Mul<Matrix<T, N, L>> for Matrix<T, M, N>
where
    T: Field + Copy
{
	type Output = Matrix<T, M, L>;
	fn mul(self, rhs: Matrix<T, N, L>) -> Self::Output {
		let mut data = [[T::zero();L];M];
		for i in 0..M {
			for j in 0..L {
				let mut sum = T::zero();
				for k in 0..N {
					sum = sum.plus(&self.at(i, k).multiply(&rhs.at(k, j)));
				}
				data[i][j] = sum;
			}
		}
		Self::Output { data }
	}
}

impl<T, const N: usize, const M: usize> Display for Matrix<T, M, N>
    where 
    T : Display + Field + Copy
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for index in self.data {
			write!(f, "[").expect("io error");
			for jndex in index{
				write!(f, "{},\t", jndex).expect("io error");
			}
			writeln!(f,"]").expect("io error");
		}
		write!(f, ";").expect("io error");
		Ok(())
    }
}