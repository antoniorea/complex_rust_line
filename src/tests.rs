// --- UNIT TESTS ---
// cargo test --lib
// src/tests.rs

use crate::procesar_operacion;
use super::*;

    #[test]
    fn test_suma_exitosa() {
        let args = vec![
            "-s".to_string(),
            "12.04".to_string(),
            "48.36".to_string(),
            "8.6".to_string(),
            "54.46".to_string(),
        ];
    assert_eq!(procesar_operacion(&args), Ok(Complex64::new(12.998887369329761, 15.995811430938293)));  //  13.00 + 16.00 j
    }

    #[test]
    fn test_comando_invalido() {
        let args = vec![
            "wrong".to_string(),
            "12.04".to_string(),
            "48.36".to_string(),
            "8.6".to_string(),
            "54.46".to_string(),
        ];
        assert!(procesar_operacion(&args).is_err());
    }

    #[test]
    fn test_argumentos_insuficientes() {
        let args = vec!["-s".to_string(), "23.90".to_string()];
        assert!(procesar_operacion(&args).is_err());
    }

    #[test]
    fn test_numero_invalido() {
        let args = vec![
            "-s".to_string(),
            "12.04".to_string(),
            "48.36".to_string(),
            "no_soy_un_numero".to_string(),
            "54.46".to_string(),
        ];
        assert!(procesar_operacion(&args).is_err());
    }