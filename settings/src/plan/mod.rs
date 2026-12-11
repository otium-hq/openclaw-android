//! The whole security boundary: argv in, the exact `cmd` invocations out, or a refusal.

/// Program every step runs; absolute, so no PATH lookup.
pub const CMD: &str = "/system/bin/cmd";

/// Maps `[name, value]` to the argument lists for `CMD`, run in order. Anything else is refused.
pub fn plan(args: &[String]) -> Result<Vec<Vec<String>>, String> {
    let [name, value] = args else {
        return Err("usage: otium-settings <name> <value>".into());
    };
    let steps: Vec<Vec<String>> = match name.as_str() {
        "wifi" => vec![words(&[
            "wifi",
            "set-wifi-enabled",
            toggle(value, "enabled", "disabled")?,
        ])],
        "bluetooth" => vec![words(&[
            "bluetooth_manager",
            toggle(value, "enable", "disable")?,
        ])],
        "dnd" => vec![words(&[
            "notification",
            "set_dnd",
            toggle(value, "on", "off")?,
        ])],
        "airplane" => vec![words(&[
            "connectivity",
            "airplane-mode",
            toggle(value, "enable", "disable")?,
        ])],
        // Reason: adaptive brightness would override a manual level, so it goes off first
        "brightness" => vec![
            put("screen_brightness_mode", "0"),
            put("screen_brightness", &number(value, 3, 0, 255)?.to_string()),
        ],
        "screen_timeout" => vec![put(
            "screen_off_timeout",
            &(number(value, 4, 15, 1800)? * 1000).to_string(),
        )],
        "font_scale" => vec![put("font_scale", scale(value)?)],
        _ => return Err(format!("unknown setting {name:?}")),
    };
    Ok(steps)
}

fn words(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| p.to_string()).collect()
}

fn put(key: &str, value: &str) -> Vec<String> {
    words(&["settings", "put", "system", key, value])
}

fn toggle<'a>(value: &str, on: &'a str, off: &'a str) -> Result<&'a str, String> {
    match value {
        "on" => Ok(on),
        "off" => Ok(off),
        _ => Err(format!("expected on or off, got {value:?}")),
    }
}

/// Plain ASCII digits only (no sign, spaces, hex or exponent), at most `max_digits`, within `min..=max`.
fn number(value: &str, max_digits: usize, min: u32, max: u32) -> Result<u32, String> {
    let digits_only =
        !value.is_empty() && value.len() <= max_digits && value.bytes().all(|b| b.is_ascii_digit());
    let n = if digits_only {
        value.parse::<u32>().ok()
    } else {
        None
    };
    n.filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("expected a whole number {min}-{max}, got {value:?}"))
}

/// `d`, `d.d` or `d.dd` within 0.85-2.0; returned as given, so nothing is reformatted.
fn scale(value: &str) -> Result<&str, String> {
    let refuse = || format!("expected a font scale 0.85-2.0, got {value:?}");
    let (whole, frac) = value.split_once('.').unwrap_or((value, "0"));
    let shape_ok = whole.len() == 1
        && (1..=2).contains(&frac.len())
        && whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit());
    if !shape_ok {
        return Err(refuse());
    }
    // Reason: whole hundredths, so no float parsing decides the bounds
    let hundredths = whole.parse::<u32>().unwrap() * 100
        + frac.parse::<u32>().unwrap() * if frac.len() == 1 { 10 } else { 1 };
    if (85..=200).contains(&hundredths) {
        Ok(value)
    } else {
        Err(refuse())
    }
}

#[cfg(test)]
mod tests;
