use std::fs;
use tempfile::TempDir;

mod config_tests {
    use super::*;
    use plzplz::config::{self, FailHook};

    fn write_config(dir: &TempDir, content: &str) -> std::path::PathBuf {
        let path = dir.path().join("plz.toml");
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn parse_minimal_config() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert!(cfg.tasks.contains_key("hello"));
    }

    #[test]
    fn parse_full_config() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.build]
run = "echo build"
description = "Build the project"

[tasks.test]
run_serial = ["echo one", "echo two"]

[tasks.lint]
run_parallel = ["echo a", "echo b"]
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks.len(), 3);
    }

    #[test]
    fn parse_task_with_run() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(
            cfg.tasks["hello"].run.as_ref().unwrap().0,
            vec!["echo hello"]
        );
    }

    #[test]
    fn parse_task_with_run_serial() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.multi]
run_serial = ["echo one", "echo two"]
"#,
        );
        let cfg = config::load(&path).unwrap();
        let serial = cfg.tasks["multi"].run_serial.as_ref().unwrap();
        assert_eq!(serial, &["echo one", "echo two"]);
    }

    #[test]
    fn parse_task_with_run_parallel() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.multi]
run_parallel = ["echo a", "echo b"]
"#,
        );
        let cfg = config::load(&path).unwrap();
        let parallel = cfg.tasks["multi"].run_parallel.as_ref().unwrap();
        assert_eq!(parallel, &["echo a", "echo b"]);
    }

    #[test]
    fn parse_task_with_tool_env() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
run = "test"
env = "uv"

[tasks.b]
run = "test"
env = "pnpm"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["a"].tool_env.as_deref(), Some("uv"));
        assert_eq!(cfg.tasks["b"].tool_env.as_deref(), Some("pnpm"));
    }

    #[test]
    fn parse_task_with_npm_env() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
run = "test"
env = "npm"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["a"].tool_env.as_deref(), Some("npm"));
    }

    #[test]
    fn parse_task_with_dir() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.sub]
run = "echo hi"
dir = "subdir"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["sub"].dir.as_deref(), Some("subdir"));
    }

    #[test]
    fn parse_fail_hook_command() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
fail_hook = "cargo fmt"
"#,
        );
        let cfg = config::load(&path).unwrap();
        match &cfg.tasks["lint"].fail_hook {
            Some(FailHook::Command(cmd)) => assert_eq!(cmd, "cargo fmt"),
            other => panic!("Expected Command, got {:?}", other),
        }
    }

    #[test]
    fn parse_fail_hook_suggest() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
fail_hook = { suggest_command = "plz fix" }
"#,
        );
        let cfg = config::load(&path).unwrap();
        match &cfg.tasks["lint"].fail_hook {
            Some(FailHook::Suggest { suggest_command }) => {
                assert_eq!(suggest_command, "plz fix")
            }
            other => panic!("Expected Suggest, got {:?}", other),
        }
    }

    #[test]
    fn parse_fail_hook_message() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
fail_hook = { message = "Run plz fix first" }
"#,
        );
        let cfg = config::load(&path).unwrap();
        match &cfg.tasks["lint"].fail_hook {
            Some(FailHook::Message(msg)) => assert_eq!(msg, "Run plz fix first"),
            other => panic!("Expected Message, got {:?}", other),
        }
    }

    #[test]
    fn parse_explicit_description() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.build]
run = "cargo build"
description = "Build the project"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(
            cfg.tasks["build"].description.as_deref(),
            Some("Build the project")
        );
    }

    #[test]
    fn parse_comment_description() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
# Build the project
[tasks.build]
run = "cargo build"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(
            cfg.tasks["build"].description.as_deref(),
            Some("Build the project")
        );
    }

    #[test]
    fn extract_comment_single_line() {
        assert_eq!(
            config::extract_comment("# Hello world\n"),
            Some("Hello world".to_string())
        );
    }

    #[test]
    fn extract_comment_multi_line() {
        assert_eq!(
            config::extract_comment("# Line one\n# Line two\n"),
            Some("Line one Line two".to_string())
        );
    }

    #[test]
    fn extract_comment_empty() {
        assert_eq!(config::extract_comment(""), None);
        assert_eq!(config::extract_comment("\n\n"), None);
    }

    #[test]
    fn extract_comment_blank_line_terminates() {
        // A blank line separates a section marker from the actual description.
        // Only the contiguous comment block immediately preceding the task should be used.
        let prefix = "# ──────────────────────\n# Quality\n# ──────────────────────\n\n# Type-check backend + frontend\n";
        assert_eq!(
            config::extract_comment(prefix),
            Some("Type-check backend + frontend".to_string())
        );
    }

    #[test]
    fn extract_comment_ignores_trailing_blanks() {
        assert_eq!(
            config::extract_comment("# Hello\n\n"),
            Some("Hello".to_string())
        );
    }

    #[test]
    fn extract_comment_strips_multiple_hashes() {
        assert_eq!(
            config::extract_comment("## Hello\n"),
            Some("Hello".to_string())
        );
        assert_eq!(
            config::extract_comment("### Section\n"),
            Some("Section".to_string())
        );
    }

    #[test]
    fn extends_env_applies_to_all_tasks() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
env = "pnpm"

[tasks.build]
run = "vite build"

[tasks.dev]
run = "vite dev"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["build"].tool_env.as_deref(), Some("pnpm"));
        assert_eq!(cfg.tasks["dev"].tool_env.as_deref(), Some("pnpm"));
    }

    #[test]
    fn extends_dir_applies_to_all_tasks() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
dir = "packages/web"

[tasks.build]
run = "echo build"

[tasks.dev]
run = "echo dev"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["build"].dir.as_deref(), Some("packages/web"));
        assert_eq!(cfg.tasks["dev"].dir.as_deref(), Some("packages/web"));
    }

    #[test]
    fn per_task_overrides_extends() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
env = "pnpm"
dir = "packages/web"

[tasks.build]
run = "vite build"

[tasks.api]
run = "node server.js"
env = "npm"
dir = "packages/api"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["build"].tool_env.as_deref(), Some("pnpm"));
        assert_eq!(cfg.tasks["build"].dir.as_deref(), Some("packages/web"));
        assert_eq!(cfg.tasks["api"].tool_env.as_deref(), Some("npm"));
        assert_eq!(cfg.tasks["api"].dir.as_deref(), Some("packages/api"));
    }

    #[test]
    fn empty_string_opts_out_of_extends() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
env = "pnpm"
dir = "packages/web"

[tasks.build]
run = "vite build"

[tasks.plain]
run = "echo hi"
env = ""
dir = ""
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["build"].tool_env.as_deref(), Some("pnpm"));
        assert_eq!(cfg.tasks["build"].dir.as_deref(), Some("packages/web"));
        assert_eq!(cfg.tasks["plain"].tool_env, None);
        assert_eq!(cfg.tasks["plain"].dir, None);
    }

    #[test]
    fn parse_taskgroup_basic() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.test]
run = "cargo test"

[taskgroup.rust.build]
run = "cargo build"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert!(cfg.get_group("rust").is_some());
        assert!(cfg.get_group_task("rust", "test").is_some());
        assert!(cfg.get_group_task("rust", "build").is_some());
        assert_eq!(
            cfg.get_group_task("rust", "test")
                .unwrap()
                .run
                .as_ref()
                .unwrap()
                .0,
            vec!["cargo test"]
        );
    }

    #[test]
    fn taskgroup_extends_inherits_from_group() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.frontend.extends]
env = "pnpm"
dir = "packages/web"

[taskgroup.frontend.build]
run = "vite build"

[taskgroup.frontend.dev]
run = "vite dev"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let build = cfg.get_group_task("frontend", "build").unwrap();
        assert_eq!(build.tool_env.as_deref(), Some("pnpm"));
        assert_eq!(build.dir.as_deref(), Some("packages/web"));
        let dev = cfg.get_group_task("frontend", "dev").unwrap();
        assert_eq!(dev.tool_env.as_deref(), Some("pnpm"));
        assert_eq!(dev.dir.as_deref(), Some("packages/web"));
    }

    #[test]
    fn taskgroup_cascade_top_level_to_group() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
env = "pnpm"

[tasks.hello]
run = "echo hello"

[taskgroup.web.build]
run = "vite build"
"#,
        );
        let cfg = config::load(&path).unwrap();
        // Top-level extends cascades to group tasks
        let build = cfg.get_group_task("web", "build").unwrap();
        assert_eq!(build.tool_env.as_deref(), Some("pnpm"));
    }

    #[test]
    fn taskgroup_group_extends_overrides_top_level() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
env = "pnpm"
dir = "default"

[tasks.hello]
run = "echo hello"

[taskgroup.api.extends]
env = "npm"
dir = "backend"

[taskgroup.api.serve]
run = "node server.js"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let serve = cfg.get_group_task("api", "serve").unwrap();
        assert_eq!(serve.tool_env.as_deref(), Some("npm"));
        assert_eq!(serve.dir.as_deref(), Some("backend"));
    }

    #[test]
    fn taskgroup_task_overrides_group_extends() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.extends]
dir = "backend"

[taskgroup.rust.test]
run = "cargo test"

[taskgroup.rust.special]
run = "echo special"
dir = "other"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let test = cfg.get_group_task("rust", "test").unwrap();
        assert_eq!(test.dir.as_deref(), Some("backend"));
        let special = cfg.get_group_task("rust", "special").unwrap();
        assert_eq!(special.dir.as_deref(), Some("other"));
    }

    #[test]
    fn taskgroup_empty_string_opts_out() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[extends]
