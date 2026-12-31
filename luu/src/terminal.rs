use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};

pub fn terminal_output<F>(
    script: &str,
    mut output: F,
) -> io::Result<bool>
where
    F: FnMut(String),
{
    let mut child = Command::new("bash")
        .args(["-c", "exec bash \"$1\" 2>&1", "bash", script])
        .stdout(Stdio::piped())
        .spawn()?;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);

        for line in reader.lines() {
            output(line?);
        }
    }

    Ok(child.wait()?.success())
}