use devforge_agentctl::{err, workspace::Workspace, Result};

#[cfg(unix)]
pub(super) fn pick(entries: &[Workspace]) -> Result<usize> {
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};

    struct Terminal {
        tty: File,
        previous: String,
    }
    impl Drop for Terminal {
        fn drop(&mut self) {
            let _ = self.tty.write_all(b"\x1b[?25h\x1b[2J\x1b[H");
            let _ = Command::new("stty")
                .arg(self.previous.trim())
                .stdin(Stdio::from(self.tty.try_clone().expect("terminal clone")))
                .status();
        }
    }

    let tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|_| {
            err(
                2,
                "Workspace selection needs an interactive terminal. Pass a workspace name instead.",
            )
        })?;
    let saved = Command::new("stty")
        .arg("-g")
        .stdin(Stdio::from(
            tty.try_clone().map_err(|e| err(2, e.to_string()))?,
        ))
        .output()
        .map_err(|e| err(2, format!("Cannot inspect terminal: {e}")))?;
    if !saved.status.success() {
        return Err(err(2, "Cannot configure interactive workspace selection."));
    }
    let previous = String::from_utf8_lossy(&saved.stdout).trim().to_owned();
    let status = Command::new("stty")
        .args(["raw", "-echo"])
        .stdin(Stdio::from(
            tty.try_clone().map_err(|e| err(2, e.to_string()))?,
        ))
        .status()
        .map_err(|e| err(2, format!("Cannot configure terminal: {e}")))?;
    if !status.success() {
        return Err(err(2, "Cannot enable arrow-key workspace selection."));
    }
    let mut terminal = Terminal { tty, previous };
    let mut cursor = 0usize;
    loop {
        terminal
            .tty
            .write_all(
                b"\x1b[?25l\x1b[2J\x1b[HSelect a workspace (Up/Down, Enter; q cancels)\r\n\r\n",
            )
            .map_err(|e| err(2, format!("Cannot draw workspace selector: {e}")))?;
        for (index, entry) in entries.iter().enumerate() {
            let marker = if index == cursor { ">" } else { " " };
            let checkout = entry
                .target_root
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            terminal
                .tty
                .write_all(format!("{marker} {}  {}\r\n", entry.project_id, checkout).as_bytes())
                .map_err(|e| err(2, format!("Cannot draw workspace selector: {e}")))?;
        }
        terminal.tty.flush().map_err(|e| err(2, e.to_string()))?;
        let mut key = [0u8; 1];
        terminal
            .tty
            .read_exact(&mut key)
            .map_err(|e| err(2, format!("Cannot read workspace selection: {e}")))?;
        match key[0] {
            b'\r' | b'\n' => return Ok(cursor),
            b'q' | 3 => return Err(err(2, "Workspace selection cancelled.")),
            27 => {
                let mut sequence = [0u8; 2];
                terminal
                    .tty
                    .read_exact(&mut sequence)
                    .map_err(|e| err(2, format!("Cannot read arrow key: {e}")))?;
                if sequence == *b"[A" {
                    cursor = cursor.saturating_sub(1);
                } else if sequence == *b"[B" {
                    cursor = (cursor + 1).min(entries.len() - 1);
                }
            }
            _ => {}
        }
    }
}

#[cfg(windows)]
pub(super) fn pick(entries: &[Workspace]) -> Result<usize> {
    use std::process::Command;
    let items = entries
        .iter()
        .map(|entry| {
            format!(
                "{}  {}",
                entry.project_id,
                entry
                    .target_root
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>();
    let json = serde_json::to_string(&items).map_err(|e| err(2, e.to_string()))?;
    let script = r#"$items = @($env:AGENTCTL_PICK_ITEMS | ConvertFrom-Json)
$index = 0
while ($true) {
  [Console]::Error.Write("`rSelect a workspace (Up/Down, Enter; q cancels)`n")
  for ($i = 0; $i -lt $items.Count; $i++) {
    $mark = if ($i -eq $index) { '>' } else { ' ' }
    [Console]::Error.Write("$mark $($items[$i])`n")
  }
  $key = [Console]::ReadKey($true)
  if ($key.Key -eq 'Enter') { [Console]::Out.Write($index); exit 0 }
  if ($key.Key -eq 'Q') { exit 2 }
  if ($key.Key -eq 'UpArrow') { $index = [Math]::Max(0, $index - 1) }
  if ($key.Key -eq 'DownArrow') { $index = [Math]::Min($items.Count - 1, $index + 1) }
  [Console]::Error.Write(([char]27).ToString() + '[2J' + ([char]27).ToString() + '[H')
}"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", script])
        .env("AGENTCTL_PICK_ITEMS", json)
        .stdin(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| err(2, format!("Cannot open workspace selector: {e}")))?;
    if !output.status.success() {
        return Err(err(
            2,
            "Workspace selection cancelled or unavailable. Pass a workspace name instead.",
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|index| *index < entries.len())
        .ok_or_else(|| err(2, "Workspace selector returned an invalid choice."))
}

#[cfg(not(any(unix, windows)))]
pub(super) fn pick(_entries: &[Workspace]) -> Result<usize> {
    Err(err(
        2,
        "Interactive workspace selection is unavailable on this platform. Pass a workspace name.",
    ))
}
