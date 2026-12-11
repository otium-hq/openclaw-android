use super::plan;

fn run(args: &[&str]) -> Result<Vec<Vec<String>>, String> {
    plan(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

fn steps(args: &[&str]) -> Vec<String> {
    // Reason: one string per step keeps the expected values readable
    run(args).unwrap().iter().map(|s| s.join(" ")).collect()
}

#[test]
fn wifi() {
    assert_eq!(steps(&["wifi", "on"]), ["wifi set-wifi-enabled enabled"]);
    assert_eq!(steps(&["wifi", "off"]), ["wifi set-wifi-enabled disabled"]);
}

#[test]
fn bluetooth() {
    assert_eq!(steps(&["bluetooth", "on"]), ["bluetooth_manager enable"]);
    assert_eq!(steps(&["bluetooth", "off"]), ["bluetooth_manager disable"]);
}

#[test]
fn dnd() {
    assert_eq!(steps(&["dnd", "on"]), ["notification set_dnd on"]);
    assert_eq!(steps(&["dnd", "off"]), ["notification set_dnd off"]);
}

#[test]
fn airplane() {
    assert_eq!(
        steps(&["airplane", "on"]),
        ["connectivity airplane-mode enable"]
    );
    assert_eq!(
        steps(&["airplane", "off"]),
        ["connectivity airplane-mode disable"]
    );
}

#[test]
fn brightness_switches_adaptive_off_then_sets_the_level() {
    assert_eq!(
        steps(&["brightness", "80"]),
        [
            "settings put system screen_brightness_mode 0",
            "settings put system screen_brightness 80"
        ]
    );
    assert_eq!(
        steps(&["brightness", "0"])[1],
        "settings put system screen_brightness 0"
    );
    assert_eq!(
        steps(&["brightness", "255"])[1],
        "settings put system screen_brightness 255"
    );
}

#[test]
fn screen_timeout_takes_seconds() {
    assert_eq!(
        steps(&["screen_timeout", "15"]),
        ["settings put system screen_off_timeout 15000"]
    );
    assert_eq!(
        steps(&["screen_timeout", "1800"]),
        ["settings put system screen_off_timeout 1800000"]
    );
}

#[test]
fn font_scale() {
    assert_eq!(
        steps(&["font_scale", "1.15"]),
        ["settings put system font_scale 1.15"]
    );
    assert_eq!(
        steps(&["font_scale", "0.85"]),
        ["settings put system font_scale 0.85"]
    );
    assert_eq!(
        steps(&["font_scale", "2.0"]),
        ["settings put system font_scale 2.0"]
    );
    assert_eq!(
        steps(&["font_scale", "1"]),
        ["settings put system font_scale 1"]
    );
}

#[test]
fn refuses_settings_outside_the_table() {
    for name in [
        "proxy",
        "http_proxy",
        "private_dns",
        "private_dns_mode",
        "adb_enabled",
        "lock_screen",
        "lockscreen",
        "WIFI",
        "Wifi",
        " wifi",
        "wifi ",
        "",
    ] {
        assert!(run(&[name, "on"]).is_err(), "{name:?}");
    }
}

#[test]
fn refuses_wrong_argument_counts() {
    assert!(run(&[]).is_err());
    assert!(run(&["wifi"]).is_err());
    assert!(run(&["wifi", "on", "extra"]).is_err());
    assert!(run(&["brightness", "80", "80"]).is_err());
}

#[test]
fn refuses_values_outside_each_toggle() {
    for value in ["ON", "On", "1", "true", "enabled", "yes", ""] {
        assert!(run(&["wifi", value]).is_err(), "{value:?}");
    }
    for value in [
        "256", "-1", "+5", "1000", "0x10", "8e1", "80.0", " 80", "80 ", "", "٨٠", "１",
    ] {
        assert!(run(&["brightness", value]).is_err(), "{value:?}");
    }
    for value in ["14", "1801", "0", "60s", "-60", "00000000000000000060"] {
        assert!(run(&["screen_timeout", value]).is_err(), "{value:?}");
    }
    for value in [
        "0.84", "2.01", "2.1", "3", "0", "1.", ".9", "1.155", "1,15", "-1.0", "1e0", "NaN", "inf",
    ] {
        assert!(run(&["font_scale", value]).is_err(), "{value:?}");
    }
}

#[test]
fn refuses_injection_shaped_and_path_values() {
    for value in [
        "on;reboot",
        "on && reboot",
        "on|sh",
        "$(reboot)",
        "`reboot`",
        "on\nreboot",
        "on\0",
        "/etc/passwd",
        "../on",
        "~/on",
    ] {
        assert!(run(&["wifi", value]).is_err(), "{value:?}");
        assert!(run(&["brightness", value]).is_err(), "{value:?}");
    }
    assert!(run(&["/system/bin/sh", "on"]).is_err());
}
