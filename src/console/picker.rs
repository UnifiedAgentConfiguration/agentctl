use crate::{err, Result};

/// A small, dependency-free terminal selector. `multi` enables Space to toggle rows.
#[cfg(unix)]
pub fn select_with_defaults(
    title: &str,
    rows: &[String],
    multi: bool,
    defaults: &[usize],
) -> Result<Vec<usize>> {
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::os::fd::AsFd;
    use std::process::{Command, Stdio};

    struct Terminal {
        tty: File,
        previous: String,
    }
    impl Drop for Terminal {
        fn drop(&mut self) {
            let _ = self.tty.write_all(b"\x1b[?25h\x1b[?1049l");
            if let Ok(tty) = self.tty.try_clone() {
                let _ = Command::new("stty")
                    .arg(&self.previous)
                    .stdin(Stdio::from(tty))
                    .status();
            }
        }
    }
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .or_else(|_| {
            std::io::stdin()
                .as_fd()
                .try_clone_to_owned()
                .map(File::from)
        })
        .map_err(|_| {
            err(
                2,
                "An interactive terminal is required. Pass explicit arguments in scripts.",
            )
        })?;
    let saved = Command::new("stty")
        .arg("-g")
        .stdin(Stdio::from(
            tty.try_clone().map_err(|e| err(2, e.to_string()))?,
        ))
        .output()
        .map_err(|e| err(2, e.to_string()))?;
    if !saved.status.success() {
        return Err(err(2, "Cannot configure terminal selector."));
    }
    let height = Command::new("stty")
        .arg("size")
        .stdin(Stdio::from(
            tty.try_clone().map_err(|e| err(2, e.to_string()))?,
        ))
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| {
            text.split_whitespace()
                .next()
                .and_then(|rows| rows.parse::<usize>().ok())
        })
        .unwrap_or(24);
    let visible = height.saturating_sub(6).max(5);
    let previous = String::from_utf8_lossy(&saved.stdout).trim().to_owned();
    let raw = Command::new("stty")
        .args(["raw", "-echo"])
        .stdin(Stdio::from(
            tty.try_clone().map_err(|e| err(2, e.to_string()))?,
        ))
        .status()
        .map_err(|e| err(2, e.to_string()))?;
    if !raw.success() {
        return Err(err(2, "Cannot enable terminal selection."));
    }
    let mut terminal = Terminal { tty, previous };
    let mut cursor = 0usize;
    let mut selected = (0..rows.len())
        .map(|index| defaults.contains(&index))
        .collect::<Vec<_>>();
    terminal
        .tty
        .write_all(b"\x1b[?1049h\x1b[?25l")
        .map_err(|e| err(2, e.to_string()))?;
    loop {
        terminal
            .tty
            .write_all(b"\x1b[2J\x1b[H")
            .map_err(|e| err(2, e.to_string()))?;
        write!(
            terminal.tty,
            "{title}\r\n{}\r\n\r\n",
            if multi {
                "Up/Down: move  Space: toggle  Enter: confirm  q: cancel"
            } else {
                "Up/Down: move  Enter: select  q: cancel"
            }
        )
        .map_err(|e| err(2, e.to_string()))?;
        let start = cursor
            .saturating_sub(visible / 2)
            .min(rows.len().saturating_sub(visible));
        if start > 0 {
            write!(terminal.tty, "  ↑ {} more\r\n", start).map_err(|e| err(2, e.to_string()))?;
        }
        for (index, row) in rows.iter().enumerate().skip(start).take(visible) {
            let marker = if index == cursor { "\x1b[7m" } else { "" };
            let check = if multi {
                if selected[index] {
                    "[x] "
                } else {
                    "[ ] "
                }
            } else {
                ""
            };
            write!(terminal.tty, "{marker} {check}{row}\x1b[0m\r\n")
                .map_err(|e| err(2, e.to_string()))?;
        }
        if start + visible < rows.len() {
            write!(
                terminal.tty,
                "  ↓ {} more\r\n",
                rows.len() - start - visible
            )
            .map_err(|e| err(2, e.to_string()))?;
        }
        terminal.tty.flush().map_err(|e| err(2, e.to_string()))?;
        let mut key = [0u8; 1];
        terminal
            .tty
            .read_exact(&mut key)
            .map_err(|e| err(2, e.to_string()))?;
        match key[0] {
            b'\r' | b'\n' => {
                return Ok(if multi {
                    selected
                        .iter()
                        .enumerate()
                        .filter_map(|(i, v)| v.then_some(i))
                        .collect()
                } else {
                    vec![cursor]
                })
            }
            b' ' if multi => selected[cursor] = !selected[cursor],
            b'q' | 3 => return Err(err(2, "Selection cancelled.")),
            27 => {
                let mut sequence = [0u8; 2];
                terminal
                    .tty
                    .read_exact(&mut sequence)
                    .map_err(|e| err(2, e.to_string()))?;
                if sequence == *b"[A" {
                    cursor = cursor.saturating_sub(1);
                }
                if sequence == *b"[B" {
                    cursor = (cursor + 1).min(rows.len() - 1);
                }
            }
            _ => {}
        }
    }
}

