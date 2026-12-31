// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! A test that runs alone: in a process of its own, with a folder of its own for its MXL (Media eXchange Layer) rings, its
//! log and its settings. The folder is removed when the test ends, also when it fails.
//!
//! Why: the registered flows, the state of this module and the folder of the rings are one for each process, and the
//! flows have the names of a running Audio Tap. Two test programs that take WBS_SHM_BASE from the shell write into one
//! folder: each one holds the flows of the other.

use std::path::PathBuf;
use std::process::Command;

/// Names the folder in the process that `alone` starts.
const OWN_FOLDER: &str = "WBS_FADERS_TEST_FOLDER";

/// A folder that goes away with the test.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs the test `name` of the module `module` (`module_path!()`) again, alone, with `settings` in its environment. Gives
/// true in the first process, where the test is then done, and false in the new one, which does the work.
///
/// The first line of a test: `if alone(module_path!(), "the_name", &[]) { return; }`
pub(crate) fn alone(module: &str, name: &str, settings: &[(&str, &str)]) -> bool {
    if let Some(folder) = std::env::var_os(OWN_FOLDER) {
        let rings = wbs_mxl::engine().shared_memory_base_folder();
        assert!(std::path::Path::new(&rings).starts_with(folder), "the rings of {name} are in {rings}");
        return false;
    }
    let folder = Folder(std::env::temp_dir().join(format!("wbs-faders-{name}-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&folder.0);
    std::fs::create_dir_all(&folder.0).expect("a folder for the test");
    let (_, module) = module.split_once("::").expect("a module of this crate");
    let output = Command::new(std::env::current_exe().expect("this test program"))
        .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
        .env(OWN_FOLDER, &folder.0)
        .env("WBS_SHM_BASE", folder.0.join("mxl"))
        .env("WBS_LOG_FILE", folder.0.join("tap.log"))
        .env("WBS_CONFIG", folder.0.join("tap.json"))
        .env("TMPDIR", &folder.0)
        .envs(settings.iter().copied())
        .output()
        .expect("the process runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && text.contains("1 passed"), "{text}");
    true
}
