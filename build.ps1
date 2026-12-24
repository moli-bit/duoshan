$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
$previousFlags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
Push-Location $PSScriptRoot
try {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "$previousFlags -C target-feature=+crt-static".Trim()
    cargo test --release --locked --target $target
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    cargo build --release --locked --target $target
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot find Cargo target directory' }
    $exe = Join-Path $metadata.target_directory "$target\release\duoshan.exe"
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    Copy-Item -LiteralPath $exe -Destination dist\duoshan.exe -Force
    $hash = (Get-FileHash -LiteralPath dist\duoshan.exe -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  duoshan.exe" | Set-Content -Encoding ascii -LiteralPath dist\SHA256SUMS.txt
    Write-Output "dist\duoshan.exe  SHA256 $hash"
}
finally {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $previousFlags
    Pop-Location
}
