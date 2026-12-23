pub(crate) fn mostrar_contexto(pausa: std::time::Duration) {
    eprintln!("Alcance: proceso lanzado y sus hilos (excluye procesos hijos)");
    eprintln!("Pausa de muestreo: {} ms", pausa.as_millis());
}