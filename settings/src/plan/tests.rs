use super::plan;
use super::Step;

fn run(args: &[&str]) -> Result<Vec<Step>, String> {
    plan(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

fn steps(args: &[&str]) -> Vec<String> {
    // Reason: one string per step keeps the expected values readable
    run(args)
        .unwrap()
        .iter()
        .map(|s| s.args.join(" "))
        .collect()
}

fn planned(args: &[&str]) -> Vec<(String, bool)> {
    run(args)
        .unwrap()
        .into_iter()
        .map(|s| (s.args.join(" "), s.show))
        .collect()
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

#[test]
fn get_prints_the_setting() {
    assert_eq!(
        planned(&["get", "system", "screen_brightness"]),
        [("settings get system screen_brightness".to_string(), true)]
    );
    assert_eq!(
        planned(&["get", "secure", "some.key-1"]),
        [("settings get secure some.key-1".to_string(), true)]
    );
}

#[test]
fn set_writes_then_prints_the_readback() {
    assert_eq!(
        planned(&["set", "secure", "some_key", "a value"]),
        [
            ("settings put secure some_key a value".to_string(), false),
            ("settings get secure some_key".to_string(), true)
        ]
    );
}

#[test]
fn set_keeps_a_shell_shaped_value_as_one_argument() {
    let p = run(&["set", "global", "k", "x;reboot && id"]).unwrap();
    assert_eq!(
        p[0].args,
        [
            "settings".to_string(),
            "put".to_string(),
            "global".to_string(),
            "k".to_string(),
            "x;reboot && id".to_string(),
        ]
    );
    assert!(!p[0].show);
}

#[test]
fn delete_and_list() {
    assert_eq!(
        planned(&["delete", "global", "k"]),
        [("settings delete global k".to_string(), false)]
    );
    assert_eq!(
        planned(&["list", "secure"]),
        [("settings list secure".to_string(), true)]
    );
}

#[test]
fn cmd_passes_arguments_through_verbatim() {
    assert_eq!(
        planned(&["cmd", "statusbar", "expand-notifications"]),
        [("statusbar expand-notifications".to_string(), true)]
    );
}

#[test]
fn refuses_bad_namespaces_keys_and_usage() {
    for ns in ["System", "vendor", "settings", "", " system"] {
        assert!(run(&["get", ns, "k"]).is_err(), "{ns:?}");
        assert!(run(&["set", ns, "k", "v"]).is_err(), "{ns:?}");
        assert!(run(&["delete", ns, "k"]).is_err(), "{ns:?}");
        assert!(run(&["list", ns]).is_err(), "{ns:?}");
    }
    for key in ["", "-k", "a b", "a;b", "a/b", "k\0", "k\n"] {
        assert!(run(&["get", "system", key]).is_err(), "{key:?}");
        assert!(run(&["set", "system", key, "v"]).is_err(), "{key:?}");
        assert!(run(&["delete", "system", key]).is_err(), "{key:?}");
    }
    assert!(run(&["get", "system"]).is_err());
    assert!(run(&["set", "system", "k"]).is_err());
    assert!(run(&["list"]).is_err());
    assert!(run(&["cmd"]).is_err());
}
