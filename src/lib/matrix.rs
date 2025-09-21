use std::ops::{Add, Mul, Sub};
use std::fmt::Display;
use crate::lib::field::Field;
#[derive(Debug, Clone)]
pub struct Matrix <T : Field + Copy, const STR_COUNT : usize, const COL_COUNT : usize = STR_COUNT> {
	pub data : [[T ; COL_COUNT] ; STR_COUNT],
}

impl<T, const M : usize, const N: usize> Matrix<T, M, N> 
	where T : Field + Copy
{
	pub fn size(&self) -> (usize, usize) {
		(M, N)
	}
	pub fn at(&self, i : usize, j : usize) -> T {
		self.data[i][j]
	}
	pub fn set(&mut self, i : usize, j : usize, val : T) {
		self.data[i][j] = val
	}
}

impl<T, const M : usize, const N: usize> Matrix<T, M, N> 
	where T : Field + Copy
{
	pub fn zero() -> Self {
		Matrix{ data : [[T::zero();N];M] }
	}

	pub fn ones() -> Self {
		Matrix{ data : [[T::one();N];M] }
	}

	pub fn transpose(&self) -> Matrix<T, N, M> {
		let mut data = [[T::zero();M];N];
		for i in 0..N {
			for j in 0..M {
				data[i][j] = self.data[j][i];
			}	
		}
		Matrix { data }
	}

	pub fn negative(&self) -> Self {
		let mut data = [[T::zero();N];M];
		for i in 0..M {
			for j in 0..N {
				data[i][j] = self.data[i][j].negative();
			}	
		}
		Matrix { data }
	}
}

impl<T, const N: usize> Matrix<T, N> 
	where T : Field + Copy + PartialEq
{
	pub fn det(&self) -> T {
        let mut matrix = self.clone();
        let mut num_swaps: usize = 0;

        for i in 0..N {
            let mut pivot_row = i;
            while pivot_row < N && matrix.at(pivot_row, i) == T::zero() {
                pivot_row += 1;
            }

            if pivot_row == N {
                return T::zero();
            }

            if pivot_row != i {
                for j in 0..N {
                    let temp = matrix.at(i, j);
                    matrix.set(i, j, matrix.at(pivot_row, j));
                    matrix.set(pivot_row, j, temp);
                }
                num_swaps += 1;
            }

            let pivot_val = matrix.at(i, i);
            for j in (i + 1)..N {
                let factor = matrix.at(j, i).div(&pivot_val).unwrap_or(T::zero());
                for k in i..N {
                    let original_val = matrix.at(j, k);
                    let to_subtract = matrix.at(i, k).multiply(&factor);
                    matrix.set(j, k, original_val.minus(&to_subtract));
                }
            }
        }
        
		let mut det = T::one();
        for i in 0..N {
            det = det.multiply(&matrix.at(i, i));
        }

        if num_swaps % 2 != 0 {
            det.negative()
        } else {
            det
        }
    }

	pub fn inv(&self) -> Option<Self> {
		let det = self.det();

		if det == T::zero() {
			return None;
		}
		let mut work_matrix = self.clone();
        let mut inverse_matrix = Self::id_matrix();

		for i in 0..N {
            // 1. Поиск опорного элемента и перестановка строк
            let mut pivot_row = i;
            while pivot_row < N && work_matrix.at(pivot_row, i) == T::zero() {
                pivot_row += 1;
            }
            // Это должно быть проверено детерминантом, но на всякий случай
            if pivot_row == N { return None; } 

            if pivot_row != i {
                // Временно меняем строки местами в обеих матрицах
                for j in 0..N {
                    let val = work_matrix.at(i, j);
                    work_matrix.set(i, j, work_matrix.at(pivot_row, j));
                    work_matrix.set(pivot_row, j, val);
                    
                    let inv_val = inverse_matrix.at(i, j);
                    inverse_matrix.set(i, j, inverse_matrix.at(pivot_row, j));
                    inverse_matrix.set(pivot_row, j, inv_val);
                }
            }
			// 2. Нормализация опорной строки (делим на опорный элемент)
            let pivot_val = work_matrix.at(i, i);
            for j in 0..N {
                let val = work_matrix.at(i, j);
                work_matrix.set(i, j, val.div(&pivot_val).unwrap());

                let inv_val = inverse_matrix.at(i, j);
                inverse_matrix.set(i, j, inv_val.div(&pivot_val).unwrap());
            }
			// 3. Обнуление остальных элементов в столбце
            for j in 0..N {
                if i != j {
                    let factor = work_matrix.at(j, i);
                    for k in 0..N {
                        let original_val = work_matrix.at(j, k);
                        let to_subtract = work_matrix.at(i, k).multiply(&factor);
                        work_matrix.set(j, k, original_val.minus(&to_subtract));

                        let inv_original_val = inverse_matrix.at(j, k);
                        let inv_to_subtract = inverse_matrix.at(i, k).multiply(&factor);
                        inverse_matrix.set(j, k, inv_original_val.minus(&inv_to_subtract));
                    }
                }
            }
        }
        Some(inverse_matrix)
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

impl<T, const M : usize, const N : usize> 
	Sub<Matrix<T, M, N>> for Matrix<T, M, N> 
where 
	T : Field + Copy
{
	type Output = Matrix<T, M, N>;
	fn sub(self, rhs: Matrix<T, M, N>) -> Self::Output {
		let mut data = [[T::zero();N];M];
		for (i,index) in data.iter_mut().enumerate() {
			for (j, jndex) in index.iter_mut().enumerate() {
				*jndex =
					self.data[i][j].minus(&rhs.data[i][j])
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

impl<T, const M: usize, const N: usize> 
    Mul<T> for Matrix<T, M, N>
where
    T: Field + Copy
{
	type Output = Matrix<T, M, N>;
	fn mul(self, rhs: T) -> Self::Output {
		let mut data = [[T::zero();N];M];
		for i in 0..M {
			for j in 0..N {
				data[i][j] = self.data[i][j].multiply(&rhs);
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
		for i in 0..M {
		write!(f, "[").expect("io error");
				for j in 0..N-1 {
				write!(f, "{};\t", self.data[i][j]).expect("io error");
			}
			writeln!(f, "{}\t]", self.data[i][N-1]).expect("io error");
		}
		write!(f, "({}x{})", self.size().0, self.size().1).expect("io error");
		Ok(())
    }
}