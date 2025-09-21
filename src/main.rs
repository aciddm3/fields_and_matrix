mod lib;

use lib::matrix::Matrix;

fn main() {
    let expected_inverse = Matrix {
        data: [
                [1.0, 2.0],
                [2.0, 4.0],
            ],
    };

    println!("{}", expected_inverse.inv().unwrap() * expected_inverse);
}