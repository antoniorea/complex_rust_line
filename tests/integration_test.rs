// tests/integration_test.rs
// cargo test --test integration_test
use num_complex::Complex64;
use complex_rust_line::procesar_operacion;

#[test]
fn test_integracion_flujo_completo() {
    // Simulamos exactamente los argumentos que pasaría la línea de comandos
    let args = vec![
        //"target/debug/complex_rust_line".to_string(),
        "-s".to_string(),
        "12.04".to_string(),
        "48.36".to_string(),
        "8.6".to_string(),
        "54.46".to_string(),
    ];

    let resultado = procesar_operacion(&args);
    
    assert!(resultado.is_ok());
    assert_eq!(resultado.unwrap(), Complex64::new(12.998887369329761, 15.995811430938293));  //  13.00 + 16.00 j
}