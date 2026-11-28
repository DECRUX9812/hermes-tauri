//! The Windows bundled-payload entry point: no POSIX launcher, just the venv
//! Python plus the same hermes_plus module invocation.

#![cfg(windows)]

use std::fs;

use hermes_shell_config::{resolve_with_bundled, Bundled, Inputs, Resolved, Source};

#[test]
fn windows_payload_enters_the_venv_python_directly() {
    let payload_root = tempfile::tempdir().expect("payload tempdir");
    let data = tempfile::tempdir().expect("data tempdir");
    let config_dir = tempfile::tempdir().expect("config tempdir");

    let payload = payload_root.path().join("hermes-payload");
    let scripts = payload.join("venv").join("Scripts");
    fs::create_dir_all(&scripts).expect("create venv Scripts");
    fs::write(scripts.join("python.exe"), b"python").expect("write python.exe");
    fs::write(scripts.join("hermes.exe"), b"hermes").expect("write hermes.exe");
    fs::create_dir_all(payload.join("ui_dist")).expect("create ui_dist");

    let bundled = Bundled {
        payload_dir: payload_root.path().to_path_buf(),
        data_dir: data.path().to_path_buf(),
    };
    let inputs = Inputs::empty(config_dir.path().to_path_buf());
    let Resolved::Configured { config, source } =
        resolve_with_bundled(&inputs, Some(&bundled)).expect("resolve")
    else {
        panic!("the Windows payload was not picked");
    };

    assert_eq!(source, Source::Bundled);
    let python = scripts.join("python.exe").to_string_lossy().into_owned();
    assert_eq!(
        &config.command[..6],
        [
            python.as_str(),
            "-m",
            "hermes_plus.cli",
            "serve",
            "--host",
            "127.0.0.1",
        ]
    );
    assert_eq!(config.command[6], "--port");
    let port: u16 = config.command[7].parse().expect("numeric port");
    assert!(port > 0, "port {port} would be rejected by hermes_plus");

    let env = |key: &str| {
        config
            .env
            .iter()
            .find(|(existing, _)| existing == key)
            .map(|(_, value)| value.as_str())
            .expect("bundled env entry")
    };
    assert_eq!(
        env("HERMES_PLUS_HERMES_BIN"),
        scripts.join("hermes.exe").to_string_lossy().into_owned()
    );
    assert_eq!(
        env("HERMES_PLUS_UI_DIR"),
        payload.join("ui_dist").to_string_lossy().into_owned()
    );
    assert_eq!(
        env("HERMES_HOME"),
        data.path().join("hermes").to_string_lossy().into_owned()
    );
    assert_eq!(
        env("HERMES_RUNTIME_DIR"),
        data.path().join("runtime").to_string_lossy().into_owned()
    );
}