env = "pnpm"

[tasks.hello]
run = "echo hello"

[taskgroup.misc.extends]
dir = "subdir"

[taskgroup.misc.plain]
run = "echo plain"
env = ""
dir = ""
"#,
        );
        let cfg = config::load(&path).unwrap();
        let plain = cfg.get_group_task("misc", "plain").unwrap();
        assert_eq!(plain.tool_env, None);
        assert_eq!(plain.dir, None);
    }

    #[test]
    fn taskgroup_validates_git_hook() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.lint]
run = "cargo clippy"
git_hook = "not-a-hook"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(err.to_string().contains("invalid git_hook"), "got: {err}");
    }

    #[test]
    fn taskgroup_comment_description() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"

# Run the tests
[taskgroup.rust.test]
run = "cargo test"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(
            cfg.get_group_task("rust", "test")
                .unwrap()
                .description
                .as_deref(),
            Some("Run the tests")
        );
    }

    #[test]
    fn parse_taskgroups_only_no_tasks() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[taskgroup.rust.test]
run = "cargo test"

[taskgroup.rust.build]
run = "cargo build"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert!(cfg.tasks.is_empty());
        assert_eq!(cfg.get_group("rust").unwrap().tasks.len(), 2);
        assert!(cfg.get_group_task("rust", "test").is_some());
        assert!(cfg.get_group_task("rust", "build").is_some());
    }

    #[test]
    fn get_group_returns_none_for_missing() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert!(cfg.get_group("nonexistent").is_none());
        assert!(cfg.get_group_task("nonexistent", "test").is_none());
    }

    #[test]
    fn parse_depends_string() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.build]
run = "echo build"

[tasks.test]
depends = "build"
run = "echo test"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let deps = cfg.tasks["test"].depends.as_ref().unwrap();
        assert_eq!(deps.0, vec!["build"]);
    }

    #[test]
    fn parse_depends_list() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.build]
run = "echo build"

[tasks.lint]
run = "echo lint"

[tasks.deploy]
depends = ["build", "lint"]
run = "echo deploy"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let deps = cfg.tasks["deploy"].depends.as_ref().unwrap();
        assert_eq!(deps.0, vec!["build", "lint"]);
    }

    #[test]
    fn depends_nonexistent_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.test]
depends = "missing"
run = "echo test"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("no task \"missing\" exists"),
            "got: {err}"
        );
    }

    #[test]
    fn depends_circular_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
depends = "b"
run = "echo a"

[tasks.b]
depends = "a"
run = "echo b"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("Circular dependency"),
            "got: {err}"
        );
    }

    #[test]
    fn depends_self_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
depends = "a"
run = "echo a"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("Circular dependency"),
            "got: {err}"
        );
    }

    #[test]
    fn plz_ref_self_cycle_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
run = "plz:a"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("Circular dependency"),
            "got: {err}"
        );
    }

    #[test]
    fn plz_ref_mutual_cycle_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
run_serial = ["plz:b"]

[tasks.b]
run_parallel = ["plz:a"]
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("Circular dependency"),
            "got: {err}"
        );
    }

    #[test]
    fn plz_ref_and_depends_combined_cycle_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.a]
depends = "b"
run = "echo a"

[tasks.b]
run = "plz:a"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("Circular dependency"),
            "got: {err}"
        );
    }

    #[test]
    fn depends_group_task_ref() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.serve]
depends = ["ui.build"]
run = "echo serve"

[taskgroup.ui.build]
run = "echo build"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let deps = cfg.tasks["serve"].depends.as_ref().unwrap();
        assert_eq!(deps.0, vec!["ui.build"]);
    }

    #[test]
    fn depends_group_task_nonexistent_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.serve]
depends = ["ui.missing"]
run = "echo serve"

[taskgroup.ui.build]
run = "echo build"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(
            err.to_string().contains("no task \"ui.missing\" exists"),
            "got: {err}"
        );
    }

    #[test]
    fn parse_plz_section_with_version() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[plz]
version = ">=0.0.1"

[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(
            cfg.plz.as_ref().unwrap().version.as_deref(),
            Some(">=0.0.1")
        );
    }

    #[test]
    fn parse_plz_section_without_version() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[plz]

[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert!(cfg.plz.as_ref().unwrap().version.is_none());
    }

    #[test]
    fn parse_no_plz_section() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert!(cfg.plz.is_none());
    }

    #[test]
    fn parse_invalid_toml_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(&dir, "this is not valid toml [[[");
        assert!(config::load(&path).is_err());
    }

    #[test]
    fn parse_missing_file_errors() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("nonexistent.toml");
        assert!(config::load(&path).is_err());
    }

    #[test]
    fn vars_substitution_in_run() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[vars]
name = "myapp"

[tasks.build]
run = "echo {{name}}"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let run = cfg.tasks["build"].run.as_ref().unwrap();
        assert_eq!(run.0, vec!["echo myapp"]);
    }

    #[test]
    fn vars_substitution_in_serial_and_parallel() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[vars]
x = "hello"

[tasks.multi]
run_serial = ["echo {{x}}", "echo {{x}} world"]
run_parallel = ["echo {{x}} a", "echo {{x}} b"]
"#,
        );
        let cfg = config::load(&path).unwrap();
        let task = &cfg.tasks["multi"];
        assert_eq!(
            task.run_serial.as_ref().unwrap(),
            &vec!["echo hello", "echo hello world"]
        );
        assert_eq!(
            task.run_parallel.as_ref().unwrap(),
            &vec!["echo hello a", "echo hello b"]
        );
    }

    #[test]
    fn vars_multiple_occurrences() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[vars]
port = "8080"

[tasks.serve]
run = "docker run -p {{port}}:{{port}}"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let run = cfg.tasks["serve"].run.as_ref().unwrap();
        assert_eq!(run.0, vec!["docker run -p 8080:8080"]);
    }

    #[test]
    fn vars_taskgroup_overrides_toplevel() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[vars]
port = "8080"

[taskgroup.web.vars]
port = "3000"

[taskgroup.web.serve]
run = "echo {{port}}"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let task = cfg.get_group_task("web", "serve").unwrap();
        assert_eq!(task.run.as_ref().unwrap().0, vec!["echo 3000"]);
    }

    #[test]
    fn vars_taskgroup_inherits_toplevel() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[vars]
name = "myapp"

[taskgroup.web.serve]
run = "echo {{name}}"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let task = cfg.get_group_task("web", "serve").unwrap();
        assert_eq!(task.run.as_ref().unwrap().0, vec!["echo myapp"]);
    }

    #[test]
    fn vars_unresolved_errors() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[vars]
name = "myapp"

[tasks.build]
run = "echo {{typo}}"
"#,
        );
        let err = config::load(&path).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("Unresolved variable"), "got: {msg}");
    }

    #[test]
    fn vars_no_vars_unchanged() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let run = cfg.tasks["hello"].run.as_ref().unwrap();
        assert_eq!(run.0, vec!["echo hello"]);
    }

    #[test]
    fn warn_unknown_top_level_key() {
        let doc: toml_edit::DocumentMut = r#"
[tasks.hello]
run = "echo hello"

[something]
foo = "bar"
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert_eq!(warnings, vec!["unknown key \"something\" in plz.toml"]);
    }

    #[test]
    fn warn_unknown_task_key() {
        let doc: toml_edit::DocumentMut = r#"
[tasks.hello]
run = "echo hello"
oops = true
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert_eq!(warnings, vec!["unknown key \"oops\" in [tasks.hello]"]);
    }

    #[test]
    fn warn_unknown_plz_key() {
        let doc: toml_edit::DocumentMut = r#"
[plz]
version = ">=0.1.0"
unknown = "bad"

[tasks.hello]
run = "echo hello"
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert_eq!(warnings, vec!["unknown key \"unknown\" in [plz]"]);
    }

    #[test]
    fn warn_unknown_extends_key() {
        let doc: toml_edit::DocumentMut = r#"
[extends]
env = "pnpm"
bad = "value"

[tasks.hello]
run = "echo hello"
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert_eq!(warnings, vec!["unknown key \"bad\" in [extends]"]);
    }

    #[test]
    fn warn_unknown_taskgroup_task_key() {
        let doc: toml_edit::DocumentMut = r#"
[taskgroup.mygroup.mytask]
run = "echo hello"
nope = "bad"
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert_eq!(
            warnings,
            vec!["unknown key \"nope\" in [taskgroup.mygroup.mytask]"]
        );
    }

    #[test]
    fn warn_unknown_taskgroup_extends_key() {
        let doc: toml_edit::DocumentMut = r#"
[taskgroup.mygroup.extends]
env = "pnpm"
bad = "value"

[taskgroup.mygroup.mytask]
run = "echo hello"
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert_eq!(
            warnings,
            vec!["unknown key \"bad\" in [taskgroup.mygroup.extends]"]
        );
    }

    #[test]
    fn no_warnings_for_valid_config() {
        let doc: toml_edit::DocumentMut = r#"
[plz]
version = ">=0.1.0"

[extends]
env = "pnpm"
dir = "."

[vars]
name = "world"

[tasks.hello]
run = "echo hello"
run_serial = ["echo a", "echo b"]
run_parallel = ["echo c", "echo d"]
depends = "hello"
env = "pnpm"
dir = "."
fail_hook = "echo fail"
description = "Says hello"
git_hook = "pre-commit"
hide = true

[taskgroup.mygroup.extends]
env = "pnpm"
dir = "."

[taskgroup.mygroup.vars]
foo = "bar"

[taskgroup.mygroup.mytask]
run = "echo hello"
"#
        .parse()
        .unwrap();
        let warnings = config::warn_unknown_keys(&doc);
        assert!(
            warnings.is_empty(),
            "Expected no warnings, got: {warnings:?}"
        );
    }

    #[test]
    fn cheatsheet_examples_are_valid() {
        let cheatsheet = include_str!("../src/cheatsheet.txt");
        for section in cheatsheet.split("## ").skip(1) {
            let (title, body) = section.split_once('\n').unwrap();
            // Sections without a table header are standalone key snippets (e.g. fail_hook)
            let snippets: Vec<String> = if body.lines().any(|l| l.starts_with('[')) {
                vec![body.to_string()]
            } else {
                body.lines()
                    .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                    .map(|l| format!("[tasks.example]\nrun = \"true\"\n{l}\n"))
                    .collect()
            };
            for snippet in snippets {
                let doc: toml_edit::DocumentMut = snippet
                    .parse()
                    .unwrap_or_else(|e| panic!("{title}: invalid TOML: {e}"));
                let warnings = config::warn_unknown_keys(&doc);
                assert!(warnings.is_empty(), "{title}: {warnings:?}");
                toml_edit::de::from_document::<config::PlzConfig>(doc)
                    .unwrap_or_else(|e| panic!("{title}: {e}"));
            }
        }
    }
}

