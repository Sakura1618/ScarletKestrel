//! Compact logs carry only the player's own events and visible observations.
use vera20k_sdk::log;

pub(super) fn event(name: &str, values: &[i32]) {
    let mut buf = [0u8; 120];
    let mut n = name.len().min(42);
    buf[..n].copy_from_slice(&name.as_bytes()[..n]);
    for &v in values.iter().take(6) {
        buf[n] = b' ';
        n += 1;
        if v < 0 {
            buf[n] = b'-';
            n += 1;
        }
        let mut x = v.unsigned_abs();
        let start = n;
        loop {
            buf[n] = b'0' + (x % 10) as u8;
            n += 1;
            x /= 10;
            if x == 0 {
                break;
            }
        }
        buf[start..n].reverse();
    }
    if let Ok(s) = core::str::from_utf8(&buf[..n]) {
        log(s)
    }
}
