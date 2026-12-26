use std::io::ErrorKind;
use crate::informe::{mostrar_muestra, mostrar_resumen};
use crate::procfs::rss_kib;

pub(crate) fn ejecutar(
    programa: std::ffi::OsString,
    argumentos: impl Iterator<Item = std::ffi::OsString>,
) -> std::io::Result<std::process::ExitStatus> {
    let mut command = std::process::Command::new(&programa);
    command.args(argumentos);
    let salida =  std::process::Command::new("getconf").arg("CLK_TCK").output()?;
    if !salida.status.success() {
        return Err(std::io::Error::other("Falló getconf CLK_TCK"));
    }
    let ticks = String::from_utf8_lossy(&salida.stdout);
    let ticks_por_segundo: u64 = match ticks.trim().parse::<u64>(){
        Err(_) | Ok(0)  => {
            return Err(std::io::Error::new(ErrorKind::InvalidData, "Salida de ticks inválida o igual a 0"))
        }
        Ok(n) =>{
            eprintln!("Ticks por segundo {}", n);
            n
        }
    };
    let inicio = std::time::Instant::now();
    let mut hijo = match command.spawn() {
        Ok(hijo) => {
            hijo
        }
        Err(e) => {
            return Err(std::io::Error::new(e.kind(), format!("No se pudo iniciar {programa:?}: {e}")));
        }
    };
    let pid = hijo.id();
    eprintln!("PID del hijo: {}", pid);
    let mut max_rss: Option<u64> = None;
    let mut hubo_intervalo_cpu = false;
    let mut cpu_anterior: Option<(u64, std::time::Duration)> = None;
    let pausa_muestreo = std::time::Duration::from_millis(100);
   let estado = 'medicion: loop{
      match hijo.try_wait()? {
          Some(estado) => {
            break estado;
          }
          None => {
              let mut cpu_muestra: Option<f64> = None;
              let mut rss_muestra: Option<u64> = None;

              match crate::procfs::leer_stat(pid) {
                  Ok(texto) => {
                      match crate::procfs::ticks_cpu(&texto) {
                          Some(ticks) =>{
                              let actual = inicio.elapsed();
                              if let Some((ticks_previos, tiempo_previo)) = cpu_anterior{
                                  let intervalo = actual-tiempo_previo;
                                  if !intervalo.is_zero(){
                                      hubo_intervalo_cpu = true;
                                      let porcentaje_cpu_usado = 100.0 * ((((ticks as f64) - (ticks_previos as f64)) / ticks_por_segundo as f64) / intervalo.as_secs_f64());
                                      cpu_muestra = Some(porcentaje_cpu_usado);
                                  }
                              }
                              cpu_anterior = Some((ticks, actual));
                          }
                          None =>{
                              eprintln!("Faltan campos validos en /proc/{pid}/stat")
                          }
                      }
                  }
                  Err(error) =>{
                      if error.kind() == ErrorKind::NotFound {
                          if let Some(estado) = hijo.try_wait()?{
                              break 'medicion estado;
                          }
                      }
                      eprintln!("No se pudo leer /proc/{pid}/stat: {}", error);
                  }
              }
              match crate::procfs::leer_estado(pid) {
                  Ok(texto) => {
                      for line in texto.lines() {
                          if let Some(valor) = rss_kib(line) {
                              rss_muestra = Some(valor);
                              if let Some(actual) = max_rss {
                                  if valor > actual {
                                    max_rss = Some(valor);
                                  }
                              } else{
                                  max_rss = Some(valor);
                              }
                          }
                      }
                  }
                  Err(error) => {
                      if error.kind() == ErrorKind::NotFound {
                          if let Some(estado) = hijo.try_wait()? {
                              if cpu_muestra.is_some(){
                                  mostrar_muestra(inicio.elapsed(), cpu_muestra, None);
                              }
                                  break 'medicion estado
                          }
                      }
                      eprintln!("No se pudo leer /proc/{pid}/status: {}", error);
                  }
              }
              mostrar_muestra(inicio.elapsed(), cpu_muestra, rss_muestra);
          }
      }
       let espera = std::time::Instant::now();
       let paso = std::time::Duration::from_millis(5);

       loop {
           let restante = pausa_muestreo.saturating_sub(espera.elapsed());
           if restante.is_zero(){
               break
           }
           if let Some(estado) = hijo.try_wait()? {
               break 'medicion estado
           }
           std::thread::sleep(paso.min(restante));
       }
   };
    let duracion = inicio.elapsed();
    mostrar_resumen(pausa_muestreo, hubo_intervalo_cpu, max_rss, duracion, &estado);
    Ok(estado)

}