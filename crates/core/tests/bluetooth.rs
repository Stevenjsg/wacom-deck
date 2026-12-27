use wacom_deck_core::{
    hid::{Battery, PadReport},
    model::Device,
    pads,
    pen::PenReport,
    usb,
};

#[test]
fn separate_bus_and_product_even_when_vendor_matches() {
    for (product, code) in [("0360", "PTH-660"), ("0361", "PTH-860")] {
        let inventory = format!(
            "I: Bus=0005 Vendor=056a Product={product}\nN: Name=\"Wacom Intuos Pro Pad\"\nH: Handlers=event7"
        );
        let device = pads(&inventory).next().unwrap().device;
        assert_eq!(device.model.code, code);
        assert!(device.bluetooth && !device.verified());
        assert!(Device::identify("0003", product).is_none());
    }
    assert!(Device::identify("0005", "0357").is_none());
}

#[test]
fn bt_pad_reports_keep_contacts_separate_from_presses() {
    let device = Device::identify("0005", "0360").unwrap();
    let mut packet = [0u8; 286];
    packet[281] = 0x40;
    packet[282] = 0x81;
    packet[283] = 0x05;
    packet[284] = 0xff; // Porcentaje fuera de rango. No interviene en las teclas.
    for id in [0x80, 0x81] {
        packet[0] = id;
        for wheel in [0, 0x80, 0xc7] {
            packet[285] = wheel;
            let expected = PadReport::decode(&[0x11, 0x81, 0x05, 1, wheel, 0, 0, 0, 0]).unwrap();
            assert_eq!(
                usb::next_report(&mut &packet[..], device).unwrap(),
                expected
            );
        }
    }
    assert!(PadReport::bluetooth(&packet[..285]).is_none());
    assert!(usb::next_report(&mut &packet[..], Device::default()).is_err());
    packet[285] = 0xc8;
    assert!(PadReport::bluetooth(&packet).is_none());
    packet[285] = 0;
    packet[0] = 0x11;
    assert!(PadReport::bluetooth(&packet).is_none());
}

#[test]
fn bt_battery_and_pen_presence_do_not_alter_the_pad() {
    let mut packet = [0u8; 361];
    packet[0] = 0x80;
    let battery = |percent, charging| Some(Battery { percent, charging });
    for (byte, expected) in [
        (0, battery(0, false)),
        (100, battery(100, false)),
        (0x80 | 42, battery(42, true)),
        (101, None),
        (0xff, None),
    ] {
        packet[284] = byte;
        let report = PadReport::bluetooth(&packet).unwrap();
        assert_eq!(
            report,
            PadReport {
                battery: expected,
                ..Default::default()
            }
        );
    }
    // La última de las siete muestras. Sin el bit de validez no cuenta.
    packet[85] = 0x40;
    assert!(!PadReport::bluetooth(&packet).unwrap().pen);
    packet[85] = 0xc0;
    assert!(PadReport::bluetooth(&packet).unwrap().pen);
    let usb = PadReport::decode(&[0x11, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
    assert!(usb.battery.is_none() && !usb.pen);
}

#[test]
fn pen_uses_last_valid_sample_and_handles_departure() {
    let device = Device::identify("0005", "0361").unwrap();
    let mut packet = [0u8; 300];
    packet[0] = 0x80;
    assert!(PenReport::decode_for(&packet, device).is_none());
    packet[1] = 0xe1;
    packet[85..99].copy_from_slice(&[0xfa, 0x50, 0xc3, 42, 0, 0xff, 31, 255, 1, 0, 0, 0, 0, 9]);
    let sample = PenReport::decode_for(&packet, device).unwrap();
    assert!(sample.eraser && sample.contact && sample.in_range);
    assert_eq!(
        (
            sample.x,
            sample.y,
            sample.button,
            sample.pressure,
            sample.tilt_x,
            sample.distance
        ),
        (50000, 42, 1, 8191, -1, 9)
    );
    assert!(PenReport::decode_for(&packet, Device::identify("0005", "0360").unwrap()).is_none());
    packet[85] = 0x80;
    assert_eq!(
        PenReport::decode_for(&packet, device),
        Some(PenReport::default())
    );
    assert!(PenReport::decode_for(&packet[..98], device).is_none());
}
