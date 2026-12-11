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
    println!("{:?}", programa);
    for valor in argumento{
        println!("{:?}", valor)
    }
}