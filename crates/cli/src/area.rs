//! Zona activa que usa Hyprland y proporción respecto a la pantalla.
use wacom_deck_core::{
    area::{Desk, Pair, Placement, Saved, instance, query},
    lang::tr,
    model::{self, Model},
    runtime_dir, say,
    state::quoted,
};

fn read() -> Result<(Desk, Placement), String> {
    let runtime = runtime_dir()?;
    let instance = instance(&runtime).map_err(|e| e.to_string())?;
    let desk = query(&instance)?;
    let original = Saved::load(&runtime, &instance, &desk.current)
        .map_or_else(|| desk.current.clone(), |s| s.original);
    Ok((desk, original))
}

/// Datos para el editor y el panel del lápiz.
pub fn json() -> Result<(), String> {
    let (desk, original) = read()?;
    let place = |p: &Placement| {
        format!(
            r#"{{"output":{},"size":[{},{}],"position":[{},{}]}}"#,
            quoted(&p.output),
            p.size.0,
            p.size.1,
            p.position.0,
            p.position.1
        )
    };
    let monitors: Vec<_> = desk
        .monitors
        .iter()
        .map(|m| {
            format!(
                r#"{{"name":{},"description":{},"focused":{},"position":[{},{}],"size":[{},{}]}}"#,
                quoted(&m.name),
                quoted(&m.description),
                m.focused,
                m.position.0,
                m.position.1,
                m.size.0,
                m.size.1
            )
        })
        .collect();
    let tablet =
        model::detected().map_or("null".into(), |m| format!("[{},{}]", m.mm().0, m.mm().1));
    println!(
        r#"{{"version":1,"tablet":{tablet},"monitors":[{}],"region":[{},{}],"transform":{},"current":{},"original":{}}}"#,
        monitors.join(","),
        desk.region.0,
        desk.region.1,
        desk.transform,
        place(&desk.current),
        place(&original)
    );
    Ok(())
}

pub fn show() -> Result<(), String> {
    let model = model::detected().ok_or(tr(
        "No hay ninguna tableta conectada.",
        "No tablet is connected.",
    ))?;
    let (desk, original) = read()?;
    println!("{}", report(&desk, &original, model));
    Ok(())
}

fn mm((w, h): Pair) -> String {
    format!("{w} × {h} mm")
}

fn report(desk: &Desk, original: &Placement, model: Model) -> String {
    let full = desk.tablet(model);
    let size = desk.current.size;
    let cropped = size.0 > 0.0 && size.1 > 0.0;
    let used = if cropped { size } else { full };
    let mut out = say!(
        "Tableta · {} · {}\nZona activa · {} · {:.0} %\n",
        "Tablet · {} · {}\nActive area · {} · {:.0} %\n",
        model.code,
        mm(full),
        mm(used),
        100.0 * used.0 * used.1 / (full.0 * full.1)
    );
    let Some(screen) = desk.mapped(&desk.current.output) else {
        return out + tr("Sin pantallas", "No screens");
    };
    let name = desk
        .monitor(&desk.current.output)
        .map_or(tr("Todas", "All"), |m| &m.name);
    out += &say!(
        "Pantalla · {} · {} × {}\n",
        "Screen · {} · {} × {}\n",
        name,
        screen.0.round(),
        screen.1.round()
    );
    // Cuánto se ensancha en pantalla un trazo respecto a la tableta.
    let stretch = (screen.0 / screen.1) / (used.0 / used.1);
    let percent = 100.0 * (stretch.max(1.0 / stretch) - 1.0);
    out += &if percent < 0.5 {
        tr("Proporción · Correcta", "Aspect ratio · Correct").to_owned()
    } else {
        say!(
            "Proporción · Los trazos salen un {percent:.0} % más {}",
            "Aspect ratio · Strokes come out {percent:.0}% too {}",
            if stretch > 1.0 {
                tr("anchos", "wide")
            } else {
                tr("altos", "tall")
            }
        )
    };
    out += &say!(
        "\nAjuste · {}",
        "\nSet by · {}",
        if original.same(&desk.current) {
            "Hyprland"
        } else {
            "Wacom Deck"
        }
    );
    out
}
