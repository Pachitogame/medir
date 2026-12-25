use std::os::unix::process::ExitStatusExt;
pub(crate) fn mostrar_contexto(pausa: std::time::Duration) {
    eprintln!("Alcance: proceso lanzado y sus hilos (excluye procesos hijos)");
    eprintln!("Pausa de muestreo: {} ms", pausa.as_millis());
}

pub(crate) fn mostrar_terminacion(estado: &std::process::ExitStatus){
    match estado.code(){
        Some(codigo) => {
            eprintln!("Código de salida: {}", codigo)
        }
        None => {
            if let Some(n_senyal) = estado.signal(){
                eprintln!("Terminación por señal: {}", n_senyal)
            }
        }
    }
}