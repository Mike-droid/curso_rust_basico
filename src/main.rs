use std::io::stdin;

fn main() {
    let numero_1: i32 = 1;
    let numero_2: i32 = 2;

    let suma: i32 = numero_1 + numero_2;

    loop {
        println!("Suma de {numero_1} y {numero_2}: ");

        let mut suma_usuario = String::new();
        stdin().read_line(&mut suma_usuario).unwrap();

        let suma_usuario_int: i32 = suma_usuario.trim().parse().unwrap();

        if suma_usuario_int == suma {
            println!("El resultado {suma} es correcto, bien hecho!");
            break;
        } else {
            println!("El resultado {suma_usuario_int} no es correcto. Intenta de nuevo: ");
        }
    }
}
