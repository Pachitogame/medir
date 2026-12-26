#[test]
fn informa_fallo_de_arranque(){
    let salida = std::process::Command::new(env!("CARGO_BIN_EXE_medir")).args(["--", "./ejecutable-que-no-existe"]).output().expect("No se pudo ejecutar medir");
    let texto = String::from_utf8_lossy(&salida.stderr);
    assert_eq!(salida.status.code(), Some(1));
    assert!(texto.contains("No se pudo iniciar \"./ejecutable-que-no-existe\""))
}

#[test]
fn conserva_argumentos_y_salida(){
    let salida = std::process::Command::new(env!("CARGO_BIN_EXE_medir")).args(["--", "printf", r"<%s>\n", "hola mundo", "fin"]).output().expect("No se pudo ejecutar medir");
    assert!(salida.status.success());
    assert_eq!(salida.stdout.as_slice(), b"<hola mundo>\n<fin>\n")
}

#[test]
fn informa_codigo_de_salida(){
    let salida = std::process::Command::new(env!("CARGO_BIN_EXE_medir")).args(["--", "sh", "-c", "exit 15"]).output().expect("No se pudo ejecutar medir");
    let texto = String::from_utf8_lossy(&salida.stderr);
    assert!(salida.status.success());
    assert_eq!(texto.lines().last(), Some("Código de salida: 15"))
}

#[test]
fn informa_terminacion_por_senal(){
    let salida = std::process::Command::new(env!("CARGO_BIN_EXE_medir")).args(["--", "sh", "-c", r#"kill -TERM "$$""#]).output().expect("No se pudo ejecutar medir");
    let texto = String::from_utf8_lossy(&salida.stderr);
    assert!(salida.status.success());
    assert_eq!(texto.lines().last(), Some("Terminación por señal: 15"))
}