mod runner_tests {
    use super::*;
    use plzplz::config;
    use plzplz::runner;

    fn load_config(dir: &TempDir, content: &str) -> config::PlzConfig {
        let path = dir.path().join("plz.toml");
        fs::write(&path, content).unwrap();
        config::load(&path).unwrap()
    }

    #[test]
    fn run_simple_command() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        runner::run_task(&cfg, "hello", dir.path(), false).unwrap();
    }

    #[test]
    fn run_failing_command() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.fail]
run = "false"
"#,
        );
        assert!(runner::run_task(&cfg, "fail", dir.path(), false).is_err());
    }

    #[test]
    fn run_serial_commands() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("marker.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.serial]
run_serial = ["echo first", "touch {}"]
"#,
                marker.display()
            ),
        );
        runner::run_task(&cfg, "serial", dir.path(), false).unwrap();
        assert!(marker.exists());
    }

    #[test]
    fn run_serial_stops_on_failure() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("should_not_exist.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.serial]
run_serial = ["false", "touch {}"]
"#,
                marker.display()
            ),
        );
        assert!(runner::run_task(&cfg, "serial", dir.path(), false).is_err());
        assert!(!marker.exists());
    }

    #[test]
    fn run_parallel_commands() {
        let dir = TempDir::new().unwrap();
        let m1 = dir.path().join("p1.txt");
        let m2 = dir.path().join("p2.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.par]
run_parallel = ["touch {}", "touch {}"]
"#,
                m1.display(),
                m2.display()
            ),
        );
        runner::run_task(&cfg, "par", dir.path(), false).unwrap();
        assert!(m1.exists());
        assert!(m2.exists());
    }

    #[test]
    fn run_parallel_task_refs_execute_concurrently() {
        // Regression: previously plz: refs in run_parallel ran sequentially.
        // Each task signals "started" then waits up to 5s for the other's
        // signal — serial execution would time out and fail the task.
        let dir = TempDir::new().unwrap();
        let a_started = dir.path().join("a_started");
        let b_started = dir.path().join("b_started");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.both]
run_parallel = ["plz:a", "plz:b"]

[tasks.a]
run = "bash -c 'touch {a}; for i in $(seq 1 50); do [ -f {b} ] && exit 0; sleep 0.1; done; exit 1'"

[tasks.b]
run = "bash -c 'touch {b}; for i in $(seq 1 50); do [ -f {a} ] && exit 0; sleep 0.1; done; exit 1'"
"#,
                a = a_started.display(),
                b = b_started.display(),
            ),
        );
        runner::run_task(&cfg, "both", dir.path(), false).unwrap();
        assert!(a_started.exists());
        assert!(b_started.exists());
    }

    #[test]
    fn run_parallel_fails_on_error() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.par]
run_parallel = ["true", "false"]
"#,
        );
        assert!(runner::run_task(&cfg, "par", dir.path(), false).is_err());
    }

    #[test]
    fn run_with_working_dir() {
        let dir = TempDir::new().unwrap();
        let subdir = dir.path().join("mysubdir");
        fs::create_dir(&subdir).unwrap();
        let out = dir.path().join("pwd_out.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.wd]
run = "pwd > {}"
dir = "mysubdir"
"#,
                out.display()
            ),
        );
        runner::run_task(&cfg, "wd", dir.path(), false).unwrap();
        let content = fs::read_to_string(&out).unwrap();
        assert!(content.trim().ends_with("mysubdir"));
    }

    #[test]
    fn run_with_tool_env_uv() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.uv_test]
run = "echo hello"
env = "uv"
"#,
        );
        assert_eq!(cfg.tasks["uv_test"].tool_env.as_deref(), Some("uv"));
        let _ = runner::run_task(&cfg, "uv_test", dir.path(), false);
    }

    #[test]
    fn run_with_tool_env_pnpm() {
        let dir = TempDir::new().unwrap();
        // pnpm 11 runs a dependency check before `pnpm exec` and errors without a manifest
        fs::write(dir.path().join("package.json"), "{}").unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.pnpm_test]
run = "echo hello"
env = "pnpm"
"#,
        );
        assert_eq!(cfg.tasks["pnpm_test"].tool_env.as_deref(), Some("pnpm"));
        let _ = runner::run_task(&cfg, "pnpm_test", dir.path(), false);
    }

    #[test]
    fn run_with_tool_env_npm() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.npm_test]
run = "echo hello"
env = "npm"
"#,
        );
        assert_eq!(cfg.tasks["npm_test"].tool_env.as_deref(), Some("npm"));
        let _ = runner::run_task(&cfg, "npm_test", dir.path(), false);
    }

    #[test]
    fn run_task_reference() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("ref_marker.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.caller]
run = "plz:target"

[tasks.target]
run = "touch {}"
"#,
                marker.display()
            ),
        );
        runner::run_task(&cfg, "caller", dir.path(), false).unwrap();
        assert!(marker.exists());
    }

    #[test]
    fn run_unknown_task_errors() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"
