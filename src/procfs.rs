
pub(crate) fn leer_estado(pid: u32) -> std::io::Result<String> {
    let ruta = format!("/proc/{}/status", pid);
    std::fs::read_to_string(ruta)
}

pub(crate) fn rss_kib(linea: &str) -> Option<u64>{
    let mut campos = linea.split_whitespace();
    if campos.next() != Some("VmRSS:"){
        return None;
    }
    let palabra = campos.next();
    let cantidad = palabra?.parse::<u64>().ok();
    if campos.next() != Some("kB"){
        return None;
    }
    cantidad
}

#[cfg(test)]
mod tests{
    use super::rss_kib;
    #[test]
    fn interpreta_vmrss(){
        assert_eq!(rss_kib("VmRSS: 472 kB"), Some(472));
        assert_eq!(rss_kib("VmRSS:\t0 kB"), Some(0));
        assert_eq!(rss_kib("VmRSS: 472"), None);
        assert_eq!(rss_kib("VmRSS: 472 MB"), None);
        assert_eq!(rss_kib("VmSize: 472 kB"), None);
        assert_eq!(rss_kib("VmRSS: dato kB"), None);
    }
}