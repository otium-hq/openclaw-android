//! The whole boundary: argv in, the exact /system/bin/cmd invocations out, or a refusal.
//! Fixed names cover the common settings; get/set/delete/list reach every Android setting,
//! and cmd runs any Android cmd service.

/// Program every step runs; absolute, so no PATH lookup.
pub const CMD: &str = "/system/bin/cmd";

/// One /system/bin/cmd call. "show" prints its stdout (a readback or a query result).
pub struct Step {
    pub args: Vec<String>,
    pub show: bool,
}

impl Step {
    fn quiet(args: Vec<String>) -> Self {
        Self { args, show: false }
    }

    fn out(args: Vec<String>) -> Self {
        Self { args, show: true }
    }
}

/// Maps argv to the argument lists for CMD, run in order. Anything else is refused.
pub fn plan(args: &[String]) -> Result<Vec<Step>, String> {
    match args.first().map(String::as_str) {
        Some("get") => get(&args[1..]),
        Some("set") => set(&args[1..]),
        Some("delete") => delete(&args[1..]),
        Some("list") => list(&args[1..]),
        Some("cmd") => cmd(&args[1..]),
        _ => fixed(args),
    }
}

fn get(rest: &[String]) -> Result<Vec<Step>, String> {
    let [namespace, key] = rest else {
        return Err("usage: otium-settings get <system|secure|global> <key>".into());
    };
    Ok(vec![Step::out(words(&[
        "settings",
        "get",
        setting_namespace(namespace)?,
        setting_key(key)?,
    ]))])
}

fn set(rest: &[String]) -> Result<Vec<Step>, String> {
    let [namespace, key_name, value] = rest else {
        return Err("usage: otium-settings set <system|secure|global> <key> <value>".into());
    };
    let ns = setting_namespace(namespace)?;
    let key = setting_key(key_name)?;
    let mut put = words(&["settings", "put", ns, key]);
    put.push(value.clone());
    Ok(vec![
        Step::quiet(put),
        // Reason: the readback is what the agent reports, not the value it asked for
        Step::out(words(&["settings", "get", ns, key])),
    ])
}

fn delete(rest: &[String]) -> Result<Vec<Step>, String> {
    let [namespace, key] = rest else {
        return Err("usage: otium-settings delete <system|secure|global> <key>".into());
    };
    Ok(vec![Step::quiet(words(&[
        "settings",
        "delete",
        setting_namespace(namespace)?,
        setting_key(key)?,
    ]))])
}

fn list(rest: &[String]) -> Result<Vec<Step>, String> {
    let [namespace] = rest else {
        return Err("usage: otium-settings list <system|secure|global>".into());
    };
    Ok(vec![Step::out(words(&[
        "settings",
        "list",
        setting_namespace(namespace)?,
    ]))])
}

fn cmd(rest: &[String]) -> Result<Vec<Step>, String> {
    if rest.is_empty() {
        return Err("usage: otium-settings cmd <cmd-args...>".into());
    }
    Ok(vec![Step::out(rest.to_vec())])
}

fn fixed(args: &[String]) -> Result<Vec<Step>, String> {
    let [name, value] = args else {
        return Err(
            "usage: otium-settings <name> <value> | get|set|delete|list ... | cmd <args...>".into(),
        );
    };
    let steps = match name.as_str() {
        "wifi" => vec![quiet(&[
            "wifi",
            "set-wifi-enabled",
            toggle(value, "enabled", "disabled")?,
        ])],
        "bluetooth" => vec![quiet(&[
            "bluetooth_manager",
            toggle(value, "enable", "disable")?,
        ])],
        "dnd" => vec![quiet(&[
            "notification",
            "set_dnd",
            toggle(value, "on", "off")?,
        ])],
        "airplane" => vec![quiet(&[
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

fn quiet(parts: &[&str]) -> Step {
    Step::quiet(words(parts))
}

fn put(key: &str, value: &str) -> Step {
    Step::quiet(words(&["settings", "put", "system", key, value]))
}

fn setting_namespace(value: &str) -> Result<&str, String> {
    match value {
        "system" | "secure" | "global" => Ok(value),
        _ => Err(format!(
            "expected setting namespace system, secure or global, got {value:?}"
        )),
    }
}

fn setting_key(value: &str) -> Result<&str, String> {
    let ok = !value.is_empty()
        && value.len() <= 128
        && !value.starts_with('-')
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'));
    if ok {
        Ok(value)
    } else {
        Err(format!("invalid setting key {value:?}"))
    }
}

fn toggle<'a>(value: &str, on: &'a str, off: &'a str) -> Result<&'a str, String> {
    match value {
        "on" => Ok(on),
        "off" => Ok(off),
        _ => Err(format!("expected on or off, got {value:?}")),
    }
}

/// Plain ASCII digits only (no sign, spaces, hex or exponent), at most max_digits, within min..=max.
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

/// d, d.d or d.dd within 0.85-2.0; returned as given, so nothing is reformatted.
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