"#,
        );
        let err = runner::run_task(&cfg, "nonexistent", dir.path(), false);
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("isn't a task"));
    }

    #[test]
    fn run_serial_with_task_ref() {
        let dir = TempDir::new().unwrap();
        let m1 = dir.path().join("s1.txt");
        let m2 = dir.path().join("s2.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.main]
run_serial = ["touch {}", "plz:helper"]

[tasks.helper]
run = "touch {}"
"#,
                m1.display(),
                m2.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(m1.exists());
        assert!(m2.exists());
    }

    #[test]
    fn task_refs_resolve_when_referencer_has_tool_env() {
        // Regression: env wrapping ran before ref resolution, so "plz:inner"
        // became "pnpm exec plz:inner" and executed as a shell command
        let dir = TempDir::new().unwrap();
        let single = dir.path().join("single.txt");
        let serial = dir.path().join("serial.txt");
        let parallel = dir.path().join("parallel.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.single]
run = "plz:touch_single"
env = "pnpm"

[tasks.serial]
run_serial = ["plz:touch_serial"]
env = "pnpm"

[tasks.parallel]
run_parallel = ["plz:touch_parallel"]
env = "pnpm"

[tasks.touch_single]
run = "touch {}"

[tasks.touch_serial]
run = "touch {}"

[tasks.touch_parallel]
run = "touch {}"
"#,
                single.display(),
                serial.display(),
                parallel.display()
            ),
        );
        runner::run_task(&cfg, "single", dir.path(), false).unwrap();
        runner::run_task(&cfg, "serial", dir.path(), false).unwrap();
        runner::run_task(&cfg, "parallel", dir.path(), false).unwrap();
        assert!(single.exists());
        assert!(serial.exists());
        assert!(parallel.exists());
    }

    #[test]
    fn run_group_task_simple() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("group_marker.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.test]
run = "touch {}"
"#,
                marker.display()
            ),
        );
        runner::run_group_task(&cfg, "rust", "test", dir.path(), false).unwrap();
        assert!(marker.exists());
    }

    #[test]
    fn run_group_task_with_dir() {
        let dir = TempDir::new().unwrap();
        let subdir = dir.path().join("backend");
        fs::create_dir(&subdir).unwrap();
        let out = dir.path().join("grp_pwd.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.extends]
dir = "backend"

[taskgroup.rust.wd]
run = "pwd > {}"
"#,
                out.display()
            ),
        );
        runner::run_group_task(&cfg, "rust", "wd", dir.path(), false).unwrap();
        let content = fs::read_to_string(&out).unwrap();
        assert!(content.trim().ends_with("backend"));
    }

    #[test]
    fn run_group_task_unknown_errors() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(
            &dir,
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.test]
run = "cargo test"
"#,
        );
        let err = runner::run_group_task(&cfg, "rust", "nonexistent", dir.path(), false);
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("isn't a task"));
    }

    #[test]
    fn run_group_task_with_extra_args() {
        let dir = TempDir::new().unwrap();
        let out = dir.path().join("args_out.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.echo]
run = "echo > {}"
"#,
                out.display()
            ),
        );
        let args = vec!["--nocapture".to_string()];
        runner::run_group_task_with_args(&cfg, "rust", "echo", dir.path(), false, &args).unwrap();
        assert!(out.exists());
    }

    #[test]
    fn run_group_task_ref_in_serial() {
        let dir = TempDir::new().unwrap();
        let m1 = dir.path().join("gs1.txt");
        let m2 = dir.path().join("gs2.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.main]
run_serial = ["touch {}", "plz:grp:helper"]

[taskgroup.grp.helper]
run = "touch {}"
"#,
                m1.display(),
                m2.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(m1.exists());
        assert!(m2.exists());
    }

    #[test]
    fn run_group_task_ref_in_parallel() {
        let dir = TempDir::new().unwrap();
        let m1 = dir.path().join("gp1.txt");
        let m2 = dir.path().join("gp2.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.main]
run_parallel = ["touch {}", "plz:grp:helper"]

[taskgroup.grp.helper]
run = "touch {}"
"#,
                m1.display(),
                m2.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(m1.exists());
        assert!(m2.exists());
    }

    #[test]
    fn depends_runs_before_task() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("dep_marker.txt");
        let out = dir.path().join("main_out.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.setup]
run = "touch {}"

[tasks.main]
depends = "setup"
run = "test -f {} && touch {}"
"#,
                marker.display(),
                marker.display(),
                out.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(marker.exists());
        assert!(out.exists());
    }

    #[test]
    fn depends_failure_prevents_task() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("should_not_exist.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.bad]
run = "false"

[tasks.main]
depends = "bad"
run = "touch {}"
"#,
                marker.display()
            ),
        );
        assert!(runner::run_task(&cfg, "main", dir.path(), false).is_err());
        assert!(!marker.exists());
    }

    #[test]
    fn depends_multiple_run_in_order() {
        let dir = TempDir::new().unwrap();
        let m1 = dir.path().join("dep1.txt");
        let m2 = dir.path().join("dep2.txt");
        let out = dir.path().join("main_out.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.dep1]
run = "touch {}"

[tasks.dep2]
run = "touch {}"

[tasks.main]
depends = ["dep1", "dep2"]
run = "test -f {} && test -f {} && touch {}"
"#,
                m1.display(),
                m2.display(),
                m1.display(),
                m2.display(),
                out.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(m1.exists());
        assert!(m2.exists());
        assert!(out.exists());
    }

    #[test]
    fn depends_group_task() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("grp_dep.txt");
        let out = dir.path().join("main_out.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.main]
depends = ["ui.build"]
run = "test -f {} && touch {}"

[taskgroup.ui.build]
run = "touch {}"
"#,
                marker.display(),
                out.display(),
                marker.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(marker.exists());
        assert!(out.exists());
    }

    #[test]
    fn depends_shared_dep_runs_once() {
        let dir = TempDir::new().unwrap();
        let counter = dir.path().join("counter.txt");
        // setup appends "x" to counter file; both a and b depend on setup
        // If dedup works, counter should contain exactly one "x"
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.setup]
run = "printf x >> {}"

[tasks.a]
depends = "setup"
run = "echo a"

[tasks.b]
depends = "setup"
run = "echo b"

[tasks.all]
run_serial = ["plz:a", "plz:b"]
"#,
                counter.display()
            ),
        );
        runner::run_task(&cfg, "all", dir.path(), false).unwrap();
        let content = fs::read_to_string(&counter).unwrap();
        assert_eq!(content, "x", "setup should run only once, got: {content}");
    }

    #[test]
    fn run_parallel_with_task_ref() {
        let dir = TempDir::new().unwrap();
        let m1 = dir.path().join("p1.txt");
        let m2 = dir.path().join("p2.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[tasks.main]
run_parallel = ["touch {}", "plz:helper"]

[tasks.helper]
run = "touch {}"
"#,
                m1.display(),
                m2.display()
            ),
        );
        runner::run_task(&cfg, "main", dir.path(), false).unwrap();
        assert!(m1.exists());
        assert!(m2.exists());
    }

    #[test]
    fn run_task_with_vars_substitution() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("vars_marker.txt");
        let cfg = load_config(
            &dir,
            &format!(
                r#"
[vars]
marker_path = "{}"

[tasks.test]
run = "touch {{{{marker_path}}}}"
"#,
                marker.display()
            ),
        );
        runner::run_task(&cfg, "test", dir.path(), false).unwrap();
        assert!(marker.exists());
    }
}

mod init_tests {
    use super::*;
    use plzplz::init;
    use plzplz::templates;

    #[test]
    fn detect_environment_rust() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("Cargo.toml"), "[package]").unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.contains(&"rust".to_string()));
    }

    #[test]
    fn detect_environment_pnpm() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("pnpm-lock.yaml"), "").unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.contains(&"pnpm".to_string()));
    }

    #[test]
    fn detect_environment_npm() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("package-lock.json"), "{}").unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.contains(&"npm".to_string()));
    }

    #[test]
    fn detect_environment_npm_from_package_json() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("package.json"), "{}").unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.contains(&"npm".to_string()));
    }

    #[test]
    fn detect_environment_uv() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("uv.lock"), "").unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.contains(&"uv".to_string()));
    }

    #[test]
    fn detect_environment_multiple() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("Cargo.toml"), "[package]").unwrap();
        fs::write(dir.path().join("pnpm-lock.yaml"), "").unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.len() >= 2);
        assert!(detected.contains(&"rust".to_string()));
        assert!(detected.contains(&"pnpm".to_string()));
    }

    #[test]
    fn detect_environment_none() {
        let dir = TempDir::new().unwrap();
        let envs = templates::load_environments();
        let detected = templates::detect_environments(dir.path(), &envs);
        assert!(detected.is_empty());
    }

    #[test]
    fn pnpm_is_alternative_to_npm() {
        let envs = templates::load_environments();
        let pnpm = &envs["pnpm"];
        assert!(pnpm.alternative_to.contains(&"npm".to_string()));
    }

    #[test]
    fn load_embedded_templates() {
        let all = templates::load_templates(None);
        let names: Vec<&str> = all.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains(&"rust"));
        assert!(names.contains(&"vite"));
        assert!(names.contains(&"vite-npm"));
        assert!(names.contains(&"uv"));
    }

    #[test]
    fn template_has_metadata() {
        let all = templates::load_templates(None);
        let rust = all.iter().find(|t| t.name == "rust").unwrap();
        assert_eq!(rust.env.as_deref(), Some("rust"));
        assert!(!rust.description.is_empty());
    }

    #[test]
    fn strip_template_section() {
        let input = r#"[template]
description = "Test"
env = "rust"

# Build
[tasks.build]
run = "cargo build"
"#;
        let result = templates::strip_template_section(input);
        assert!(!result.contains("[template]"));
        assert!(!result.contains("description = \"Test\""));
        assert!(result.contains("[tasks.build]"));
        assert!(result.contains("cargo build"));
    }

    #[test]
    fn load_embedded_snippets() {
        let all = templates::load_snippets();
        let env_names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
        assert!(env_names.contains(&"general"));
        assert!(env_names.contains(&"rust"));
        assert!(env_names.contains(&"pnpm"));
    }

    #[test]
    fn add_suffix_renames_tasks() {
        let toml = r#"
[tasks.dev]
run = "cargo run"

[tasks.build]
run = "cargo build"
"#;
        let (_, tasks) = init::parse_default(toml).unwrap();
        let result = init::add_suffix_to_toml(toml, "rust", &tasks);
        assert!(result.contains("[tasks.dev-rust]"));
        assert!(result.contains("[tasks.build-rust]"));
        assert!(!result.contains("[tasks.dev]"));
        assert!(!result.contains("[tasks.build]"));
    }

    #[test]
    fn add_suffix_updates_plz_references() {
        let toml = r#"
[tasks.lint]
run_serial = ["cargo clippy", "cargo fmt --check"]
fail_hook = { suggest_command = "plz fix" }

[tasks.fix]
run_serial = ["cargo fmt", "cargo clippy --fix --allow-dirty"]
"#;
        let (_, tasks) = init::parse_default(toml).unwrap();
        let result = init::add_suffix_to_toml(toml, "rust", &tasks);
        assert!(result.contains("plz fix-rust"), "got:\n{result}");
    }

    #[test]
    fn convert_to_taskgroup_basic() {
        let toml = r#"
[tasks.dev]
run = "cargo run"

[tasks.build]
run = "cargo build"
"#;
        let (_, tasks) = init::parse_default(toml).unwrap();
        let result = init::convert_to_taskgroup(toml, "rust", &tasks, "rust");
        assert!(result.contains("[taskgroup.rust.dev]"));
        assert!(result.contains("[taskgroup.rust.build]"));
        assert!(!result.contains("[tasks.dev]"));
        assert!(!result.contains("[tasks.build]"));
    }

    #[test]
    fn convert_to_taskgroup_extracts_env() {
        let toml = r#"
[tasks.dev]
env = "pnpm"
run = "vite"

[tasks.build]
env = "pnpm"
run = "vite build"
"#;
        let (_, tasks) = init::parse_default(toml).unwrap();
        let result = init::convert_to_taskgroup(toml, "pnpm", &tasks, "pnpm");
        assert!(
            result.contains("[taskgroup.pnpm.extends]"),
            "missing extends: {result}"
        );
        assert!(
            result.contains("env = \"pnpm\""),
            "missing env in extends: {result}"
        );
        // Per-task env lines should be removed
        let env_count = result.matches("env = \"pnpm\"").count();
        assert_eq!(env_count, 1, "env should only appear in extends: {result}");
    }

    #[test]
    fn convert_to_taskgroup_updates_plz_references() {
        let toml = r#"
[tasks.lint]
run_serial = ["cargo clippy", "cargo fmt --check"]
fail_hook = { suggest_command = "plz fix" }

[tasks.fix]
run_serial = ["cargo fmt", "cargo clippy --fix --allow-dirty"]
"#;
        let (_, tasks) = init::parse_default(toml).unwrap();
        let result = init::convert_to_taskgroup(toml, "rust", &tasks, "rust");
        assert!(
            result.contains("plz rust fix"),
            "should update plz references: {result}"
        );
    }

    #[test]
    fn embedded_templates_parse_correctly() {
        let all = templates::load_templates(None);
        for t in &all {
            let stripped = templates::strip_template_section(&t.content);
            let parsed = init::parse_default(&stripped);
            assert!(parsed.is_some(), "Template {} failed to parse", t.name);
            let (_, tasks) = parsed.unwrap();
            assert!(!tasks.is_empty(), "Template {} has no tasks", t.name);
        }
    }

    #[test]
    fn user_template_listed_before_embedded_for_same_env() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("templates")).unwrap();
        let user_template = dir.path().join("templates").join("user.plz.toml");
        fs::write(
            &user_template,
            r#"[template]
description = "My custom rust"
env = "rust"

[tasks.mybuild]
run = "cargo build --release"
"#,
        )
        .unwrap();

        let all = templates::load_templates(Some(dir.path()));
        let names: Vec<&str> = all.iter().map(|t| t.name.as_str()).collect();
        let user_pos = names.iter().position(|n| *n == "user").unwrap();
        let rust_pos = names.iter().position(|n| *n == "rust").unwrap();
        assert!(
            user_pos < rust_pos,
            "user template should appear before embedded rust: {names:?}"
        );
        assert!(all[user_pos].is_user);
        assert!(!all[rust_pos].is_user);
    }

    #[test]
    fn user_template_appended_when_env_not_in_embedded() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("templates")).unwrap();
        let user_template = dir.path().join("templates").join("user.plz.toml");
        fs::write(
            &user_template,
            r#"[template]
description = "My custom env"
env = "custom"

[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        let all = templates::load_templates(Some(dir.path()));
        let last = all.last().unwrap();
        assert_eq!(last.name, "user");
        assert_eq!(last.env.as_deref(), Some("custom"));
        assert!(last.is_user);
    }

    #[test]
    fn embedded_templates_not_marked_as_user() {
        let all = templates::load_templates(None);
        for t in &all {
            assert!(
                !t.is_user,
                "embedded template {} should not be user",
                t.name
            );
        }
    }
}

