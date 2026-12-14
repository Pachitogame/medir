mod ejecucion;
mod procfs;
mod informe;

fn main() {
    let mut argumento = std::env::args_os().skip(1);
    let primero = argumento.next();
    if primero.as_deref() != Some(std::ffi::OsStr::new("--")) {
        eprintln!("Uso: medir -- PROGRAMA [ARGUMENTO ...]");
        std::process::exit(1);
    }
    let Some(programa) = argumento.next() else {
        eprintln!("Uso: medir -- PROGRAMA [ARGUMENTO ...]");
        std::process::exit(1);
    };
    if let Err(error) = ejecucion::ejecutar(programa, argumento){
        eprintln!("{}", error);
        std::process::exit(1);
    }
}