pub(crate) fn ejecutar(
    programa: std::ffi::OsString,
    argumentos: impl Iterator<Item = std::ffi::OsString>,
) -> std::io::Result<std::process::ExitStatus> {
    let mut command = std::process::Command::new(programa);
    command.args(argumentos);
    let inicio = std::time::Instant::now();
    let mut hijo = command.spawn()?;
    let estado = hijo.wait()?;
    let duracion = inicio.elapsed();
    eprintln!("Tiempo real: {:?}", duracion);
    eprintln!("Estado del hijo: {}", estado);
    Ok(estado)

}