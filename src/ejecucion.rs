use crate::procfs::rss_kib;

pub(crate) fn ejecutar(
    programa: std::ffi::OsString,
    argumentos: impl Iterator<Item = std::ffi::OsString>,
) -> std::io::Result<std::process::ExitStatus> {
    let mut command = std::process::Command::new(programa);
    command.args(argumentos);
    let inicio = std::time::Instant::now();
    let mut hijo = command.spawn()?;
    let pid = hijo.id();
    eprintln!("PID del hijo: {}", pid);
    let mut max_rss: Option<u64> = None;
    let mut tiempo_anterior: Option<std::time::Duration> = None;
    let mut cpu_anterior: Option<(u64, std::time::Duration)> = None;
   let estado = loop{
      match hijo.try_wait()? {
          Some(estado) => {
            break estado;
          }
          None => {
              match crate::procfs::leer_stat(pid) {
                  Ok(texto) => {
                      match crate::procfs::ticks_cpu(&texto) {
                          Some(ticks) =>{
                              let actual = inicio.elapsed();
                              if let Some((ticks_previos, tiempo_previo)) = cpu_anterior{
                                  let intervalo = actual-tiempo_previo;
                                  if intervalo.is_zero(){
                                      eprintln!("Δticks={} | Δt={} ms | CPU=—",(ticks-ticks_previos), intervalo.as_millis())
                                  } else {
                                      let porcentaje_cpu_usado = 100.0 * ((((ticks as f64) - (ticks_previos as f64)) / 100.0) / (actual - tiempo_previo).as_secs_f64());
                                      eprintln!("Δticks={} | Δt={} ms | CPU={porcentaje_cpu_usado:.1} %",(ticks-ticks_previos), (actual-tiempo_previo).as_millis())
                                  }
                              } else{
                                  eprintln!("Δticks=— | Δt=— | CPU=—")
                              }
                              cpu_anterior = Some((ticks, actual));
                              eprintln!("CPU acumulada: {ticks} ticks")
                          }
                          None =>{
                              eprintln!("Faltan campos validos en /proc/{pid}/stat")
                          }
                      }
                  }
                  Err(error) =>{
                      eprintln!("No se pudo leer /proc/{pid}/stat: {}", error);
                  }
              }
              match crate::procfs::leer_estado(pid) {
                  Ok(texto) => {
                      let tiempo_prov = inicio.elapsed();
                      for line in texto.lines() {
                          if line.starts_with("Pid:") {
                              eprintln!("{}", line);
                          }
                          if let Some(valor) = rss_kib(line) {
                              if let Some(anterior) = tiempo_anterior{
                                  let dif_tiempo = tiempo_prov -anterior;
                                  eprintln!("t={} ms | Δt={} ms | RSS observada: {valor} KiB", tiempo_prov.as_millis(), dif_tiempo.as_millis());
                              } else{
                                  eprintln!("t={} ms | Δt=— | RSS observada: {valor} KiB", tiempo_prov.as_millis());
                              }
                              tiempo_anterior = Some(tiempo_prov);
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
                      eprintln!("No se pudo leer /proc/{pid}/status: {}", error);
                  }
              }
          }
      }
       std::thread::sleep(std::time::Duration::from_millis(100))
   };
    let duracion = inicio.elapsed();
    if let Some(maximo) = max_rss {
        eprintln!("RSS máxima observada: {maximo} KiB");
    } else{
        eprintln!("RSS: sin muestras");
    }
    eprintln!("Tiempo real: {:?}", duracion);
    eprintln!("Estado del hijo: {}", estado);
    Ok(estado)

}