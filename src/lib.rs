// Esta función recibe los argumentos y devuelve el resultado o un mensaje de error
use std::f64::consts::PI;           //    const PI: f64 = 3.14159265359;
use num_complex::Complex64;



pub fn procesar_operacion(args: &[String]) -> Result< num_complex::Complex<f64>, String > {
    if args.len() < 5 {
        return Err("Uso correcto: <nombre_programa> -subcommand <mod1> <arg1 en grados> <mod2> <arg2 en grados>".to_string());
    }

    let subcommand = args[0].clone();
    let num0_str = &args[1];
    let num1_str = &args[2];
    let num2_str = &args[3];
    let num3_str = &args[4];


    
    let num0: f64 = num0_str.parse()
        .map_err(|_| format!("Error: '{}' no es un número válido.", num1_str))?;

    let num1: f64 = num1_str.parse()
        .map_err(|_| format!("Error: '{}' no es un número válido.", num2_str))?;

    let num2: f64 = num2_str.parse()
        .map_err(|_| format!("Error: '{}' no es un número válido.", num1_str))?;

    let num3: f64 = num3_str.parse()
        .map_err(|_| format!("Error: '{}' no es un número válido.", num2_str))?;

    // 3. Transformar los 4 numeros en dos numeros complejos
    let z1 = Complex64::from_polar(num0, num1 * PI / 180.0);
    let z2 = Complex64::from_polar(num2, num3 * PI / 180.0); 

    match subcommand.as_str() {
          // EXAMPLE FOR CONVERSION OPERATIONS
          "-s" | "-S" => {
              if args.len() != 5 {
                  print_usage_and_exit();
              }              
              Ok( z1 + z2 )              
          },
    
        "-r" | "-R" => {
            if args.len() != 5 {
                print_usage_and_exit();
            }            
            Ok( z1 - z2 )            
        },
        "-m" | "-M" => {
            if args.len() != 5 {
                print_usage_and_exit();
            }            
            Ok( z1 * z2 )    
        },
        "-d" | "-D" => {
            let z0 = Complex64::new(0.0, 0.0);
            if z2 == z0 {
                print_usage_and_exit();
            }
            if args.len() != 5 {
                print_usage_and_exit();
            }            
            Ok( z1 / z2 )            
        },
        &_ => Err("Wrong operation".to_string()),
    }
}



fn print_usage_and_exit() {
    println!("nombre_programa -subcommand mod1 arg1(en grados) mod2 arg2(en grados)");
    println!("subcommand: -s sumar");
    println!("subcommand: -r restar");
    println!("subcommand: -m multiplicar");
    println!("subcommand: -d dividir");
    // **OPTION**
    // Print useful information about what subcommands and arguments you can use
    // println!("...");
    std::process::exit(-1);
}



   


// Declaramos el módulo de pruebas apuntando al nuevo archivo
// #[cfg(test)] asegura que este archivo 'tests.rs' no se incluya en el binario final de producción
#[cfg(test)]
mod tests;