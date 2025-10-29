use serde::Serialize;
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};
use tauri::{command, AppHandle, Emitter, State};

pub type Sessions = Arc<Mutex<HashMap<String, ShellSession>>>;
pub type PtyWriterState = Arc<Mutex<Option<Box<dyn Write + Send>>>>;

#[derive(Debug)]
pub struct ShellSession {
    child: Child,
    stdin: Arc<Mutex<ChildStdin>>,
    // reader threads are detached; we don't keep JoinHandles here.
}

#[derive(Serialize, Clone)]
pub struct ShellEvent {
    session_id: String,
    stream: String, // "stdout" or "stderr"
    payload: String,
}

#[command]
pub fn is_shell_running(sessions: State<'_, Sessions>, session_id: String) -> bool {
    let map = sessions.lock().unwrap();
    map.contains_key(&session_id)
}

#[command]
pub fn stop_shell(sessions: State<'_, Sessions>, session_id: String) -> Result<(), String> {
    let mut map = sessions.lock().unwrap();
    if let Some(mut session) = map.remove(&session_id) {
        // Try to kill the child process
        match session.child.kill() {
            Ok(_) => {
                // drop session to close stdin
                drop(session);
                Ok(())
            }
            Err(e) => Err(format!("Failed to kill process: {}", e)),
        }
    } else {
        Err("Session not found".into())
    }
}

/// Start a persistent PowerShell session with given session_id.
/// Emits "shell-output" events as { session_id, stream, payload }
#[command]
pub fn start_shell(
    app_handle: AppHandle,
    sessions: State<'_, Sessions>,
    session_id: String,
    _args: String
) -> Result<(), String> {
    println!("Starting shell");

    let mut map = sessions.lock().unwrap();
    // 如果 session 已存在 → kill 原进程并移除
    if let Some(mut old_session) = map.remove(&session_id) {
        let _ = old_session.child.kill();
        println!("Old session killed: {}", session_id);
    }

    // Spawn PowerShell. Use -NoExit to keep the shell alive.
    // Using -ExecutionPolicy Bypass for convenience; adjust if needed.
    // We will set output encoding to UTF8 after start.
    let mut child = Command::new("powershell")
        .arg("-NoLogo")
        .arg("-NoExit")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn powershell: {}", e))?;

    // Take stdin/stdout/stderr
    let stdin = child.stdin.take().ok_or("Failed to open stdin")?;
    let stdout = child.stdout.take().ok_or("Failed to open stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to open stderr")?;

    // Wrap stdin for shared use
    let stdin_arc = Arc::new(Mutex::new(stdin));

    // Insert session into map (store child and stdin)
    map.insert(
        session_id.clone(),
        ShellSession {
            child,
            stdin: stdin_arc.clone(),
        },
    );

    // We will spawn reader threads which own stdout/stderr handles.
    // Clone app handle for use in threads
    let app_for_stdout = app_handle.clone();
    let sid_out = session_id.clone();
    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line_res in reader.lines() {
            match line_res {
                Ok(line) => {
                    let ev = ShellEvent {
                        session_id: sid_out.clone(),
                        stream: "stdout".to_string(),
                        payload: line,
                    };
                    println!("stdout:{}", ev.payload.to_string());
                    // ignore result
                    let _ = app_for_stdout.emit_to("MEKs-Embedded-Kommand", "shell-output", ev);
                }
                Err(_) => break,
            }
        }
        // stdout closed -> emit session-closed maybe
        let _ = app_for_stdout.emit_to("MEKs-Embedded-Kommand", "shell-closed", sid_out.clone());
    });

    let app_for_stderr = app_handle.clone();
    let sid_err = session_id.clone();
    thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line_res in reader.lines() {
            match line_res {
                Ok(line) => {
                    let ev = ShellEvent {
                        session_id: sid_err.clone(),
                        stream: "stderr".to_string(),
                        payload: line,
                    };
                    let _ = app_for_stderr.emit_to("MEKs-Embedded-Kommand", "shell-output", ev);
                }
                Err(_) => break,
            }
        }
    });

    // Write a command to set PowerShell output encoding to UTF8 to reduce encoding issues:
    // Note: Powershell v5 may not respect, but this helps:
    let setup_cmd = r#"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8"#;
    if let Ok(mut guard) = stdin_arc.lock() {
        let _ = guard.write_all(format!("{}\n", setup_cmd).as_bytes());
        let _ = guard.flush();
    }

    Ok(())
}

/// Send input to an existing session (this writes to stdin of the child).
/// The frontend should send raw input (no appended newline) if they want to control newline.
/// We append '\n' by default (like pressing Enter).
#[command]
pub fn send_shell_input(
    sessions: State<'_, Sessions>,
    session_id: String,
    input: String,
) -> Result<(), String> {
    println!("input: {}", input);

    let map = sessions.lock().unwrap();
    if let Some(session) = map.get(&session_id) {
        let mut stdin_guard = session.stdin.lock().map_err(|_| "stdin lock poisoned")?;
        // Write input and newline
        stdin_guard
            .write_all(format!("{}\n", input).as_bytes())
            .map_err(|e| format!("Failed to write to stdin: {}", e))?;
        stdin_guard
            .flush()
            .map_err(|e| format!("Flush failed: {}", e))?;
        Ok(())
    } else {
        Err("Session not found".into())
    }
}
