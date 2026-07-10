// Reading 4 numbers from command line
// crate num-complex
/*
    Este programa suma , resta , multiplica o divide dos numeros complejos en coord. polares
    los argumentos deben estar expresados en grados
$ ./complex_rust_line -s 12.04 48.36 8.6 54.46
Please enter the values for mudule and argument in degrees, separated with a space
First & Second complex numbers :
12.04 48.36 8.6 54.46
-s 12.04 48.36 8.6 54.46
z1 + z2:  El mod. de z es : 20.61; el arg. de z en grados es : 50.90    - Coord Cart. : 13.00 + 16.00 j
-r 12.04 48.36 8.6 54.46
z1 - z2:  El mod. de z es : 3.61; el arg. de z en grados es : 33.68     - Coord Cart. : 3.00 + 2.00 j
-m 12.04 48.36 8.6 54.46
z1 + z2:  El mod. de z es : 103.54; el arg. de z en grados es : 102.82  - Coord Cart. : -22.98 + 100.96 j
-d 12.04 48.36 8.6 54.46
z1 + z2:  El mod. de z es : 1.40; el arg. de z en grados es : -6.10     - Coord Cart. : 1.39 + -0.15 j
*/
use std::env;
use std::f64::consts::PI;  


// Reemplaza 'suma_app' por el nombre de tu paquete si es distinto
use complex_rust_line::procesar_operacion; 



fn main() {    

    // 1. Recolectar los argumentos y saltar el primer elemento (nombre del ejecutable)
    let args: Vec<String> = env::args().skip(1).collect();
   


    match procesar_operacion(&args) {
        Ok(z) => {
            print!("\nz1 op z2:  El mod. de z es : {:.2}; el arg. de z en grados es : {:.2}" , z.norm(), z.arg() * 180.0 / PI);
            println!("\t- Coord Cart. : {:.2} + {:.2} j", z.re, z.im);
        },
        Err(error) => println!("{}", error),
    }
    
    // if args.is_empty() {
    //     println!("Por favor, introduce al menos un número.");
    //     return;
    // }

    // // 2. Procesar los argumentos y convertirlos a números
    // let num: Vec<f64> = args
    //     .iter()
    //     .map(|x| x.parse::<f64>().expect("Uno de los argumentos no es un número válido"))
    //     .collect();

    // // 3. Transformar los 4 numeros en dos numeros complejos
    // let z1 = Complex64::from_polar(num[0], num[1] * PI / 180.0);
    // let z2 = Complex64::from_polar(num[2], num[3] * PI / 180.0);    
    
    // // 4. Sumar y restar los dos numeros comlejos
    // let (z, w) = (z1 + z2, z1 - z2);

    // 5. Mostrar en pantalla el reultado ( la suma y la resta)
    // print!("\nz1 + z2:  El mod. de z es : {:.2}; el arg. de z en grados es : {:.2}", z.norm(), z.arg() * 180.0 / PI);
    // println!("\t- Coord Cart. : {:.2} + {:.2} j", z.re, z.im);
    // print!("z1 - z2:  El mod. de z es : {:.2}; el arg. de z en grados es : {:.2}", w.norm(), w.arg() * 180.0 / PI);
    // println!("\t- Coord Cart. : {:.2} + {:.2} j", w.re, w.im);
}

