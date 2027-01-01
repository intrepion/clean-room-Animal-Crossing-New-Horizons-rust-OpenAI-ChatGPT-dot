use std::io::Write;
use std::process::{Command, Stdio};
#[test]
fn actual_native_entrypoint_returns_snapshot_and_rejects_invalid_input() {
    for input in ["seed 42\nstep 100 0 1 10\n", "bad"] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_driftwillow-replay"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        match driftwillow_replay::replay(input) {
            Ok(expected) => {
                assert!(result.status.success());
                assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), expected);
                assert!(result.stderr.is_empty());
            }
            Err(_) => {
                assert_eq!(result.status.code(), Some(2));
                assert!(result.stdout.is_empty());
                assert!(
                    String::from_utf8(result.stderr)
                        .unwrap()
                        .contains("Replay rejected")
                );
            }
        }
    }
}
