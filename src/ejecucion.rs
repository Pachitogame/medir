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
    match crate::procfs::leer_estado(pid) {
        Ok(texto) => {
            for line in texto.lines() {
                if line.starts_with("Pid:") {
                    eprintln!("{}", line);
                }
                if let Some(valor) = rss_kib(line) {
                    eprintln!("RSS observada: {valor} KiB");
                }
            }
        }
        Err(error) => {
            eprintln!("No se pudo leer /proc/{pid}/status: {}", error);
        }
    }
    let estado = hijo.wait()?;
    let duracion = inicio.elapsed();
    eprintln!("Tiempo real: {:?}", duracion);
    eprintln!("Estado del hijo: {}", estado);
    Ok(estado)

}