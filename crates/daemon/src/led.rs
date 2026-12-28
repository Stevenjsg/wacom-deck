//! El selector del controlador es opcional. Las escrituras USB no deben bloquear el teclado.
use std::{
    fs::OpenOptions,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};
use wacom_deck_core::usb;
use wacom_deck_core::warn;

pub struct Sync {
    last: Option<u8>,
    tx: mpsc::Sender<Option<u8>>,
}

impl Sync {
    pub fn open(pad: &Path) -> Option<Self> {
        Self::start(usb::led_selector(pad).ok()?)
    }

    fn start(path: PathBuf) -> Option<Self> {
        if let Err(e) = OpenOptions::new().write(true).open(&path) {
            warn!(
                "LED en modo de lectura ({e}). El indicador en pantalla sigue activo.",
                "LED is read only ({e}). The on-screen indicator still works."
            );
            return None;
        }
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            while let Ok(target) = rx.recv() {
                // Si hay varios cambios pendientes solo interesa el último.
                let Some(mode) = rx.try_iter().last().unwrap_or(target) else {
                    continue;
                };
                if let Err(e) = select(&path, mode) {
                    warn!(
                        "No se pudo sincronizar el LED: {e}. Se reintentará al reconectar.",
                        "Could not sync the LED: {e}. It will be retried on reconnection."
                    );
                    break;
                }
            }
        });
        Some(Self { last: None, tx })
    }

    pub fn update(&mut self, mode: Option<u8>) {
        if mode != self.last {
            self.last = mode;
            let _ = self.tx.send(mode);
        }
    }
}

fn select(path: &Path, mode: u8) -> io::Result<()> {
    if !(1..=4).contains(&mode) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if usb::selected_led(path)? != mode {
        // El selector sysfs usa 0..3. No modificar luminosidad ni disparadores.
        let mut file = OpenOptions::new().write(true).open(path)?;
        file.write_all(&[b'0' + mode - 1, b'\n'])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn selector_uses_zero_based_values_and_rejects_bad_data() {
        let path = std::env::temp_dir().join(format!("wacom-deck-led-{}", std::process::id()));
        let mut file = fs::File::create_new(&path).unwrap();
        file.write_all(b"0\n").unwrap();
        for mode in [1, 2, 3, 4, 1] {
            select(&path, mode).unwrap();
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                format!("{}\n", mode - 1)
            );
        }
        assert!(select(&path, 0).is_err());
        assert!(select(&path, 5).is_err());
        fs::write(&path, "4\n").unwrap();
        assert!(select(&path, 2).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "4\n");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn mode_changes_reach_the_selector() {
        let path = std::env::temp_dir().join(format!("wacom-deck-sync-{}", std::process::id()));
        fs::write(&path, "0\n").unwrap();
        let mut sync = Sync::start(path.clone()).unwrap();
        let wait = |text: &str| {
            let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while fs::read_to_string(&path).unwrap() != text {
                assert!(std::time::Instant::now() < end, "no llegó {text:?}");
                thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        sync.update(Some(3));
        wait("2\n");
        // Sin modo activo no se escribe, y repetir el mismo no compite con el LED.
        sync.update(None);
        sync.update(Some(2));
        wait("1\n");
        fs::write(&path, "3\n").unwrap();
        sync.update(Some(2));
        thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(fs::read_to_string(&path).unwrap(), "3\n");
        fs::remove_file(&path).unwrap();
        assert!(Sync::start(path).is_none());
    }
}