#[cfg(windows)]
pub fn select_with_defaults(
    title: &str,
    rows: &[String],
    multi: bool,
    defaults: &[usize],
) -> Result<Vec<usize>> {
    use std::process::{Command, Stdio};
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let json = serde_json::to_string(rows).map_err(|e| err(2, e.to_string()))?;
    let initial = serde_json::to_string(defaults).map_err(|e| err(2, e.to_string()))?;
    let script = r#"$items = @($env:AGENTCTL_PICK_ITEMS | ConvertFrom-Json)
$title = $env:AGENTCTL_PICK_TITLE
$multi = $env:AGENTCTL_PICK_MULTI -eq '1'
$selected = New-Object bool[] $items.Count
foreach ($i in @($env:AGENTCTL_PICK_DEFAULTS | ConvertFrom-Json)) { if ($i -ge 0 -and $i -lt $items.Count) { $selected[$i] = $true } }
$index = 0
$visible = [Math]::Max(5, [Console]::WindowHeight - 6)
while ($true) {
  [Console]::Error.Write(([char]27).ToString() + '[2J' + ([char]27).ToString() + '[H')
  [Console]::Error.WriteLine($title)
  [Console]::Error.WriteLine('Up/Down: move  Space: toggle  Enter: confirm  q: cancel')
  [Console]::Error.WriteLine()
  $start = [Math]::Min([Math]::Max(0, $index - [int]($visible / 2)), [Math]::Max(0, $items.Count - $visible))
  if ($start -gt 0) { [Console]::Error.WriteLine("  ↑ $start more") }
  for ($i = $start; $i -lt [Math]::Min($items.Count, $start + $visible); $i++) {
    $mark = if ($i -eq $index) { '>' } else { ' ' }
    $check = if ($multi) { if ($selected[$i]) { '[x] ' } else { '[ ] ' } } else { '' }
    [Console]::Error.WriteLine("$mark $check$($items[$i])")
  }
  if ($start + $visible -lt $items.Count) { [Console]::Error.WriteLine("  ↓ $($items.Count - $start - $visible) more") }
  $key = [Console]::ReadKey($true)
  if ($key.Key -eq 'Enter') {
    if ($multi) { $chosen = @(for ($i=0; $i -lt $items.Count; $i++) { if ($selected[$i]) { $i } }); [Console]::Out.Write((ConvertTo-Json -InputObject $chosen -Compress)) }
    else { [Console]::Out.Write("[$index]") }
    exit 0
  }
  if ($key.Key -eq 'Q') { exit 2 }
  if ($key.Key -eq 'Spacebar' -and $multi) { $selected[$index] = -not $selected[$index] }
  if ($key.Key -eq 'UpArrow') { $index = [Math]::Max(0, $index - 1) }
  if ($key.Key -eq 'DownArrow') { $index = [Math]::Min($items.Count - 1, $index + 1) }
}"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", script])
        .env("AGENTCTL_PICK_ITEMS", json)
        .env("AGENTCTL_PICK_TITLE", title)
        .env("AGENTCTL_PICK_DEFAULTS", initial)
        .env("AGENTCTL_PICK_MULTI", if multi { "1" } else { "0" })
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| err(2, format!("Cannot open selector: {e}")))?;
    if !output.status.success() {
        return Err(err(2, "Selection cancelled or unavailable."));
    }
    serde_json::from_slice::<Vec<usize>>(&output.stdout)
        .map_err(|e| err(2, format!("Invalid selector response: {e}")))
}

#[cfg(not(any(unix, windows)))]
pub fn select_with_defaults(
    _title: &str,
    _rows: &[String],
    _multi: bool,
    _defaults: &[usize],
) -> Result<Vec<usize>> {
    Err(err(
        2,
        "Interactive selection is unavailable on this platform.",
    ))
}

pub fn select(title: &str, rows: &[String], multi: bool) -> Result<Vec<usize>> {
    select_with_defaults(title, rows, multi, &[])
}
