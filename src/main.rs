use std::io::stdin;

fn sum_one(number: i32) -> i32 {
    let final_number: i32 = number + 1;
    return final_number;
}

fn main() {

    let mut number: String = String::new();
    println!("Escribe el numero para sumarle 1: ");
    stdin().read_line(&mut number).unwrap();
    let int_number: i32 = number.trim().parse().unwrap();
    println!("{}", sum_one(int_number));
}