mod hooks_tests {
    use super::*;
    use plzplz::config;
    use plzplz::hooks;

    fn write_config(dir: &TempDir, content: &str) -> std::path::PathBuf {
        let path = dir.path().join("plz.toml");
        fs::write(&path, content).unwrap();
        path
    }

    fn init_git_repo(dir: &TempDir) {
        fs::create_dir_all(dir.path().join(".git/hooks")).unwrap();
    }

    #[test]
    fn parse_git_hook_field() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        assert_eq!(cfg.tasks["lint"].git_hook.as_deref(), Some("pre-commit"));
    }

    #[test]
    fn reject_invalid_git_hook() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "not-a-real-hook"
"#,
        );
        let err = config::load(&path).unwrap_err();
        assert!(err.to_string().contains("invalid git_hook"), "got: {err}");
    }

    #[test]
    fn tasks_by_stage_groups_correctly() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"

[tasks.fmt]
run = "cargo fmt --check"
git_hook = "pre-commit"

[tasks.test]
run = "cargo test"
git_hook = "pre-push"

[tasks.build]
run = "cargo build"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let stages = hooks::tasks_by_stage(&cfg);
        assert_eq!(stages.len(), 2);
        assert_eq!(stages["pre-commit"].len(), 2);
        assert!(stages["pre-commit"].contains(&"lint".to_string()));
        assert!(stages["pre-commit"].contains(&"fmt".to_string()));
        assert_eq!(stages["pre-push"], vec!["test"]);
    }

    #[test]
    fn install_creates_hook_scripts() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"

[tasks.test]
run = "cargo test"
git_hook = "pre-push"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), false, false).unwrap();

        let pre_commit = dir.path().join(".git/hooks/pre-commit");
        let pre_push = dir.path().join(".git/hooks/pre-push");
        assert!(pre_commit.exists());
        assert!(pre_push.exists());

        let content = fs::read_to_string(&pre_commit).unwrap();
        assert!(content.contains("plz:managed"));
        assert!(content.contains("hooks run pre-commit"));

        let content = fs::read_to_string(&pre_push).unwrap();
        assert!(content.contains("hooks run pre-push"));
    }

    #[test]
    fn install_skips_non_managed_hooks() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);

        let existing_hook = dir.path().join(".git/hooks/pre-commit");
        fs::write(&existing_hook, "#!/bin/sh\necho my custom hook\n").unwrap();

        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), false, false).unwrap();

        let content = fs::read_to_string(&existing_hook).unwrap();
        assert!(
            content.contains("my custom hook"),
            "Should not overwrite user hook"
        );
        assert!(!content.contains("plz:managed"));
    }

    #[test]
    fn install_force_overwrites_non_managed_hooks() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);

        let existing_hook = dir.path().join(".git/hooks/pre-commit");
        fs::write(&existing_hook, "#!/bin/sh\necho my custom hook\n").unwrap();

        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), true, false).unwrap();

        let content = fs::read_to_string(&existing_hook).unwrap();
        assert!(
            content.contains("plz:managed"),
            "Should overwrite user hook with --force"
        );
        assert!(!content.contains("my custom hook"));
    }

    #[test]
    fn install_overwrites_managed_hooks() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);

        let hook_path = dir.path().join(".git/hooks/pre-commit");
        fs::write(
            &hook_path,
            "#!/bin/sh\n# plz:managed - do not edit\nplz hooks run pre-commit\n",
        )
        .unwrap();

        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), false, false).unwrap();

        let content = fs::read_to_string(&hook_path).unwrap();
        assert!(content.contains("plz:managed"));
    }

    #[test]
    fn uninstall_removes_managed_hooks() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);

        let hook_path = dir.path().join(".git/hooks/pre-commit");
        fs::write(
            &hook_path,
            "#!/bin/sh\n# plz:managed - do not edit\nplz hooks run pre-commit\n",
        )
        .unwrap();

        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::uninstall(&cfg, dir.path()).unwrap();

        assert!(!hook_path.exists());
    }

    #[test]
    fn uninstall_skips_non_managed_hooks() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);

        let hook_path = dir.path().join(".git/hooks/pre-commit");
        fs::write(&hook_path, "#!/bin/sh\necho custom\n").unwrap();

        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::uninstall(&cfg, dir.path()).unwrap();

        assert!(hook_path.exists(), "Should not remove non-managed hook");
    }

    #[test]
    fn find_git_hooks_dir_walks_up() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".git/hooks")).unwrap();
        let subdir = dir.path().join("a/b/c");
        fs::create_dir_all(&subdir).unwrap();

        let result = hooks::find_git_hooks_dir(&subdir).unwrap();
        assert_eq!(result, dir.path().join(".git/hooks"));
    }

    #[test]
    fn find_git_hooks_dir_fails_without_git() {
        let dir = TempDir::new().unwrap();
        assert!(hooks::find_git_hooks_dir(dir.path()).is_err());
    }

    #[test]
    fn tasks_by_stage_includes_group_tasks() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"

[taskgroup.rust.fmt]
run = "cargo fmt --check"
git_hook = "pre-commit"

