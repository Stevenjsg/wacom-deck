//! Linux. Una suspensión puede dejar descriptores abiertos sin eventos de desconexión.
use crate::lang::tr;
use std::{
    io::{self, Read},
    os::{
        fd::AsRawFd,
        raw::{c_int, c_long, c_ulong},
    },
    time::{Duration, Instant},
};

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}
#[repr(C)]
struct Timespec {
    seconds: c_long,
    nanos: c_long,
}
unsafe extern "C" {
    fn poll(fds: *mut PollFd, count: c_ulong, millis: c_int) -> c_int;
    fn clock_gettime(id: c_int, time: *mut Timespec) -> c_int;
}

fn boot_time() -> Option<Duration> {
    const CLOCK_BOOTTIME: c_int = 7;
    let mut time = Timespec {
        seconds: 0,
        nanos: 0,
    };
    // SAFETY: el puntero corresponde a un timespec de la ABI de Linux.
    let ok = unsafe { clock_gettime(CLOCK_BOOTTIME, &mut time) } == 0;
    ok.then(|| Duration::new(time.seconds as u64, time.nanos as u32))
}

fn resumed(start: Duration, current: Duration, active: Duration) -> bool {
    current.saturating_sub(start).saturating_sub(active) > Duration::from_millis(500)
}

pub struct SessionReader<T> {
    inner: T,
    boot: Option<Duration>,
    start: Instant,
}

impl<T> SessionReader<T> {
    pub fn new(inner: T) -> Self {
        Self {
            inner,
            start: Instant::now(),
            boot: boot_time(),
        }
    }
}

impl<T: Read + AsRawFd> Read for SessionReader<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let mut fd = PollFd {
            fd: self.inner.as_raw_fd(),
            events: 1,
            revents: 0,
        };
        loop {
            // SAFETY: un único pollfd válido y ningún otro lector para este descriptor.
            let ready = unsafe { poll(&mut fd, 1, 1000) };
            if ready < 0 {
                return Err(io::Error::last_os_error());
            }
            if let (Some(start), Some(now)) = (self.boot, boot_time())
                && resumed(start, now, self.start.elapsed())
            {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionReset,
                    tr(
                        "Reanudación detectada. Renovando la conexión",
                        "Resume detected. Renewing the connection",
                    ),
                ));
            }
            if ready > 0 {
                return self.inner.read(buf);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_idle_from_suspend() {
        let d = Duration::from_secs;
        assert!(!resumed(d(90), d(420), d(330)));
        assert!(resumed(d(90), d(420), d(10)));
        assert!(!resumed(d(90), d(420), d(10 + 320)));
    }
    #[test]
    fn stale_reader_reconnects_before_consuming_input() {
        let file = std::fs::File::open("/dev/zero").unwrap();
        let mut reader = SessionReader::new(file);
        assert_eq!(reader.read(&mut [0]).unwrap(), 1);
        reader.boot = Some(boot_time().unwrap() - Duration::from_secs(2));
        assert_eq!(
            reader.read(&mut [0]).unwrap_err().kind(),
            io::ErrorKind::ConnectionReset
        );
    }
}
