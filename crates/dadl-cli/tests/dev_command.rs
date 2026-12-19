use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_dadl")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn run(args: &[&str]) -> Output {
    Command::new(bin())
        .current_dir(workspace_root())
        .args(args)
        .output()
        .expect("dadl binary runs")
}

#[test]
fn dev_help_lists_options() {
    let output = run(&["dev", "--help"]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    for option in [
        "--model",
        "--database-url",
        "--bind",
        "--ui",
        "--web-dir",
        "--no-build",
        "--no-docker",
        "--seed-role",
        "--seed-name",
        "--seed-email",
        "--no-seed",
    ] {
        assert!(text.contains(option), "missing {option} in help: {text}");
    }
    assert!(text.contains("web") && text.contains("studio") && text.contains("api"));
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().unwrap().port()
}

fn http_get(port: u16, path: &str, actor: Option<&str>) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect dev server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let actor_header = actor
        .map(|uuid| format!("X-DADL-Actor: {uuid}\r\n"))
        .unwrap_or_default();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n{actor_header}\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let status = response
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(0);
    let body = response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .unwrap_or_default();
    (status, body)
}

fn wait_health(port: u16, child: &mut Child) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Ok(Some(status)) = child.try_wait() {
            panic!("dev process exited early: {status}");
        }
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let _ = write!(
                stream,
                "GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
            );
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            if response.contains("200 OK") && response.contains("\"status\":\"ok\"") {
                return true;
            }
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    false
}

struct DevProcess {
    child: Child,
    actor: String,
    lines: Vec<String>,
}

impl Drop for DevProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_dev(model: &Path, database_url: &str, port: u16, web_dir: Option<&Path>) -> DevProcess {
    let mut args: Vec<String> = vec![
        "dev".to_string(),
        "--model".to_string(),
        model.to_string_lossy().into_owned(),
        "--database-url".to_string(),
        database_url.to_string(),
        "--bind".to_string(),
        format!("127.0.0.1:{port}"),
        "--ui".to_string(),
        if web_dir.is_some() { "web" } else { "api" }.to_string(),
        "--no-build".to_string(),
        "--no-docker".to_string(),
        "--seed-role".to_string(),
        "admin".to_string(),
        "--seed-name".to_string(),
        "Root".to_string(),
        "--seed-email".to_string(),
        "root@example.com".to_string(),
    ];
    if let Some(directory) = web_dir {
        args.push("--web-dir".to_string());
        args.push(directory.to_string_lossy().into_owned());
    }
    let mut child = Command::new(bin())
        .current_dir(workspace_root())
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn dadl dev");
    let stdout = child.stdout.take().expect("stdout piped");
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            match line {
                Ok(line) => {
                    let _ = sender.send(line);
                }
                Err(_) => break,
            }
        }
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut lines = Vec::new();
    let mut actor: Option<String> = None;
    while Instant::now() < deadline {
        match receiver.recv_timeout(Duration::from_millis(150)) {
            Ok(line) => {
                if let Some(value) = line.strip_prefix("Actor UUID: ") {
                    actor = Some(value.trim().to_string());
                }
                lines.push(line.clone());
                if line.starts_with("Actor URL: ")
                    && let Some(actor) = actor.take()
                {
                    return DevProcess {
                        child,
                        actor,
                        lines,
                    };
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Ok(Some(status)) = child.try_wait() {
                    panic!("dev process exited early with {status}; lines: {lines:?}");
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("dev process did not print actor URL; lines: {lines:?}");
}

fn stop_dev(process: DevProcess) {
    drop(process);
}

#[test]
fn dev_command_starts_server_and_seeds_actor() {
    let database_url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping dev command integration test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let app_id = format!("devcli-{nanos}");
    let model_path = std::env::temp_dir().join(format!("{app_id}.yaml"));
    let source = format!(
        r#"version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: {app_id}
  name: Dev CLI Demo
entities:
  role:
    fields:
      name:
        type: string
        required: true
  user:
    fields:
      name:
        type: string
        required: true
      email:
        type: email
        required: true
      role:
        type: reference
        target: role
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, done]
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    issue:
      read:
        - admin
      create:
        - admin
"#
    );
    std::fs::write(&model_path, source).expect("write temp model");

    let port = free_port();
    let mut first = spawn_dev(&model_path, &database_url, port, None);
    let actor = first.actor.clone();
    assert!(
        first
            .lines
            .iter()
            .any(|line| line == "DADL dev server ready")
    );
    assert!(first.lines.iter().any(|line| line.contains(&format!(
        "Actor URL: http://127.0.0.1:{port}/?actor={actor}"
    ))));
    assert!(
        wait_health(port, &mut first.child),
        "health endpoint did not become ready"
    );

    let (status, body) = http_get(port, "/api/entities/issue", None);
    assert_eq!(status, 401, "{body}");
    assert!(body.contains("UNAUTHENTICATED"));

    let (status, body) = http_get(port, "/api/entities/issue", Some(&actor));
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"items\":[]"));
    assert!(body.contains("\"total\":0"));

    let (status, model_body) = http_get(port, "/api/model", None);
    assert_eq!(status, 200);
    assert!(model_body.contains(&app_id));

    stop_dev(first);

    let second_port = free_port();
    let second = spawn_dev(&model_path, &database_url, second_port, None);
    assert_eq!(
        second.actor, actor,
        "repeated dev run must reuse seeded actor"
    );
    stop_dev(second);

    let web_dir = model_path.with_extension("web");
    std::fs::create_dir_all(&web_dir).unwrap();
    std::fs::write(
        web_dir.join("index.html"),
        "<!doctype html><html><body>DEV SPA</body></html>",
    )
    .unwrap();
    let web_port = free_port();
    let mut web = spawn_dev(&model_path, &database_url, web_port, Some(&web_dir));
    assert!(wait_health(web_port, &mut web.child));
    let (status, index_body) = http_get(web_port, "/", None);
    assert_eq!(status, 200);
    assert!(index_body.contains("DEV SPA"));
    let (status, route_body) = http_get(web_port, "/some/client/route", None);
    assert_eq!(status, 200);
    assert!(route_body.contains("DEV SPA"));
    stop_dev(web);
    let _ = std::fs::remove_dir_all(&web_dir);
    let _ = std::fs::remove_file(&model_path);
}
