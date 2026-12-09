use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

struct Fixture {
    _tmp: TempDir,
    home: PathBuf,
    repo: PathBuf,
    private: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn new(modules: bool) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let repo = tmp.path().join("code");
        let private = tmp.path().join("private");
        let bin = tmp.path().join("bin");
        for path in [&home, &repo, &private, &bin, &private.join("openspec")] {
            fs::create_dir_all(path).unwrap();
        }
        if modules {
            for name in ["frontend", "backend"] {
                fs::create_dir_all(repo.join(name)).unwrap();
            }
        }
        fs::write(private.join("AGENTS.md"), "Private shared rules\n").unwrap();
        fs::write(private.join("CLAUDE.md"), "@AGENTS.md\n").unwrap();
        assert!(Command::new("git")
            .args(["init", "-q"])
            .arg(&repo)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args([
                "remote",
                "add",
                "origin",
                "https://github.com/acme/demo.git"
            ])
            .status()
            .unwrap()
            .success());
        let f = Self {
            _tmp: tmp,
            home,
            repo,
            private,
            bin,
        };
        f.write_manifest(&format!("kind: project\napiVersion: devforge@v0.0.1\nid: example\nname: Example Project\nagents: [codex, claude-code]\nmarketplaces: []\nproject:\n  repository: acme/demo#main\n  environmentVariables:\n    - key: PROJECT_FLAG\n      value: 1\n  specification:\n    path: openspec\n    type: openspec\n    version: 1.15.0\n  modules:{}\n", if modules { "\n    - path: frontend\n      environmentVariables:\n        - key: MODULE_FLAG\n          value: frontend\n      plugins: []\n    - path: backend\n      plugins: []" } else { " []" }));
        f
    }
    fn write_manifest(&self, text: &str) {
        fs::write(self.private.join("project.yaml"), text).unwrap();
    }
    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        let paths = std::env::join_paths(std::iter::once(self.bin.clone()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .unwrap();
        Command::new(env!("CARGO_BIN_EXE_agentctl"))
            .args(args)
            .current_dir(cwd)
            .env("AGENTCTL_USER_HOME", &self.home)
            .env("PATH", paths)
            .output()
            .unwrap()
    }
    fn json(&self, cwd: &Path, args: &[&str]) -> Value {
        let output = self.run(cwd, args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
    fn setup(&self) -> Value {
        self.json(
            &self.private,
            &["--json", "setup", "--target", self.repo.to_str().unwrap()],
        )
    }
}

#[test]
fn init_creates_commented_template_without_overwriting() {
    let tmp = tempfile::tempdir().unwrap();
    let private = tmp.path().join("new-private");
    let first = Command::new(env!("CARGO_BIN_EXE_agentctl"))
        .args(["init", private.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let content = fs::read_to_string(private.join("project.yaml")).unwrap();
    assert!(content.contains("kind: project"));
    assert!(content.contains("apiVersion: devforge@v0.0.1"));
    assert!(content.contains("repository: \"\""));
    assert!(content.contains("# - type: github"));
    assert!(content.contains("id: frontend-react@native-marketplace-name"));
    assert_eq!(
        fs::read_to_string(private.join("openspec/config.yaml")).unwrap(),
        "schema: spec-driven\n"
    );
    assert!(private.join("openspec/specs").is_dir());
    assert_eq!(
        fs::read_to_string(private.join("CLAUDE.md")).unwrap(),
        "@AGENTS.md\n"
    );
    let second = Command::new(env!("CARGO_BIN_EXE_agentctl"))
        .args(["init", private.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(second.status.code(), Some(14));
    assert_eq!(
        fs::read_to_string(private.join("project.yaml")).unwrap(),
        content
    );
}

#[test]
fn invalid_remote_source_explains_correct_git_syntax() {
    let f = Fixture::new(false);
    let text = fs::read_to_string(f.private.join("project.yaml"))
        .unwrap()
        .replace("acme/demo#main", "git@https://example.com/owner/repo");
    f.write_manifest(&text);
    let result = f.run(&f.private, &["setup", "--target", f.repo.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(11));
    let message = String::from_utf8(result.stderr).unwrap();
    assert!(message.contains("git@https:// is not Git syntax"));
    assert!(message.contains("https://host/path/repo.git"));
}

#[test]
fn setup_without_target_requires_terminal_or_explicit_path() {
    let f = Fixture::new(false);
    let result = f.run(&f.private, &["setup"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("--target"));
}

#[cfg(unix)]
#[test]
fn monorepo_setup_links_private_sources_and_detects_drift() {
    let f = Fixture::new(true);
    let output = f.setup();
    assert!(output["changes"].as_array().unwrap().len() >= 9);
    for path in [&f.repo, &f.repo.join("frontend"), &f.repo.join("backend")] {
        for name in ["AGENTS.md", "CLAUDE.md", "openspec"] {
            assert!(fs::symlink_metadata(path.join(name))
                .unwrap()
                .file_type()
                .is_symlink());
        }
        assert_eq!(
            fs::read_to_string(path.join("CLAUDE.md")).unwrap(),
            "@AGENTS.md\n"
        );
    }
    fs::write(f.private.join("AGENTS.md"), "Changed rules\n").unwrap();
    assert_eq!(
        fs::read_to_string(f.repo.join("frontend/AGENTS.md")).unwrap(),
        "Changed rules\n"
    );
    assert_eq!(f.json(&f.repo, &["--json", "doctor"])["status"], "valid");
    fs::remove_file(f.repo.join("backend/AGENTS.md")).unwrap();
    assert_eq!(
        f.run(&f.repo, &["--json", "doctor"]).status.code(),
        Some(17)
    );
}

#[cfg(unix)]
#[test]
fn start_uses_git_root_but_invocation_directory_home_and_module_env() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(true);
    f.setup();
    for agent in ["codex", "claude"] {
        let script = f.bin.join(agent);
        fs::write(&script, "#!/bin/sh\nprintf 'PWD:%s\\n' \"$PWD\"\nprintf 'ARGS:%s\\n' \"$*\"\nprintf 'CODEX_HOME:%s\\n' \"$CODEX_HOME\"\nprintf 'CLAUDE_CONFIG_DIR:%s\\n' \"$CLAUDE_CONFIG_DIR\"\nprintf 'PROJECT_FLAG:%s\\n' \"$PROJECT_FLAG\"\nprintf 'MODULE_FLAG:%s\\n' \"$MODULE_FLAG\"\nprintf 'ENABLE_CLAUDEAI_MCP_SERVERS:%s\\n' \"$ENABLE_CLAUDEAI_MCP_SERVERS\"\nprintf 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC:%s\\n' \"$CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC\"\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let invocation = f.repo.join("frontend");
    let hash = devforge_agentctl::runtime::dir_hash(&invocation).unwrap();
    let codex = f.run(&invocation, &["start", "codex", "resume", "--last"]);
    assert!(
        codex.status.success(),
        "{}",
        String::from_utf8_lossy(&codex.stderr)
    );
    let text = String::from_utf8(codex.stdout).unwrap();
    assert!(
        text.contains(&format!(
            "PWD:{}",
            fs::canonicalize(&f.repo).unwrap().display()
        )),
        "{text}"
    );
    assert!(text.contains("ARGS:--no-daemon --disable daemon_auto_start resume --last"));
    assert!(text.contains(&format!(
        "CODEX_HOME:{}",
        f.home.join(".agentctl/codex").join(&hash).display()
    )));
    assert!(text.contains("PROJECT_FLAG:1"));
    assert!(text.contains("MODULE_FLAG:frontend"));
    let claude = f.run(&invocation, &["start", "claude", "--resume", "session"]);
    assert!(
        claude.status.success(),
        "{}",
        String::from_utf8_lossy(&claude.stderr)
    );
    let text = String::from_utf8(claude.stdout).unwrap();
    assert!(
        text.contains(&format!(
            "PWD:{}",
            fs::canonicalize(&f.repo).unwrap().display()
        )),
        "{text}"
    );
    assert!(text.contains("ARGS:--strict-mcp-config --setting-sources user --resume session"));
    assert!(text.contains(&format!(
        "CLAUDE_CONFIG_DIR:{}",
        f.home.join(".agentctl/claude").join(&hash).display()
    )));
    assert!(text.contains("ENABLE_CLAUDEAI_MCP_SERVERS:false"));
    assert!(text.contains("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC:1"));
    assert!(!f
        .home
        .join(".agentctl/claude")
        .join(hash)
        .join("settings.json")
        .exists());
}

#[cfg(unix)]
#[test]
fn existing_project_file_is_preserved() {
    let f = Fixture::new(false);
    fs::write(f.repo.join("AGENTS.md"), "project owned\n").unwrap();
    let result = f.run(&f.private, &["setup", "--target", f.repo.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(14));
    assert_eq!(
        fs::read_to_string(f.repo.join("AGENTS.md")).unwrap(),
        "project owned\n"
    );
}

#[cfg(unix)]
#[test]
fn marketplace_and_module_plugin_use_native_name_and_check_version() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(true);
    fs::create_dir(f.private.join("market")).unwrap();
    let original = fs::read_to_string(f.private.join("project.yaml")).unwrap();
    let updated = original.replace("marketplaces: []", "marketplaces:\n  - type: local\n    source: market\n    agents: [codex]")
        .replace("    - path: frontend\n      environmentVariables:", "    - path: frontend\n      plugins:\n        - id: frontend-react@native-market\n          version: ^1.4.0\n          agents: [codex]\n      environmentVariables:")
        .replace("      plugins: []\n    - path: backend", "    - path: backend");
    f.write_manifest(&updated);
    let log = f.home.join("native.log");
    let script = f.bin.join("codex");
    fs::write(&script, format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\ncase \"$*\" in\n  *'marketplace add'*) echo '{{\"name\":\"native-market\"}}' ;;\n  *'marketplace list'*) echo '{{\"marketplaces\":[{{\"name\":\"native-market\"}}]}}' ;;\n  *'plugin add'*) echo '{{\"version\":\"1.4.2\"}}' ;;\n  *'plugin list'*) echo '{{\"installed\":[{{\"pluginId\":\"frontend-react@native-market\",\"version\":\"1.4.2\"}}]}}' ;;\nesac\n", log.display())).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    f.setup();
    let recorded = fs::read_to_string(&log).unwrap();
    assert!(recorded.contains("plugin marketplace add"));
    assert!(recorded.contains("plugin add frontend-react@native-market --json"));
    f.setup();
    assert!(
        fs::read_to_string(&log)
            .unwrap()
            .matches("plugin add frontend-react@native-market --json")
            .count()
            == 1
    );
}

#[cfg(unix)]
#[test]
fn plugin_without_version_does_not_require_native_version_output() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(true);
    fs::create_dir(f.private.join("market")).unwrap();
    let manifest = fs::read_to_string(f.private.join("project.yaml"))
        .unwrap()
        .replace(
            "marketplaces: []",
            "marketplaces:\n  - type: local\n    source: market\n    agents: [codex]",
        )
        .replace(
            "    - path: frontend\n      environmentVariables:",
            "    - path: frontend\n      plugins:\n        - id: frontend-react@native-market\n          agents: [codex]\n      environmentVariables:",
        )
        .replace("      plugins: []\n    - path: backend", "    - path: backend");
    f.write_manifest(&manifest);
    let script = f.bin.join("codex");
    fs::write(&script, "#!/bin/sh\ncase \"$*\" in\n  *'marketplace add'*) echo '{\"marketplaceName\":\"native-market\"}' ;;\n  *'marketplace list'*) echo '{\"marketplaces\":[{\"name\":\"native-market\"}]}' ;;\n  *'plugin add'*) echo '{\"pluginId\":\"frontend-react@native-market\"}' ;;\n  *'plugin list'*) echo '{\"installed\":[{\"pluginId\":\"frontend-react@native-market\"}]}' ;;\nesac\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    f.setup();
    assert_eq!(f.json(&f.repo, &["--json", "doctor"])["status"], "valid");
}

#[cfg(unix)]
#[test]
fn requested_plugin_version_reports_native_mismatch() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(true);
    fs::create_dir(f.private.join("market")).unwrap();
    let manifest = fs::read_to_string(f.private.join("project.yaml"))
        .unwrap()
        .replace(
            "marketplaces: []",
            "marketplaces:\n  - type: local\n    source: market\n    agents: [codex]",
        )
        .replace(
            "    - path: frontend\n      environmentVariables:",
            "    - path: frontend\n      plugins:\n        - id: frontend-react@native-market\n          version: ^1.4.0\n          agents: [codex]\n      environmentVariables:",
        )
        .replace("      plugins: []\n    - path: backend", "    - path: backend");
    f.write_manifest(&manifest);
    let script = f.bin.join("codex");
    fs::write(&script, "#!/bin/sh\ncase \"$*\" in\n  *'marketplace add'*) echo '{\"marketplaceName\":\"native-market\"}' ;;\n  *'marketplace list'*) echo '{\"marketplaces\":[{\"name\":\"native-market\"}]}' ;;\n  *'plugin add'*) echo '{\"version\":\"2.0.0\"}' ;;\nesac\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let output = f.run(&f.private, &["setup", "--target", f.repo.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(12));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("installed version 2.0.0"), "{error}");
    assert!(error.contains("requested ^1.4.0"), "{error}");
}

#[cfg(unix)]
#[test]
fn doctor_rejects_unexpected_claude_settings() {
    let f = Fixture::new(false);
    f.setup();
    let home = f
        .home
        .join(".agentctl/claude")
        .join(devforge_agentctl::runtime::dir_hash(&f.repo).unwrap());
    fs::write(home.join("settings.json"), r#"{"mcpServers": {}}"#).unwrap();
    let result = f.run(&f.repo, &["--json", "doctor"]);
    assert_eq!(result.status.code(), Some(17));
    let output: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(output["checks"].as_array().unwrap().iter().any(|c| c["id"]
        .as_str()
        .unwrap_or("")
        .starts_with("claude.settings.")
        && c["status"] == "FAIL"));
}

#[cfg(unix)]
#[test]
fn speckit_selects_private_root_without_linking_specify() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(false);
    fs::create_dir(f.private.join(".specify")).unwrap();
    let manifest = fs::read_to_string(f.private.join("project.yaml"))
        .unwrap()
        .replace("path: openspec", "path: .specify")
        .replace("type: openspec", "type: speckit");
    f.write_manifest(&manifest);
    f.setup();
    assert!(!f.repo.join(".specify").exists());
    let script = f.bin.join("claude");
    fs::write(
        &script,
        "#!/bin/sh\nprintf 'SPECIFY_INIT_DIR:%s\\n' \"$SPECIFY_INIT_DIR\"\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let output = f.run(&f.repo, &["start", "claude", "--help"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8(output.stdout).unwrap().contains(&format!(
        "SPECIFY_INIT_DIR:{}",
        fs::canonicalize(&f.private).unwrap().display()
    )));
}

#[cfg(unix)]
#[test]
fn setup_can_clone_a_local_git_url_into_new_target() {
    let f = Fixture::new(false);
    fs::write(f.repo.join("README.md"), "test\n").unwrap();
    assert!(Command::new("git")
        .arg("-C")
        .arg(&f.repo)
        .args(["add", "README.md"])
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .arg("-C")
        .arg(&f.repo)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-qm",
            "Initial"
        ])
        .status()
        .unwrap()
        .success());
    let bare = f._tmp.path().join("source.git");
    assert!(Command::new("git")
        .args(["clone", "--bare", "-q"])
        .arg(&f.repo)
        .arg(&bare)
        .status()
        .unwrap()
        .success());
    let url = format!("file://{}", bare.display());
    let updated = fs::read_to_string(f.private.join("project.yaml"))
        .unwrap()
        .replace("acme/demo#main", &url);
    f.write_manifest(&updated);
    let target = f._tmp.path().join("cloned-code");
    let result = f.run(&f.private, &["setup", "--target", target.to_str().unwrap()]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(target.join("README.md").exists());
    assert!(target.join("AGENTS.md").exists());
}
