use crate::config::{FailHook, PlzConfig, Task};
use anyhow::{Result, bail};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

type CompletedDeps = Rc<RefCell<HashSet<String>>>;

fn new_completed_deps() -> CompletedDeps {
    Rc::new(RefCell::new(HashSet::new()))
}

enum TaskRef {
    TopLevel(String),
    Group(String, String),
}

fn parse_task_ref(cmd: &str) -> Option<TaskRef> {
    let ref_name = cmd.strip_prefix("plz:")?;
    match ref_name.split_once(':') {
        Some((group, task)) => Some(TaskRef::Group(group.into(), task.into())),
        None => Some(TaskRef::TopLevel(ref_name.into())),
    }
}

fn resolve_task_ref<'a>(config: &'a PlzConfig, task_ref: &TaskRef) -> Result<(&'a Task, String)> {
    match task_ref {
        TaskRef::TopLevel(name) => {
            let task = config.tasks.get(name.as_str()).ok_or_else(|| {
                anyhow::anyhow!("\"{name}\" isn't a task. Run `plz` to see all commands.")
            })?;
            Ok((task, name.clone()))
        }
        TaskRef::Group(group, task_name) => {
            let task = config.get_group_task(group, task_name).ok_or_else(|| {
                anyhow::anyhow!(
                    "\"{group}:{task_name}\" isn't a task. Run `plz {group}` to see group tasks."
                )
            })?;
            Ok((task, format!("{group}:{task_name}")))
        }
    }
}

pub fn run_task(
    config: &PlzConfig,
    task_name: &str,
    base_dir: &Path,
    interactive: bool,
) -> Result<()> {
    let task = config.tasks.get(task_name).ok_or_else(|| {
        anyhow::anyhow!("\"{task_name}\" isn't a task. Run `plz` to see all commands.")
    })?;
    run_task_core(
        config,
        task,
        task_name,
        base_dir,
        interactive,
        true,
        &[],
        &new_completed_deps(),
        &HashSet::new(),
    )
}

pub fn run_task_with_args(
    config: &PlzConfig,
    task_name: &str,
    base_dir: &Path,
    interactive: bool,
    extra_args: &[String],
) -> Result<()> {
    let task = config.tasks.get(task_name).ok_or_else(|| {
        anyhow::anyhow!("\"{task_name}\" isn't a task. Run `plz` to see all commands.")
    })?;
    run_task_core(
        config,
        task,
        task_name,
        base_dir,
        interactive,
        true,
        extra_args,
        &new_completed_deps(),
        &HashSet::new(),
    )
}

pub fn run_group_task(
    config: &PlzConfig,
    group_name: &str,
    task_name: &str,
    base_dir: &Path,
    interactive: bool,
) -> Result<()> {
    let task = config.get_group_task(group_name, task_name).ok_or_else(|| {
        anyhow::anyhow!(
            "\"{group_name}:{task_name}\" isn't a task. Run `plz {group_name}` to see group tasks."
        )
    })?;
    let display = format!("{group_name}:{task_name}");
    run_task_core(
        config,
        task,
        &display,
        base_dir,
        interactive,
        true,
        &[],
        &new_completed_deps(),
        &HashSet::new(),
    )
}

pub fn run_group_task_with_args(
    config: &PlzConfig,
    group_name: &str,
    task_name: &str,
    base_dir: &Path,
    interactive: bool,
    extra_args: &[String],
) -> Result<()> {
    let task = config.get_group_task(group_name, task_name).ok_or_else(|| {
        anyhow::anyhow!(
            "\"{group_name}:{task_name}\" isn't a task. Run `plz {group_name}` to see group tasks."
        )
    })?;
    let display = format!("{group_name}:{task_name}");
    run_task_core(
        config,
        task,
        &display,
        base_dir,
        interactive,
        true,
        extra_args,
        &new_completed_deps(),
        &HashSet::new(),
    )
}

fn run_dep_task(
    config: &PlzConfig,
    task_name: &str,
    base_dir: &Path,
    interactive: bool,
    completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    let task = config.tasks.get(task_name).ok_or_else(|| {
        anyhow::anyhow!("\"{task_name}\" isn't a task. Run `plz` to see all commands.")
    })?;
    run_task_core(
        config,
        task,
        task_name,
        base_dir,
        interactive,
        true,
        &[],
        completed,
        active_tasks,
    )
}

