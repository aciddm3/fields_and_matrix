mod matrix;
mod field;

use matrix::Matrix;

fn main() {
let matrix_e = Matrix::<f64, 4, 4> {
    data: [
        [1.0, 1.0, 1.0, 1.0],
        [2.0, 2.0, 2.0, 2.0],
        [3.0, 3.0, 3.0, 3.0],
        [4.0, 4.0, 4.0, 4.0],
    ],
};
let sum = matrix_e.clone() + matrix_e;
println!("Сложение одинаковых матриц:\n{}", sum);

// Ожидаемый вывод:
// 2	2	2	2	
// 4	4	4	4	
// 6	6	6	6	
// 8	8	8	8

}
