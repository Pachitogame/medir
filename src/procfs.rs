
pub(crate) fn leer_estado(pid: u32) -> std::io::Result<String> {
    let ruta = format!("/proc/{}/status", pid);
    std::fs::read_to_string(ruta)
}

pub(crate) fn leer_stat(pid: u32) -> std::io::Result<String> {
    let ruta = format!("/proc/{}/stat", pid);
    std::fs::read_to_string(ruta)
}

pub(crate) fn ticks_cpu(linea: &str) -> Option<u64>{
   let (_, derecha) = linea.rsplit_once(')')?;
    let mut campos = derecha.split_whitespace();
    let utime = campos.nth(11);
    let stime = campos.next();
    if let Some(utime_64) = utime?.parse::<u64>().ok(){
        if let Some(stime_64) = stime?.parse::<u64>().ok(){
            Some(utime_64 + stime_64)
        } else{
            None
        }
    } else{
        None
    }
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
    use super::ticks_cpu;
    #[test]
    fn interpreta_ticks_cpu(){
        assert_eq!(ticks_cpu("1234 (mi) programa) S 1 2 3 4 5 6 7 8 9 10 5 2 41 42"), Some(7));
        assert_eq!(ticks_cpu("1234 (mi) programa) S 1 2 3 4 5 6 7 8 9 10 5"), None);
    }
}