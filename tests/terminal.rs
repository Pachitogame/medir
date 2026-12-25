#[test]
fn informa_fallo_de_arranque(){
    let salida = std::process::Command::new(env!("CARGO_BIN_EXE_medir")).args(["--", "./ejecutable-que-no-existe"]).output().expect("No se pudo ejecutar medir");
    let texto = String::from_utf8_lossy(&salida.stderr);
    assert_eq!(salida.status.code(), Some(1));
    assert!(texto.contains("No se pudo iniciar \"./ejecutable-que-no-existe\""))
}