//! The keyboard lighting at the login screen.
//!
//! NIRUX installs a copy of its core as `/usr/local/libexec/nirux-core`;
//! `nirux-core keyboard greeter` darkens every QMK/VIA keyboard (Keychron and
//! others) after `keyboard_idle_off_minutes` without a key press or mouse
//! movement (5 when the theme file does not say), and at once while the
//! display is off, and lights it again on the first input. It reads the
//! input from the X server itself, so the greeter only starts it and stops
//! it. It is a process of its own: a keyboard that hangs or goes away can
//! never stop the login screen, and without NIRUX (no helper) nothing
//! happens at all.
//!
//! It ends with the greeter: dropped [`Helper`] sends SIGTERM and waits a
//! moment, so every keyboard is lit again before the session starts and the
//! session's own watcher takes over. The helper also ends by itself when the
//! greeter dies or the X display closes.

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Where NIRUX installs the helper.
pub const HELPER: &str = "/usr/local/libexec/nirux-core";

/// The running helper; dropping it stops it.
pub struct Helper(Child);

/// The helper's program and arguments. `NIRULOGIN_KEYBOARD_HELPER` names
/// another program (tests), or turns it off when empty or `off`.
pub fn command(env: Option<&str>, minutes: Option<u32>) -> Option<(String, Vec<String>)> {
    let program = match env {
        Some("") | Some("off") => return None,
        Some(path) => path.to_string(),
        None => HELPER.to_string(),
    };
    let mut args = vec!["keyboard".to_string(), "greeter".to_string()];
    if let Some(m) = minutes {
        args.push("--minutes".into());
        args.push(m.to_string());
    }
    Some((program, args))
}

/// Start the helper when it is installed. `Some(0)` minutes: never dark,
/// nothing is started.
pub fn start(minutes: Option<u32>) -> Option<Helper> {
    if minutes == Some(0) {
        return None;
    }
    let env = std::env::var("NIRULOGIN_KEYBOARD_HELPER").ok();
    let (program, args) = command(env.as_deref(), minutes)?;
    if !Path::new(&program).is_file() {
        return None;
    }
    match Command::new(&program)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
    {
        Ok(child) => Some(Helper(child)),
        Err(error) => {
            eprintln!("nirulogin: cannot start the keyboard helper {program}: {error}");
            None
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        if let Ok(Some(_)) = self.0.try_wait() {
            return;
        }
        // SIGTERM: it lights the keyboards again and exits.
        // SAFETY: kill(2) with the pid of our own child.
        unsafe {
            libc::kill(self.0.id() as libc::pid_t, libc::SIGTERM);
        }
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = self.0.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_command() {
        let (program, args) = command(None, None).unwrap();
        assert_eq!(program, "/usr/local/libexec/nirux-core");
        assert_eq!(args, ["keyboard", "greeter"]);
        let (_, args) = command(None, Some(12)).unwrap();
        assert_eq!(args, ["keyboard", "greeter", "--minutes", "12"]);
        assert_eq!(command(Some("/x/core"), None).unwrap().0, "/x/core");
        assert!(command(Some("off"), None).is_none());
        assert!(command(Some(""), None).is_none());
    }

    #[test]
    fn helper_lifecycle() {
        // A stand-in helper that records its arguments and SIGTERM.
        let dir = std::env::temp_dir().join(format!("nirulogin-kb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("helper");
        let log = dir.join("log");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\necho \"$*\" > '{0}'\ntrap 'echo term >> \"{0}\"; exit 0' TERM\nwhile :; do sleep 0.05; done\n",
                log.display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::env::set_var("NIRULOGIN_KEYBOARD_HELPER", &script);
        assert!(start(Some(0)).is_none(), "0 minutes: nothing runs");
        let helper = start(Some(7)).expect("the helper starts");
        let pid = helper.0.id();
        let t = Instant::now();
        while !std::fs::read_to_string(&log)
            .unwrap_or_default()
            .contains('\n')
        {
            assert!(t.elapsed() < Duration::from_secs(5), "the helper ran");
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(helper);
        assert_eq!(
            std::fs::read_to_string(&log).unwrap(),
            "keyboard greeter --minutes 7\nterm\n"
        );
        assert!(!Path::new(&format!("/proc/{pid}")).exists(), "it is gone");
        std::env::set_var("NIRULOGIN_KEYBOARD_HELPER", dir.join("missing"));
        assert!(start(None).is_none(), "no helper installed: nothing");
        std::env::remove_var("NIRULOGIN_KEYBOARD_HELPER");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
