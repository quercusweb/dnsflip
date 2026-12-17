//! Mesure de latence DNS : vraie requête UDP/53 (pas d'ICMP, donc aucun droit admin requis).
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// Requête DNS « A example.com », en-tête + question.
fn query(id: u16) -> Vec<u8> {
    let mut q = vec![(id >> 8) as u8, id as u8, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in ["example", "com"] {
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 1, 0, 1]);
    q
}

/// Temps de réponse en ms (meilleur de 3 essais), `None` si le serveur ne répond pas.
pub fn measure(ip: IpAddr) -> Option<u32> {
    let bind = if ip.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let sock = UdpSocket::bind(bind).ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(1200))).ok()?;
    sock.connect(SocketAddr::new(ip, 53)).ok()?;
    let mut best: Option<u32> = None;
    let mut buf = [0u8; 512];
    for n in 0..3u16 {
        let id = 0xD150 + n;
        let start = Instant::now();
        if sock.send(&query(id)).is_err() {
            continue;
        }
        if let Ok(len) = sock.recv(&mut buf) {
            if len >= 12 && u16::from_be_bytes([buf[0], buf[1]]) == id {
                let ms = (start.elapsed().as_secs_f64() * 1000.0).round().max(1.0) as u32;
                best = Some(best.map_or(ms, |b| b.min(ms)));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn query_is_well_formed() {
        let q = query(0x1234);
        assert_eq!(&q[..2], &[0x12, 0x34]);
        assert_eq!(q.len(), 12 + 1 + 7 + 1 + 3 + 1 + 4);
    }
}
