
pub(crate) fn leer_estado(pid: u32) -> std::io::Result<String> {
    let ruta = format!("/proc/{}/status", pid);
    std::fs::read_to_string(ruta)
}