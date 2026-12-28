//! Una sola prueba, porque cambia el entorno de todo el proceso.
use std::{env, fs};
use wacom_deck_core::model::{Device, MODELS};

#[test]
fn unverified_devices_need_their_own_marker() {
    let root = env::temp_dir().join(format!("wacom-deck-allowed-{}", std::process::id()));
    let config = root.join("wacom-deck");
    fs::create_dir_all(&config).unwrap();
    // SAFETY: ningún otro hilo de este proceso consulta el entorno.
    let set = |key: &str, value: &str| unsafe { env::set_var(key, value) };
    set("XDG_CONFIG_HOME", root.to_str().unwrap());
    set("WACOM_DECK_TRANSPORT", "usb");
    set("WACOM_DECK_MODEL", "pth-660");

    let devices: Vec<_> = MODELS
        .iter()
        .flat_map(|m| {
            m.usb
                .iter()
                .map(|id| ("0003", *id))
                .chain(m.bt.map(|id| ("0005", id)))
        })
        .map(|(bus, id)| Device::identify(bus, id).unwrap())
        .collect();
    assert!(devices.iter().any(|d| d.bluetooth) && devices.len() > 5);
    let allowed = || -> Vec<_> {
        let mut found: Vec<_> = devices.iter().filter(|d| d.allowed()).collect();
        found.dedup();
        found
            .iter()
            .map(|d| format!("{}-{}", d.model.code, d.bus()))
            .collect()
    };

    // Solo la PTH-660 por USB se ha comprobado. Nada más emite de fábrica.
    assert_eq!(allowed(), ["PTH-660-usb"]);
    // Una carpeta no vale como permiso, ni tampoco un nombre parecido.
    fs::create_dir(config.join("enable-PTH-460-usb")).unwrap();
    fs::write(config.join("enable-PTH-860"), "").unwrap();
    assert_eq!(allowed(), ["PTH-660-usb"]);
    // Cada permiso abre un solo modelo y una sola conexión.
    fs::write(config.join("enable-PTH-660-bluetooth"), "").unwrap();
    assert_eq!(allowed(), ["PTH-660-usb", "PTH-660-bluetooth"]);
    fs::remove_file(config.join("enable-PTH-660-bluetooth")).unwrap();
    fs::write(config.join("enable-PTH-860-usb"), "").unwrap();
    assert_eq!(allowed(), ["PTH-660-usb", "PTH-860-usb"]);
    fs::remove_dir_all(&root).unwrap();

    // La selección manual exige que coincidan el modelo y la conexión.
    let selected = || devices.iter().filter(|d| d.selected()).count();
    assert_eq!(selected(), 1);
    set("WACOM_DECK_TRANSPORT", "bluetooth");
    assert_eq!(selected(), 1);
    set("WACOM_DECK_TRANSPORT", "ninguno");
    assert_eq!(selected(), 0);
}
