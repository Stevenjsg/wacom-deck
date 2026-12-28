//! Resumen para el diario al perder la conexión Bluetooth. Permite distinguir el
//! apagado por inactividad de un corte durante el uso (INC-023).
use std::time::{Duration, Instant};
use wacom_deck_core::hid::{Battery, PadReport};
use wacom_deck_core::{lang::tr, say};

pub struct Activity {
    start: Instant,
    report: Option<Instant>,
    pen: Option<Instant>,
    pad: Option<Instant>,
    battery: Option<Battery>,
}

impl Activity {
    pub fn new(now: Instant) -> Self {
        Self {
            start: now,
            report: None,
            pen: None,
            pad: None,
            battery: None,
        }
    }

    pub fn record(&mut self, report: &PadReport, now: Instant) {
        self.report = Some(now);
        self.battery = report.battery;
        if report.pen {
            self.pen = Some(now);
        }
        if report.pressed != 0 || report.contacts != 0 || report.center || report.ring.is_some() {
            self.pad = Some(now);
        }
    }

    pub fn summary(&self, now: Instant) -> String {
        let ago = |at: Option<Instant>| {
            at.map_or(tr("sin actividad", "no activity").into(), |at| {
                say!("hace {}", "{} ago", length(now.duration_since(at)))
            })
        };
        say!(
            "Bluetooth interrumpido tras {} · Último informe {} · Lápiz {} · Pad {} · Batería {}",
            "Bluetooth interrupted after {} · Last report {} · Pen {} · Pad {} · Battery {}",
            length(now.duration_since(self.start)),
            ago(self.report),
            ago(self.pen),
            ago(self.pad),
            self.battery
                .map_or(tr("sin datos", "no data").into(), |b| format!(
                    "{} %",
                    b.percent
                ))
        )
    }
}

fn length(time: Duration) -> String {
    let seconds = time.as_secs();
    if seconds < 60 {
        format!("{seconds} s")
    } else {
        format!("{} min {} s", seconds / 60, seconds % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_pen_and_pad_inactivity() {
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        let mut activity = Activity::new(start);
        assert_eq!(
            activity.summary(at(5)),
            tr(
                "Bluetooth interrumpido tras 5 s · Último informe sin actividad · Lápiz sin actividad · Pad sin actividad · Batería sin datos",
                "Bluetooth interrupted after 5 s · Last report no activity · Pen no activity · Pad no activity · Battery no data"
            )
        );
        let mut report = PadReport {
            pen: true,
            battery: Some(Battery {
                percent: 73,
                charging: false,
            }),
            ..Default::default()
        };
        activity.record(&report, at(10));
        report.pen = false;
        report.ring = Some(0);
        activity.record(&report, at(900));
        report.ring = None;
        activity.record(&report, at(901));
        assert_eq!(
            activity.summary(at(910)),
            tr(
                "Bluetooth interrumpido tras 15 min 10 s · Último informe hace 9 s · Lápiz hace 15 min 0 s · Pad hace 10 s · Batería 73 %",
                "Bluetooth interrupted after 15 min 10 s · Last report 9 s ago · Pen 15 min 0 s ago · Pad 10 s ago · Battery 73 %"
            )
        );
    }
}