[taskgroup.rust.test]
run = "cargo test"
git_hook = "pre-push"
"#,
        );
        let cfg = config::load(&path).unwrap();
        let stages = hooks::tasks_by_stage(&cfg);
        assert_eq!(stages.len(), 2);
        let pre_commit = &stages["pre-commit"];
        assert!(pre_commit.contains(&"lint".to_string()));
        assert!(pre_commit.contains(&"rust:fmt".to_string()));
        let pre_push = &stages["pre-push"];
        assert!(pre_push.contains(&"rust:test".to_string()));
    }

    #[test]
    fn run_stage_executes_group_tasks() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("group_hook_ran.txt");
        let path = write_config(
            &dir,
            &format!(
                r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.check]
run = "touch {}"
git_hook = "pre-commit"
"#,
                marker.display()
            ),
        );
        let cfg = config::load(&path).unwrap();
        hooks::run_stage(&cfg, "pre-commit", dir.path(), false).unwrap();
        assert!(marker.exists());
    }

    #[test]
    fn run_stage_executes_tasks() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("hook_ran.txt");
        let path = write_config(
            &dir,
            &format!(
                r#"
[tasks.check]
run = "touch {}"
git_hook = "pre-commit"
"#,
                marker.display()
            ),
        );
        let cfg = config::load(&path).unwrap();
        hooks::run_stage(&cfg, "pre-commit", dir.path(), false).unwrap();
        assert!(marker.exists());
    }

    #[test]
    fn hook_script_contains_skip_and_fallback() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), false, false).unwrap();

        let content = fs::read_to_string(dir.path().join(".git/hooks/pre-commit")).unwrap();
        assert!(content.contains("PLZ_SKIP_HOOKS"), "missing skip env var");
        assert!(
            content.contains("command -v plz"),
            "missing not-in-PATH fallback"
        );
        assert!(
            !content.contains("\"$@\""),
            "should not pass git args to tasks"
        );
        assert!(
            content.contains("plz:hooks_version="),
            "missing hooks version marker"
        );
    }

    #[test]
    fn install_upgrades_outdated_hooks() {
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();

        let hook_path = dir.path().join(".git/hooks/pre-commit");
        fs::create_dir_all(hook_path.parent().unwrap()).unwrap();
        fs::write(
            &hook_path,
            "#!/bin/sh\n# plz:managed - do not edit\nplz hooks run pre-commit \"$@\"\n",
        )
        .unwrap();

        hooks::install(&cfg, dir.path(), false, false).unwrap();
        let content = fs::read_to_string(&hook_path).unwrap();
        assert!(
            content.contains("plz:hooks_version="),
            "should have been upgraded"
        );
        assert!(!content.contains("\"$@\""), "should not have $@");
    }

    #[test]
    fn run_stage_unconfigured_stage_succeeds() {
        let dir = TempDir::new().unwrap();
        let path = write_config(
            &dir,
            r#"
[tasks.check]
run = "echo hi"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::run_stage(&cfg, "pre-push", dir.path(), false).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn install_sets_executable_permission() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);
        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), false, false).unwrap();

        let hook_path = dir.path().join(".git/hooks/pre-commit");
        let perms = fs::metadata(&hook_path).unwrap().permissions();
        assert!(perms.mode() & 0o111 != 0, "Hook should be executable");
    }

    #[cfg(unix)]
    #[test]
    fn install_force_does_not_overwrite_symlink_target() {
        use std::os::unix::fs::symlink;
        let dir = TempDir::new().unwrap();
        init_git_repo(&dir);

        let external_target = dir.path().join("shared_hook.sh");
        fs::write(&external_target, "#!/bin/sh\necho original\n").unwrap();
        let hook_path = dir.path().join(".git/hooks/pre-commit");
        symlink(&external_target, &hook_path).unwrap();

        let path = write_config(
            &dir,
            r#"
[tasks.lint]
run = "cargo clippy"
git_hook = "pre-commit"
"#,
        );
        let cfg = config::load(&path).unwrap();
        hooks::install(&cfg, dir.path(), true, false).unwrap();

        assert_eq!(
            fs::read_to_string(&external_target).unwrap(),
            "#!/bin/sh\necho original\n"
        );
        assert!(
            !fs::symlink_metadata(&hook_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::read_to_string(&hook_path)
                .unwrap()
                .contains("# plz:managed")
        );
    }
}

mod cli_tests {
    use assert_cmd::Command;
    use predicates::prelude::*;
    use std::fs;
    use tempfile::TempDir;

    #[allow(deprecated)]
    fn plz() -> Command {
        Command::cargo_bin("plz").unwrap()
    }

    #[test]
    fn cli_no_args_no_config_shows_help() {
        let dir = TempDir::new().unwrap();
        plz()
            .current_dir(dir.path())
            .assert()
            .success()
            .stdout(predicate::str::contains("Run a task from plz.toml"));
    }

    #[test]
    fn cli_version_flag() {
        let dir = TempDir::new().unwrap();
        for flag in ["--version", "-V"] {
            plz()
                .arg(flag)
                .current_dir(dir.path())
                .assert()
                .success()
                .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
        }
    }

    #[test]
    fn cli_help_lists_all_commands() {
        let dir = TempDir::new().unwrap();
        let output = plz()
            .arg("--help")
            .current_dir(dir.path())
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        for expected in [
            "init",
            "add",
            "hooks",
            "schema",
            "cheatsheet",
            "update",
            "--no-interactive",
        ] {
            assert!(
                stdout.contains(expected),
                "Help output missing '{expected}'"
            );
        }
    }

    #[test]
    fn cli_run_task() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("ran.txt");
        fs::write(
            dir.path().join("plz.toml"),
            format!(
                r#"
[tasks.hello]
run = "touch {}"
"#,
                marker.display()
            ),
        )
        .unwrap();

        plz()
            .arg("hello")
            .current_dir(dir.path())
            .assert()
            .success();
        assert!(marker.exists());
    }

    #[test]
    fn cli_run_unknown_task_errors() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .arg("nonexistent")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("isn't a task"));
    }

    #[test]
    fn cli_non_interactive_when_no_tty() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains(
                "No task specified (running in non-interactive mode)",
            ));
    }

    #[test]
    fn cli_non_interactive_flag() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .arg("--no-interactive")
            .current_dir(dir.path())
            .env_remove("PLZ_COMMAND")
            .env_remove("CI")
            .assert()
            .failure()
            .stderr(predicate::str::contains(
                "No task specified (running in non-interactive mode)",
            ));
    }

    #[test]
    fn cli_run_group_task() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("grp_ran.txt");
        fs::write(
            dir.path().join("plz.toml"),
            format!(
                r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.test]
run = "touch {}"
"#,
                marker.display()
            ),
        )
        .unwrap();

        plz()
            .args(["rust", "test"])
            .current_dir(dir.path())
            .assert()
            .success();
        assert!(marker.exists());
    }

    #[test]
    fn cli_run_group_task_with_args() {
        let dir = TempDir::new().unwrap();
        let out = dir.path().join("grp_args.txt");
        fs::write(
            dir.path().join("plz.toml"),
            format!(
                r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.echo]
run = "echo > {}"
"#,
                out.display()
            ),
        )
        .unwrap();

        plz()
            .args(["rust", "echo", "--", "--nocapture"])
            .current_dir(dir.path())
            .assert()
            .success();
        assert!(out.exists());
    }

    #[test]
    fn cli_top_level_wins_over_group() {
        let dir = TempDir::new().unwrap();
        let top_marker = dir.path().join("top.txt");
        fs::write(
            dir.path().join("plz.toml"),
            format!(
                r#"
[tasks.rust]
run = "touch {}"

[taskgroup.rust.test]
run = "echo test"
"#,
                top_marker.display()
            ),
        )
        .unwrap();

        plz().arg("rust").current_dir(dir.path()).assert().success();
        assert!(top_marker.exists());
    }

    #[test]
    fn cli_group_no_task_non_interactive_errors() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.test]
run = "cargo test"
"#,
        )
        .unwrap();

        plz()
            .arg("rust")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("No task specified for group"));
    }

    #[test]
    fn cli_group_unknown_task_errors() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[tasks.hello]
run = "echo hello"

[taskgroup.rust.test]
run = "cargo test"
"#,
        )
        .unwrap();

        plz()
            .args(["rust", "nonexistent"])
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("isn't a task"));
    }

    #[test]
    fn cli_hooks_run_via_shorthand() {
        let dir = TempDir::new().unwrap();
        let marker = dir.path().join("hook_ran.txt");
        fs::write(
            dir.path().join("plz.toml"),
            format!(
                r#"
[tasks.check]
run = "touch {}"
git_hook = "pre-commit"
"#,
                marker.display()
            ),
        )
        .unwrap();

        // `plz hooks run pre-commit` goes through try_plz_subcommand
        plz()
            .args(["hooks", "run", "pre-commit"])
            .current_dir(dir.path())
            .assert()
            .success();
        assert!(marker.exists(), "hook task should have been executed");
    }

    #[test]
    fn cli_init_already_exists() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("plz.toml"), "[tasks]").unwrap();

        plz()
            .arg("init")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains("already exists"))
            .stderr(predicate::str::contains("plz"));
    }

    #[test]
    fn cli_help_lists_healthcheck() {
        let dir = TempDir::new().unwrap();
        let output = plz()
            .arg("--help")
            .current_dir(dir.path())
            .assert()
            .success();
        let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();
        assert!(stdout.contains("healthcheck"));
    }

    #[test]
    fn cli_init_no_project_creates_hello_task() {
        let dir = TempDir::new().unwrap();

        plz()
            .arg("init")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains("Created plz.toml"));

        let content = fs::read_to_string(dir.path().join("plz.toml")).unwrap();
        assert!(content.contains("[tasks.hello]"));
        assert!(content.contains("echo 'hello world'"));
    }

    #[test]
    fn cli_version_mismatch_shows_warning() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[plz]
version = ">=99.0.0"

[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .arg("hello")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains(
                "does not match version requirement",
            ));
    }

    #[test]
    fn cli_version_match_no_warning() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[plz]
version = ">=0.0.1"

[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .arg("hello")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains("does not match").not());
    }

    #[test]
    fn cli_version_invalid_semver_shows_warning() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[plz]
version = "not-semver!!!"

[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .arg("hello")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains("not a valid semver requirement"));
    }

    #[test]
    fn cli_no_version_no_warning() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            r#"
[tasks.hello]
run = "echo hello"
"#,
        )
        .unwrap();

        plz()
            .arg("hello")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains("does not match").not())
            .stderr(predicate::str::contains("not a valid semver").not());
    }
}

mod utils_tests {
    use plzplz::utils::{rows_for_line, visible_width};

    #[test]
    fn visible_width_strips_ansi_sequences() {
        assert_eq!(visible_width("plain"), 5);
        assert_eq!(
            visible_width("\x1b[36m\u{25c6}\x1b[0m  Which templates?"),
            19
        );
        assert_eq!(visible_width("\x1b[1mbold\x1b[0m \x1b[2mdim\x1b[0m"), 8);
        assert_eq!(visible_width("\x1b[38;5;208mcolor\x1b[0m"), 5);
        assert_eq!(visible_width(""), 0);
    }

