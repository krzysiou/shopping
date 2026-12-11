use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::{anyhow, bail, Context, Result};

const START_TIMEOUT: Duration = Duration::from_secs(90);
const STOP_TIMEOUT: Duration = Duration::from_secs(20);

/// Where Homebrew and the official installer put the server binary. Apps
/// started from Finder have no shell `PATH`, so these are absolute.
const CANDIDATES: &[&str] = &[
    "/opt/homebrew/opt/mysql/bin/mysqld",
    "/opt/homebrew/opt/mysql@8.4/bin/mysqld",
    "/usr/local/opt/mysql/bin/mysqld",
    "/usr/local/opt/mysql@8.4/bin/mysqld",
    "/usr/local/mysql/bin/mysqld",
];

/// A MySQL server private to Shopping: its data lives in the Shopping folder
/// and it listens on a Unix socket there, never on the network.
pub struct MysqlServer {
    socket: PathBuf,
    pid_file: PathBuf,
    child: Option<Child>,
}

fn find_mysqld() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("SHOPPING_MYSQLD") {
        return Ok(PathBuf::from(path));
    }
    CANDIDATES
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .ok_or_else(|| anyhow!("MySQL is not installed. Run `brew install mysql` and open Shopping again."))
}

fn is_listening(socket: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

/// Creates an empty data directory. It is built next to its final place and
/// renamed when complete, so an interrupted first start leaves nothing broken.
fn initialize(mysqld: &Path, root: &Path, data: &Path) -> Result<()> {
    let staging = root.join("mysql.initializing");
    if staging.exists() {
        std::fs::remove_dir_all(&staging)?;
    }
    let output = Command::new(mysqld)
        .arg("--no-defaults")
        .arg("--initialize-insecure")
        .arg(format!("--datadir={}", staging.display()))
        .output()
        .context("initializing the MySQL data directory")?;
    if !output.status.success() {
        bail!("initializing MySQL failed: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    std::fs::rename(&staging, data)?;
    Ok(())
}

impl MysqlServer {
    /// Starts the server for `root`, or reuses one that is still running there
    /// (for example after the app was force quit).
    pub fn start(root: &Path) -> Result<Self> {
        let socket = root.join("mysql.sock");
        let pid_file = root.join("mysql.pid");
        if is_listening(&socket) {
            return Ok(Self { socket, pid_file, child: None });
        }

        let mysqld = find_mysqld()?;
        let data = root.join("mysql");
        if !data.exists() {
            initialize(&mysqld, root, &data)?;
        }

        let log = root.join("mysql.log");
        let child = Command::new(&mysqld)
            .arg("--no-defaults")
            .arg(format!("--datadir={}", data.display()))
            .arg(format!("--socket={}", socket.display()))
            .arg(format!("--pid-file={}", pid_file.display()))
            .arg(format!("--log-error={}", log.display()))
            .args([
                "--skip-networking",
                "--mysqlx=OFF",
                "--skip-log-bin",
                "--performance-schema=OFF",
                "--innodb-buffer-pool-size=64M",
                // The default pre-allocates far more log than a few lists need.
                "--innodb-redo-log-capacity=32M",
                "--character-set-server=utf8mb4",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("starting {}", mysqld.display()))?;

        let mut server = Self { socket, pid_file, child: Some(child) };
        let started = Instant::now();
        while !is_listening(&server.socket) {
            if let Some(status) = server.child.as_mut().map(Child::try_wait).transpose()?.flatten() {
                bail!("MySQL stopped while starting ({status}). See {}", log.display());
            }
            if started.elapsed() > START_TIMEOUT {
                server.shut_down();
                bail!("MySQL did not start in time. See {}", log.display());
            }
            thread::sleep(Duration::from_millis(150));
        }
        Ok(server)
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Asks the server to shut down cleanly and waits for it.
    pub fn stop(mut self) {
        self.shut_down();
    }

    fn shut_down(&mut self) {
        let server = self;
        let pid = server
            .child
            .as_ref()
            .map(|child| child.id() as i32)
            .or_else(|| std::fs::read_to_string(&server.pid_file).ok()?.trim().parse().ok());
        let Some(pid) = pid.filter(|pid| *pid > 1) else {
            return;
        };
        // SAFETY: `kill` only sends a signal; SIGTERM is mysqld's clean shutdown.
        unsafe { libc::kill(pid, libc::SIGTERM) };

        let started = Instant::now();
        while started.elapsed() < STOP_TIMEOUT {
            let gone = match server.child.as_mut() {
                Some(child) => !matches!(child.try_wait(), Ok(None)),
                None => !is_listening(&server.socket),
            };
            if gone {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}
