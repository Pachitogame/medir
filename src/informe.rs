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

pub(crate) fn mostrar_resumen(pausa: std::time::Duration, hubo_intervalo_cpu: bool, max_rss: Option<u64>, duracion: std::time::Duration, estado: &std::process::ExitStatus){
    mostrar_contexto(pausa);
    if !hubo_intervalo_cpu {
        eprintln!("CPU: sin intervalo medible")
    }
    if let Some(maximo) = max_rss {
        eprintln!("RSS máxima observada: {maximo} KiB");
    } else{
        eprintln!("RSS: sin muestras");
    }
    eprintln!("Tiempo real: {:?}", duracion);
    mostrar_terminacion(estado);
}

pub(crate) fn mostrar_muestra(tiempo: std::time::Duration, cpu: Option<f64>, rss: Option<u64>){
    let texto_cpu = match cpu {
        Some(p) => format!("{p:.1} %"),
        None => String::from("—"),
    };

    let texto_rss = match rss {
        Some(kib) => format!("{kib} KiB"),
        None => String::from("—"),
    };

    eprintln!("Muestra: t={} ms | CPU={texto_cpu} | RSS={texto_rss}", tiempo.as_millis());
}