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
   let estado = loop{
      match hijo.try_wait()? {
          Some(estado) => {
            break estado;
          }
          None => {
              match crate::procfs::leer_estado(pid) {
                  Ok(texto) => {
                      for line in texto.lines() {
                          if line.starts_with("Pid:") {
                              eprintln!("{}", line);
                          }
                          if let Some(valor) = rss_kib(line) {
                              eprintln!("RSS observada: {valor} KiB");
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