fn run_dep_group_task(
    config: &PlzConfig,
    group_name: &str,
    task_name: &str,
    base_dir: &Path,
    interactive: bool,
    completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    let task = config.get_group_task(group_name, task_name).ok_or_else(|| {
        anyhow::anyhow!(
            "\"{group_name}:{task_name}\" isn't a task. Run `plz {group_name}` to see group tasks."
        )
    })?;
    let display = format!("{group_name}:{task_name}");
    run_task_core(
        config,
        task,
        &display,
        base_dir,
        interactive,
        true,
        &[],
        completed,
        active_tasks,
    )
}

fn run_dependencies(
    config: &PlzConfig,
    task: &Task,
    base_dir: &Path,
    interactive: bool,
    completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    if let Some(ref deps) = task.depends {
        for dep in &deps.0 {
            if completed.borrow().contains(dep) {
                continue;
            }
            if let Some((group, task_name)) = dep.split_once('.') {
                run_dep_group_task(
                    config,
                    group,
                    task_name,
                    base_dir,
                    interactive,
                    completed,
                    active_tasks,
                )?;
            } else {
                run_dep_task(config, dep, base_dir, interactive, completed, active_tasks)?;
            }
            completed.borrow_mut().insert(dep.clone());
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_task_core(
    config: &PlzConfig,
    task: &Task,
    display_name: &str,
    base_dir: &Path,
    interactive: bool,
    run_hooks: bool,
    extra_args: &[String],
    completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    if active_tasks.contains(display_name) {
        bail!("Circular task reference: {display_name}");
    }
    let mut next_active = active_tasks.clone();
    next_active.insert(display_name.to_string());

    run_dependencies(config, task, base_dir, interactive, completed, &next_active)?;

    let work_dir = match &task.dir {
        Some(d) => base_dir.join(d),
        None => base_dir.to_path_buf(),
    };

    let wrap = |cmd: &str| -> String {
        match task.tool_env.as_deref() {
            Some("uv") if !cmd.starts_with("uv ") && !cmd.starts_with("uvx ") => {
                format!("uv run {cmd}")
            }
            Some("uvx") if !cmd.starts_with("uvx ") => format!("uvx {cmd}"),
            Some("pnpm") if !cmd.starts_with("pnpm ") && !cmd.starts_with("npx ") => {
                format!("pnpm exec {cmd}")
            }
            Some("npm") if !cmd.starts_with("npx ") && !cmd.starts_with("npm ") => {
                format!("npx {cmd}")
            }
            _ => cmd.to_string(),
        }
    };

    let result: Result<()> = (|| {
        if let Some(ref run) = task.run {
            if run.0.len() == 1 {
                let cmd = &run.0[0];
                // Resolve plz: refs before env wrapping so the referenced
                // task runs with its own env, not the referencer's
                if let Some(task_ref) = parse_task_ref(cmd) {
                    let (ref_task, display) = resolve_task_ref(config, &task_ref)?;
                    run_task_core(
                        config,
                        ref_task,
                        &display,
                        base_dir,
                        interactive,
                        true,
                        extra_args,
                        completed,
                        &next_active,
                    )?;
                } else {
                    let wrapped = if extra_args.is_empty() {
                        wrap(cmd)
                    } else {
                        let args_str = shlex::try_join(extra_args.iter().map(|s| s.as_str()))
                            .map_err(|e| anyhow::anyhow!("Failed to escape arguments: {e}"))?;
                        format!("{} {args_str}", wrap(cmd))
                    };
                    exec_shell(&wrapped, &work_dir)?;
                }
            } else {
                run_serial_commands(
                    config,
                    &run.0,
                    &wrap,
                    &work_dir,
                    base_dir,
                    interactive,
                    completed,
                    &next_active,
                )?;
            }
        }

        if let Some(ref cmds) = task.run_serial {
            run_serial_commands(
                config,
                cmds,
                &wrap,
                &work_dir,
                base_dir,
                interactive,
                completed,
                &next_active,
            )?;
        }

        if let Some(ref cmds) = task.run_parallel {
            run_parallel_commands(
                config,
                cmds,
                &wrap,
                &work_dir,
                base_dir,
                interactive,
                completed,
                &next_active,
            )?;
        }

        Ok(())
    })();

    if run_hooks {
        if let Err(ref e) = result
            && let Some(ref hook) = task.fail_hook
        {
            if handle_fail_hook(hook, e, &work_dir, task.tool_env.as_deref(), interactive)? {
                return Ok(());
            }
        }
    }

    if result.is_err() { result } else { Ok(()) }
}

fn run_ref_task(
    config: &PlzConfig,
    task_ref: &TaskRef,
    base_dir: &Path,
    interactive: bool,
    run_hooks: bool,
    completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    let (task, display) = resolve_task_ref(config, task_ref)?;
    run_task_core(
        config,
        task,
        &display,
        base_dir,
        interactive,
        run_hooks,
        &[],
        completed,
        active_tasks,
    )
}

fn exec_shell(cmd: &str, work_dir: &Path) -> Result<()> {
    eprintln!("→ {cmd}");
    let status = Command::new("/bin/sh")
        .arg("-c")
        .arg(cmd)
        .current_dir(work_dir)
        .env("PLZ_COMMAND", "1")
        .status()?;

    if !status.success() {
        bail!(
            "Command failed with exit code {}: {cmd}",
            status.code().unwrap_or(-1)
        );
    }
    Ok(())
}

struct DeferredFailure {
    name: String,
    error: anyhow::Error,
}

fn print_summary(results: &[(String, bool)]) {
    let total = results.len();
    let parts: Vec<String> = results
        .iter()
        .map(|(name, ok)| {
            if *ok {
                format!("\x1b[32m✓ {name}\x1b[0m")
            } else {
                format!("\x1b[31m✗ {name}\x1b[0m")
            }
        })
        .collect();
    eprintln!("\nRan {total} tasks: {}", parts.join("  "));
}

fn lookup_task_for_failure<'a>(config: &'a PlzConfig, name: &str) -> Option<&'a Task> {
    if let Some((group, task_name)) = name.split_once(':') {
        config.get_group_task(group, task_name)
    } else {
        config.tasks.get(name)
    }
}

/// Process deferred failures: run each task's fail_hook in succession,
/// asking "continue?" between unresolved ones.
fn handle_deferred_failures(
    config: &PlzConfig,
    failures: Vec<DeferredFailure>,
    base_dir: &Path,
    interactive: bool,
) -> Result<()> {
    for (i, failure) in failures.iter().enumerate() {
        let task = lookup_task_for_failure(config, &failure.name);
        let hook = task.and_then(|t| t.fail_hook.as_ref());

        if let Some(hook) = hook {
            let task_work_dir = task
                .and_then(|t| t.dir.as_ref())
                .map(|d| base_dir.join(d))
                .unwrap_or_else(|| base_dir.to_path_buf());
            let tool_env = task.and_then(|t| t.tool_env.as_deref());

            if handle_fail_hook(hook, &failure.error, &task_work_dir, tool_env, interactive)? {
                continue;
            }
        } else {
            eprintln!(
                "\n\x1b[31mTask failed:\x1b[0m {}: {}",
                failure.name, failure.error
            );
        }

        let has_more = i + 1 < failures.len();
        if interactive && has_more {
            let cont = cliclack::confirm("Continue to next task?")
                .initial_value(true)
                .interact()
                .unwrap_or(false);
            if !cont {
                bail!("Aborted");
            }
        }
    }

    bail!("One or more tasks failed");
}

#[allow(clippy::too_many_arguments)]
fn run_serial_commands(
    config: &PlzConfig,
    cmds: &[String],
    wrap: &dyn Fn(&str) -> String,
    work_dir: &Path,
    base_dir: &Path,
    interactive: bool,
    completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    let mut task_results: Vec<(String, bool)> = Vec::new();
    let mut failures: Vec<DeferredFailure> = Vec::new();

    for cmd in cmds {
        if let Some(task_ref) = parse_task_ref(cmd) {
            let display = match &task_ref {
                TaskRef::TopLevel(n) => n.clone(),
                TaskRef::Group(g, t) => format!("{g}:{t}"),
            };
            match run_ref_task(
                config,
                &task_ref,
                base_dir,
                interactive,
                false,
                completed,
                active_tasks,
            ) {
                Ok(()) => task_results.push((display, true)),
                Err(e) => {
                    task_results.push((display.clone(), false));
                    failures.push(DeferredFailure {
                        name: display,
                        error: e,
                    });
                }
            }
        } else {
            exec_shell(&wrap(cmd), work_dir)?;
        }
    }

    if !failures.is_empty() {
        if task_results.len() > 1 {
            print_summary(&task_results);
        }
        return handle_deferred_failures(config, failures, base_dir, interactive);
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_parallel_commands(
    config: &PlzConfig,
    cmds: &[String],
    wrap: &dyn Fn(&str) -> String,
    work_dir: &Path,
    base_dir: &Path,
    interactive: bool,
    _completed: &CompletedDeps,
    active_tasks: &HashSet<String>,
) -> Result<()> {
    let mut children = Vec::new();
    let mut plz_refs: Vec<TaskRef> = Vec::new();

    for cmd in cmds {
        if let Some(task_ref) = parse_task_ref(cmd) {
            plz_refs.push(task_ref);
        } else {
            let wrapped = wrap(cmd);
            eprintln!("→ {wrapped} &");
            let child = Command::new("/bin/sh")
                .arg("-c")
                .arg(&wrapped)
                .current_dir(work_dir)
                .env("PLZ_COMMAND", "1")
                .spawn()?;
            children.push((wrapped, child));
        }
    }

    let mut task_results: Vec<(String, bool)> = Vec::new();
    let mut failures: Vec<DeferredFailure> = Vec::new();

    // Run plz: refs concurrently in scoped threads. Each thread gets a fresh
    // CompletedDeps because Rc isn't Send and parallel branches are independent.
    let ref_outcomes: Vec<(String, Result<()>)> = std::thread::scope(|s| {
        let handles: Vec<_> = plz_refs
            .iter()
            .map(|task_ref| {
                let display = match task_ref {
                    TaskRef::TopLevel(n) => n.clone(),
                    TaskRef::Group(g, t) => format!("{g}:{t}"),
                };
                let handle = s.spawn(move || {
                    run_ref_task(
                        config,
                        task_ref,
                        base_dir,
                        interactive,
                        false,
                        &new_completed_deps(),
                        active_tasks,
                    )
                });
                (display, handle)
            })
            .collect();

        handles
            .into_iter()
            .map(|(display, handle)| match handle.join() {
                Ok(res) => (display, res),
                Err(_) => (
                    display.clone(),
                    Err(anyhow::anyhow!("Task \"{display}\" panicked")),
                ),
            })
            .collect()
    });

    for (display, res) in ref_outcomes {
        match res {
            Ok(()) => task_results.push((display, true)),
            Err(e) => {
                task_results.push((display.clone(), false));
                failures.push(DeferredFailure {
                    name: display,
                    error: e,
                });
            }
        }
    }

    for (cmd, mut child) in children {
        let status = child.wait()?;
        if !status.success() {
            task_results.push((cmd.clone(), false));
            failures.push(DeferredFailure {
                name: cmd.clone(),
                error: anyhow::anyhow!(
                    "Command failed with exit code {}: {cmd}",
                    status.code().unwrap_or(-1)
                ),
            });
        } else {
            task_results.push((cmd, true));
        }
    }

    if !failures.is_empty() {
        if task_results.len() > 1 {
            print_summary(&task_results);
        }
        return handle_deferred_failures(config, failures, base_dir, interactive);
    }

    Ok(())
}

/// Returns true if the fail hook resolved the failure (e.g. suggestion was taken and succeeded).
fn handle_fail_hook(
    hook: &FailHook,
    error: &anyhow::Error,
    work_dir: &Path,
    tool_env: Option<&str>,
    interactive: bool,
) -> Result<bool> {
    let wrap = |cmd: &str| -> String {
        match tool_env {
            Some("uv") if !cmd.starts_with("uv ") && !cmd.starts_with("uvx ") => {
                format!("uv run {cmd}")
            }
            Some("uvx") if !cmd.starts_with("uvx ") => format!("uvx {cmd}"),
            Some("pnpm") if !cmd.starts_with("pnpm ") && !cmd.starts_with("npx ") => {
                format!("pnpm exec {cmd}")
            }
            Some("npm") if !cmd.starts_with("npx ") && !cmd.starts_with("npm ") => {
                format!("npx {cmd}")
            }
            _ => cmd.to_string(),
        }
    };

    match hook {
        FailHook::Command(cmd) => {
            let wrapped = wrap(cmd);
            eprintln!("\n\x1b[31mTask failed:\x1b[0m {error}");
            eprintln!("Running fail hook: {wrapped}");
            let _ = exec_shell(&wrapped, work_dir);
        }
        FailHook::Message(msg) => {
            eprintln!("\n\x1b[31mTask failed:\x1b[0m {error}");
            eprintln!("⚠️  {msg}");
        }
        FailHook::Suggest { suggest_command } => {
            eprintln!("\n\x1b[31mTask failed:\x1b[0m {error}");
            if !interactive {
                eprintln!("\n\x1b[1;33m💡 Try this:\x1b[0m \x1b[1;36m{suggest_command}\x1b[0m\n");
            } else {
                let run_it: bool = cliclack::confirm(format!("💡 Try this: `{suggest_command}`?"))
                    .initial_value(true)
                    .interact()
                    .unwrap_or(false);
                if run_it {
                    if exec_shell(suggest_command, work_dir).is_ok() {
                        return Ok(true);
                    }
                    eprintln!("\x1b[31mFix command failed.\x1b[0m");
                }
            }
        }
    }
    Ok(false)
}