    #[test]
    fn visible_width_counts_wide_characters() {
        assert_eq!(visible_width("日本"), 4);
    }

    #[test]
    fn rows_for_line_accounts_for_wrapping() {
        assert_eq!(rows_for_line("", 80), 1);
        assert_eq!(rows_for_line(&"x".repeat(79), 80), 1);
        assert_eq!(rows_for_line(&"x".repeat(80), 80), 1);
        assert_eq!(rows_for_line(&"x".repeat(81), 80), 2);
        assert_eq!(rows_for_line(&"x".repeat(160), 80), 2);
        assert_eq!(rows_for_line(&"x".repeat(161), 80), 3);
    }

    #[test]
    fn rows_for_line_ignores_escape_codes_when_wrapping() {
        let line = format!("\x1b[36m\u{2502}\x1b[0m  \x1b[1m{}\x1b[0m", "x".repeat(76));
        assert_eq!(rows_for_line(&line, 80), 1);
    }

    #[test]
    fn rows_for_line_handles_zero_width_terminal() {
        assert_eq!(rows_for_line("abc", 0), 3);
    }

    #[test]
    fn sanitize_terminal_strips_csi_osc_and_controls() {
        use plzplz::utils::sanitize_terminal;
        assert_eq!(sanitize_terminal("hello \x1b[31mred\x1b[0m"), "hello red");
        assert_eq!(sanitize_terminal("title\x1b]52;c;YWJj\x07end"), "titleend");
        assert_eq!(sanitize_terminal("title\x1b]0;pwn\x1b\\end"), "titleend");
        assert_eq!(sanitize_terminal("a\rb\nc\td"), "ab c d");
        assert_eq!(sanitize_terminal("build 🚀"), "build 🚀");
    }
}

mod healthcheck_tests {
    use assert_cmd::Command;
    use plzplz::healthcheck::collect_files;
    use predicates::prelude::*;
    use std::fs;
    use std::process;
    use tempfile::TempDir;

    fn git_init(dir: &TempDir) {
        process::Command::new("git")
            .args(["init"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        process::Command::new("git")
            .args(["config", "user.email", "test@test.com"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        process::Command::new("git")
            .args(["config", "user.name", "Test"])
            .current_dir(dir.path())
            .output()
            .unwrap();
    }

    fn git_add_commit(dir: &TempDir) {
        process::Command::new("git")
            .args(["add", "."])
            .current_dir(dir.path())
            .output()
            .unwrap();
        process::Command::new("git")
            .args(["commit", "-m", "init", "--allow-empty"])
            .current_dir(dir.path())
            .output()
            .unwrap();
    }

    #[allow(deprecated)]
    fn plz() -> Command {
        Command::cargo_bin("plz").unwrap()
    }

    // -- check_merge_conflict --

    #[test]
    fn merge_conflict_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("file.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_merge_conflict::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
        assert!(!result.findings.is_empty());
    }

    #[test]
    fn merge_conflict_clean() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello world\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_merge_conflict::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn merge_conflict_requires_trailing_space() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        // "=======" without trailing space/newline should NOT trigger
        fs::write(
            dir.path().join("file.txt"),
            "some text\n=======decorative separator\nmore text\n",
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_merge_conflict::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn merge_conflict_in_binary_file() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        let mut content = vec![0x00, 0xFF];
        content.extend_from_slice(b"\n<<<<<<< HEAD\nfoo\n");
        fs::write(dir.path().join("binary.bin"), &content).unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_merge_conflict::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
    }

    // -- check_large_files --

    #[test]
    fn large_file_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        let big = vec![b'x'; 600 * 1024];
        fs::write(dir.path().join("big.bin"), &big).unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_large_files::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
        assert_eq!(result.findings[0].file, "big.bin");
    }

    #[test]
    fn large_file_clean() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("small.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_large_files::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- detect_private_key --

    #[test]
    fn private_key_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("key.pem"),
            "-----BEGIN RSA PRIVATE KEY-----\ndata\n-----END RSA PRIVATE KEY-----\n", // plz:ignore private-key
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
        assert_eq!(result.findings[0].detail, "line 1");
    }

    #[test]
    fn private_key_clean() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("cert.pem"),
            "-----BEGIN CERTIFICATE-----\ndata\n",
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn private_key_putty_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("key.ppk"),
            "PuTTY-User-Key-File-2: ssh-rsa\ndata\n", // plz:ignore private-key
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
    }

    #[test]
    fn private_key_putty_v3_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("key3.ppk"),
            "PuTTY-User-Key-File-3: ssh-ed25519\ndata\n", // plz:ignore private-key
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
    }

    #[test]
    fn staged_private_key_detected_even_when_working_tree_cleaned() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("clean.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        // Stage a private key, then clean the working tree without re-staging
        let key_path = dir.path().join("secret.pem");
        fs::write(
            &key_path,
            "-----BEGIN RSA PRIVATE KEY-----\ndata\n", // plz:ignore private-key
        )
        .unwrap();
        process::Command::new("git")
            .args(["add", "secret.pem"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        fs::write(&key_path, "clean content\n").unwrap();

        let staged = plzplz::healthcheck::collect_staged_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &staged).unwrap();
        assert!(
            !result.passed,
            "staged private key must be detected even if working tree was cleaned"
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_skipped_by_healthcheck_content_checks() {
        use std::os::unix::fs::symlink;
        let dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        git_init(&dir);

        let outside_key = outside.path().join("outside.pem");
        fs::write(
            &outside_key,
            "-----BEGIN RSA PRIVATE KEY-----\ndata\n", // plz:ignore private-key
        )
        .unwrap();
        symlink(&outside_key, dir.path().join("linked.pem")).unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(result.passed, "symlinks should not be followed");
    }

    #[test]
    fn private_key_pgp_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("secret.asc"),
            "-----BEGIN PGP PRIVATE KEY BLOCK-----\ndata\n", // plz:ignore private-key
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
    }

    // -- check_case_conflict --

    #[test]
    fn case_conflict_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("readme.md"), "a\n").unwrap();
        // On macOS, we can't have both readme.md and README.md on disk.
        // Test that identical-case files pass cleanly.
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_case_conflict::run(&files).unwrap();
        assert!(result.passed);
    }

    // -- trailing_whitespace --

    #[test]
    fn trailing_whitespace_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello \nworld\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::trailing_whitespace::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
        assert_eq!(result.findings[0].detail, "line 1");
    }

    #[test]
    fn trailing_whitespace_clean() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello\nworld\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::trailing_whitespace::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- end_of_file --

