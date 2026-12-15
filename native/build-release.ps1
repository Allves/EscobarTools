param(
    [switch]$DebugBuild,
    [switch]$RunTests
)

$ErrorActionPreference = "Stop"

$cargoBin = "$env:USERPROFILE\.cargo\bin"
$toolchainRoot = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib"
$tc = "$toolchainRoot\x86_64-pc-windows-gnu\bin\self-contained"
$gccLd = "$toolchainRoot\x86_64-pc-windows-gnu\bin\gcc-ld"
$libGnu = "$toolchainRoot\x86_64-pc-windows-gnu\lib\self-contained"
$libLlvm = "$toolchainRoot\x86_64-pc-windows-gnullvm\lib\self-contained"

$env:PATH = "$cargoBin;$gccLd;$tc;$env:PATH"

$nativeDir = $PSScriptRoot
$targetDir = Join-Path $nativeDir "target"
New-Item -ItemType Directory -Path $targetDir -Force | Out-Null

$wrapExe = Join-Path $targetDir "link-wrap.exe"
if (-not (Test-Path $wrapExe)) {
    $wrapRs = Join-Path $targetDir "link_wrap.rs"
    @"
use std::env;
use std::fs;
use std::process::{Command, exit};

fn main() {
    let lld = r"$gccLd\ld.lld.exe";
    let mut raw_args: Vec<String> = Vec::new();
    for arg in env::args().skip(1) {
        if let Some(rsp_path) = arg.strip_prefix('@') {
            if let Ok(content) = fs::read_to_string(rsp_path) {
                for line in content.lines() {
                    let t = line.trim();
                    if !t.is_empty() {
                        raw_args.push(unquote(t));
                    }
                }
                continue;
            }
        }
        raw_args.push(arg);
    }

    let mut lld_args = vec![
        "-m".to_string(),
        "i386pep".to_string(),
        "-L".to_string(),
        r"$libLlvm".to_string(),
        "-L".to_string(),
        r"$libGnu".to_string(),
        format!(r"{}\crt2.o", r"$libLlvm"),
    ];

    let mut is_windows_subsys = false;
    for a in raw_args {
        if a == "-nolibc" || a == "--unwindlib=libunwind" || a == "-static-libgcc" || a == "-m64" {
            continue;
        }
        if a == "-mwindows" {
            is_windows_subsys = true;
            continue;
        }
        if let Some(wl) = a.strip_prefix("-Wl,") {
            for part in wl.split(',') {
                if !part.is_empty() {
                    lld_args.push(part.to_string());
                }
            }
            continue;
        }
        lld_args.push(a);
    }

    if is_windows_subsys {
        lld_args.push("--subsystem".to_string());
        lld_args.push("windows".to_string());
    }
    lld_args.push("-lmingw32".to_string());
    lld_args.push("-lmingwex".to_string());
    lld_args.push("-lmsvcrt".to_string());
    lld_args.push("-lunwind".to_string());
    lld_args.push("-lkernel32".to_string());

    let rsp_out = env::temp_dir().join(format!("escobar_lld_{}.rsp", std::process::id()));
    let rsp_body: String = lld_args
        .iter()
        .map(|a| format!("\"{}\"", a.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&rsp_out, rsp_body).expect("write lld rsp");

    let status = Command::new(lld)
        .arg(format!("@{}", rsp_out.display()))
        .status()
        .expect("failed to run ld.lld");
    let _ = fs::remove_file(&rsp_out);
    exit(status.code().unwrap_or(1));
}

fn unquote(s: &str) -> String {
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        s[1..s.len() - 1].replace("\\\\", "\\").replace("\\\"", "\"")
    } else {
        s.to_string()
    }
}
"@ | Set-Content -Path $wrapRs -Encoding UTF8
    & "$cargoBin\rustc.exe" $wrapRs -o $wrapExe
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $wrapExe
Push-Location $nativeDir
try {
    if ($RunTests) {
        & "$cargoBin\cargo.exe" test --target x86_64-pc-windows-gnullvm
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } elseif ($DebugBuild) {
        & "$cargoBin\cargo.exe" build --target x86_64-pc-windows-gnullvm
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } else {
        & "$cargoBin\cargo.exe" build --release --target x86_64-pc-windows-gnullvm
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $exe = Join-Path $targetDir "x86_64-pc-windows-gnullvm\release\EscobarTools.exe"
        $sizeMB = [math]::Round((Get-Item $exe).Length / 1MB, 2)
        Write-Host "Built native Release binary: $exe ($sizeMB MB)"
    }
} finally {
    Pop-Location
}
