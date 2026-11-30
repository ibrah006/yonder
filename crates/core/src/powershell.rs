//! Running a PowerShell script as a job on Windows without quoting trouble.

use crate::jobs::JobProgram;

/// A job program running `script` in Windows PowerShell with `flags` (such as
/// `-CheckOnly`). The script travels as base64 inside a short command that writes it to
/// a temporary file and runs it, so it arrives whole without quoting. (`-EncodedCommand`
/// would be shorter, but Windows PowerShell then writes its messages as XML.)
pub fn powershell(script: &str, flags: &[&str]) -> JobProgram {
    let payload = data_encoding::BASE64.encode(script.as_bytes());
    let flags: String = flags
        .iter()
        .filter(|f| f.starts_with('-') && f[1..].chars().all(|c| c.is_ascii_alphanumeric()))
        .map(|f| format!(" {f}"))
        .collect();
    let command = format!(
        "$f = Join-Path $env:TEMP ('yonder-recipe-' + $PID + '.ps1'); \
         [IO.File]::WriteAllText($f, [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{payload}'))); \
         try {{ & $f{flags}; $code = $LASTEXITCODE }} finally {{ Remove-Item -LiteralPath $f -ErrorAction SilentlyContinue }}; \
         exit $code"
    );
    JobProgram::Exec {
        program: "powershell.exe".into(),
        args: vec![
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-ExecutionPolicy".into(),
            "Bypass".into(),
            "-OutputFormat".into(),
            "Text".into(),
            "-Command".into(),
            command,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(program: JobProgram) -> Vec<String> {
        match program {
            JobProgram::Exec { args, .. } => args,
            JobProgram::Shell(_) => unreachable!(),
        }
    }

    #[test]
    fn script_travels_as_base64_with_safe_flags() {
        let a = args(powershell("exit 2", &["-CheckOnly", "; rm -r C:\\"]));
        assert_eq!(a[a.len() - 2], "-Command");
        let command = a.last().unwrap();
        assert!(
            command.contains("FromBase64String('ZXhpdCAy')"),
            "{command}"
        );
        assert!(command.contains("& $f -CheckOnly;"), "{command}");
        assert!(!command.contains("rm -r"));
        assert!(!command.contains('"'));
    }
}