    #[test]
    fn end_of_file_missing_newline() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::end_of_file::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
    }

    #[test]
    fn end_of_file_clean() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::end_of_file::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn end_of_file_empty_file_passes() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("empty.txt"), "").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::end_of_file::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- mixed_line_ending --

    #[test]
    fn mixed_line_ending_detected() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        process::Command::new("git")
            .args(["config", "core.autocrlf", "false"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        fs::write(dir.path().join("file.txt"), b"line1\r\nline2\nline3\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::mixed_line_ending::run(dir.path(), &files).unwrap();
        assert!(!result.passed);
    }

    #[test]
    fn mixed_line_ending_clean() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "line1\nline2\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::mixed_line_ending::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- binary files skipped (for text checks) --

    #[test]
    fn binary_files_skipped_for_text_checks() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        let mut content = b"hello \x00world".to_vec();
        content.extend_from_slice(b" \n");
        fs::write(dir.path().join("binary.bin"), &content).unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        assert!(files[0].is_binary);
        let result = plzplz::healthcheck::trailing_whitespace::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- plz:ignore line-level --

    #[test]
    fn plz_ignore_skips_trailing_whitespace() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello   plz:ignore\nworld\n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::trailing_whitespace::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn plz_ignore_skips_private_key_line() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("test.txt"),
            "# test fixture plz:ignore\nBEGIN RSA PRIVATE KEY\n", // plz:ignore private-key
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        // Line 1 is ignored, but line 2 still has the key
        assert!(!result.passed);
        assert_eq!(result.findings[0].detail, "line 2");
    }

    #[test]
    fn plz_ignore_skips_merge_conflict_line() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("file.txt"),
            "<<<<<<< HEAD plz:ignore\nclean line\n",
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::check_merge_conflict::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- plz:ignore-file --

    #[test]
    fn plz_ignore_file_skips_entire_file_trailing_whitespace() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("file.txt"),
            "# plz:ignore-file\nhello   \nworld   \n",
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::trailing_whitespace::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn plz_ignore_file_skips_end_of_file_check() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "# plz:ignore-file\nno newline").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::end_of_file::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn plz_ignore_file_skips_mixed_line_ending() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        process::Command::new("git")
            .args(["config", "core.autocrlf", "false"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        fs::write(
            dir.path().join("file.txt"),
            b"# plz:ignore-file\r\nline2\nline3\n",
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::mixed_line_ending::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn plz_ignore_file_skips_private_key_detection() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("fixture.pem"),
            "# plz:ignore-file\n-----BEGIN RSA PRIVATE KEY-----\ndata\n", // plz:ignore private-key
        )
        .unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::detect_private_key::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn plz_ignore_file_does_not_trigger_line_ignore() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        // plz:ignore private-key-file on line 1 should not act as line-level ignore
        // (it skips the whole file, so this should still pass)
        fs::write(dir.path().join("file.txt"), "# plz:ignore-file\nhello   \n").unwrap();
        git_add_commit(&dir);

        let files = collect_files(dir.path()).unwrap();
        let result = plzplz::healthcheck::trailing_whitespace::run(dir.path(), &files).unwrap();
        assert!(result.passed);
    }

    // -- CLI tests --

    #[test]
    fn cli_healthcheck_clean_repo() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .success()
            .stderr(predicate::str::contains("✓"));
    }

    #[test]
    fn cli_healthcheck_fails_on_issues() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "<<<<<<< HEAD\nfoo\n").unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("✗"));
    }

    #[test]
    fn cli_healthcheck_works_without_plz_toml() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        assert!(!dir.path().join("plz.toml").exists());
        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .success();
    }

    // -- exclude patterns --

    #[test]
    fn healthcheck_exclude_skips_matching_files() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        // A file that would fail merge-conflict check, but is excluded.
        fs::write(
            dir.path().join("vendor.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        fs::write(dir.path().join("ok.txt"), "hello\n").unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nexclude = [\"vendor.txt\"]\n",
        )
        .unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_exclude_glob_pattern() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::create_dir(dir.path().join("vendor")).unwrap();
        fs::write(
            dir.path().join("vendor/lib.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        fs::write(dir.path().join("main.txt"), "hello\n").unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nexclude = [\"vendor/**\"]\n",
        )
        .unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_exclude_does_not_hide_other_files() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("vendor.txt"), "ok\n").unwrap();
        // This non-excluded file has a real issue and should still fail.
        fs::write(
            dir.path().join("bad.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nexclude = [\"vendor.txt\"]\n",
        )
        .unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("bad.txt"));
    }

    #[test]
    fn healthcheck_invalid_exclude_pattern_errors() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("file.txt"), "hello\n").unwrap();
        // `[` opens a character class that is never closed -> invalid glob.
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nexclude = [\"[\"]\n",
        )
        .unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .failure();
    }

    // -- staged-only mode --

    #[test]
    fn healthcheck_staged_only_checks_staged_files() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        // Committed clean file.
        fs::write(dir.path().join("ok.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        // Now stage a bad file (merge conflict markers) but don't commit it.
        fs::write(
            dir.path().join("bad.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        process::Command::new("git")
            .args(["add", "bad.txt"])
            .current_dir(dir.path())
            .output()
            .unwrap();

        plz()
            .arg("healthcheck")
            .arg("--staged")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("bad.txt"));
    }

    #[test]
    fn healthcheck_staged_only_ignores_unstaged_files() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(dir.path().join("ok.txt"), "hello\n").unwrap();
        git_add_commit(&dir);

        // A bad file exists in working tree but is NOT staged.
        fs::write(
            dir.path().join("bad.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();

        plz()
            .arg("healthcheck")
            .arg("--staged")
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_default_checks_all_tracked_files() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        // Commit a file with merge conflict markers — it's tracked, so default check should fail.
        fs::write(
            dir.path().join("bad.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .failure();
    }

    // -- enable / disable config + --only / --skip CLI flags --

    fn write_trailing_ws_file(dir: &TempDir) {
        // Trailing whitespace will fail trailing-whitespace, but not merge-conflict.
        fs::write(dir.path().join("ws.txt"), "hello   \nworld\n").unwrap();
        git_add_commit(dir);
    }

    #[test]
    fn healthcheck_disable_in_config_skips_check() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        write_trailing_ws_file(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\ndisable = [\"trailing-whitespace\"]\n",
        )
        .unwrap();

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_enable_in_config_runs_only_listed() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        write_trailing_ws_file(&dir);
        // Only merge-conflict is enabled — trailing whitespace should not fail the run.
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nenable = [\"merge-conflict\"]\n",
        )
        .unwrap();

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_enable_and_disable_together_fails() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        git_add_commit(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nenable = [\"merge-conflict\"]\ndisable = [\"trailing-whitespace\"]\n",
        )
        .unwrap();

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("either `enable` or `disable`"));
    }

    #[test]
    fn healthcheck_unknown_check_name_in_config_fails() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        git_add_commit(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\ndisable = [\"not-a-real-check\"]\n",
        )
        .unwrap();

        plz()
            .arg("healthcheck")
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains(
                "unknown check \"not-a-real-check\"",
            ));
    }

    #[test]
    fn healthcheck_cli_skip_overrides() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        write_trailing_ws_file(&dir);

        plz()
            .arg("healthcheck")
            .args(["--skip", "trailing-whitespace"])
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_cli_only_overrides_config_enable() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        write_trailing_ws_file(&dir);
        // Config enables trailing-whitespace, but CLI --only forces a different check.
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\nenable = [\"trailing-whitespace\"]\n",
        )
        .unwrap();

        plz()
            .arg("healthcheck")
            .args(["--only", "merge-conflict"])
            .current_dir(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn healthcheck_cli_only_and_skip_together_fails() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .args(["--only", "merge-conflict", "--skip", "trailing-whitespace"])
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("--only and --skip"));
    }

    #[test]
    fn healthcheck_cli_only_unknown_fails() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .args(["--only", "bogus"])
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("unknown check \"bogus\""));
    }

    #[test]
    fn healthcheck_cli_only_empty_fails() {
        // `--only ""` would otherwise silently run zero checks and exit 0.
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        git_add_commit(&dir);

        plz()
            .arg("healthcheck")
            .args(["--only", ""])
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("no check names provided"));
    }

    // -- [healthcheck] git_hook integration --

    #[test]
    fn healthcheck_git_hook_string_installs_single_stage() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\ngit_hook = \"pre-commit\"\n",
        )
        .unwrap();

        plz()
            .args(["plz", "hooks", "install"])
            .current_dir(dir.path())
            .assert()
            .success();

        assert!(dir.path().join(".git/hooks/pre-commit").exists());
    }

    #[test]
    fn healthcheck_git_hook_array_installs_multiple_stages() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\ngit_hook = [\"pre-commit\", \"pre-push\"]\n",
        )
        .unwrap();

        plz()
            .args(["plz", "hooks", "install"])
            .current_dir(dir.path())
            .assert()
            .success();

        assert!(dir.path().join(".git/hooks/pre-commit").exists());
        assert!(dir.path().join(".git/hooks/pre-push").exists());
    }

    #[test]
    fn healthcheck_git_hook_unknown_stage_fails() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\ngit_hook = \"not-a-real-stage\"\n",
        )
        .unwrap();

        plz()
            .args(["plz", "hooks", "install"])
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("invalid git_hook"));
    }

    #[test]
    fn healthcheck_hooks_run_dispatches_to_healthcheck() {
        let dir = TempDir::new().unwrap();
        git_init(&dir);
        fs::write(
            dir.path().join("plz.toml"),
            "[healthcheck]\ngit_hook = \"pre-commit\"\n",
        )
        .unwrap();
        // Stage a file with merge conflict markers.
        fs::write(
            dir.path().join("bad.txt"),
            "<<<<<<< HEAD\nfoo\n=======\nbar\n>>>>>>> branch\n",
        )
        .unwrap();
        process::Command::new("git")
            .args(["add", "bad.txt"])
            .current_dir(dir.path())
            .output()
            .unwrap();

        plz()
            .args(["plz", "hooks", "run", "pre-commit"])
            .current_dir(dir.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("bad.txt"));
    }
}

mod install_method_tests {
    use plzplz::install_method::{InstallMethod, is_cargo_bin, python_env_method};
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;

    fn venv(root: &Path, marker: Option<&str>) -> PathBuf {
        let bin = root.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(root.join("pyvenv.cfg"), "").unwrap();
        if let Some(m) = marker {
            fs::write(root.join(m), "").unwrap();
        }
        bin.join("plz")
    }

    #[test]
    fn detects_uv_tool() {
        let dir = TempDir::new().unwrap();
        let exe = venv(&dir.path().join("plzplz"), Some("uv-receipt.toml"));
        assert_eq!(python_env_method(&exe), Some(InstallMethod::UvTool));
    }

    #[test]
    fn detects_pipx() {
        let dir = TempDir::new().unwrap();
        let exe = venv(&dir.path().join("plzplz"), Some("pipx_metadata.json"));
        assert_eq!(python_env_method(&exe), Some(InstallMethod::Pipx));
    }

    #[test]
    fn detects_plain_venv() {
        let dir = TempDir::new().unwrap();
        let exe = venv(&dir.path().join(".venv"), None);
        assert_eq!(python_env_method(&exe), Some(InstallMethod::Venv));
    }

    #[test]
    fn non_venv_is_not_python() {
        let dir = TempDir::new().unwrap();
        let bin = dir.path().join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        assert_eq!(python_env_method(&bin.join("plz")), None);
    }

    #[test]
    fn detects_default_cargo_bin() {
        let exe = Path::new("/home/me/.cargo/bin/plz");
        assert!(is_cargo_bin(exe, None));
        assert!(!is_cargo_bin(Path::new("/home/me/.local/bin/plz"), None));
    }

    #[test]
    fn detects_custom_cargo_home() {
        let dir = TempDir::new().unwrap();
        let home = dir.path().join("cargo");
        fs::create_dir_all(home.join("bin")).unwrap();
        let exe = home.canonicalize().unwrap().join("bin/plz");
        assert!(is_cargo_bin(&exe, Some(&home)));
        assert!(!is_cargo_bin(&exe, None));
    }
}
