<#
.SYNOPSIS
    Builds sAmavarCHiK (Frontend + Rust Tauri v2 Core + NSIS Installer + Portable Package).
.EXAMPLE
    .\build_release.ps1
    .\build_release.ps1 -Toolchain Gnullvm
    .\build_release.ps1 -Toolchain Msvc -SkipTests
#>
[CmdletBinding()]
param(
    [ValidateSet("Auto", "Msvc", "Gnullvm")]
    [string]$Toolchain = "Auto",

    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

function Resolve-TargetMode {
    param([string]$Requested)
    if ($Requested -ne "Auto") {
        return $Requested
    }
    $vv = (& rustc -vV) | Out-String
    if ($vv -match "host:\s*x86_64-pc-windows-msvc") {
        return "Msvc"
    }
    return "Gnullvm"
}

function Ensure-GnullvmEnv {
    param([string]$TargetTriple)

    $sysroot = (& rustc --print sysroot).Trim()
    if (-not $sysroot) { throw "Unable to locate rustc sysroot" }

    $installedTargets = (& rustup target list --installed) | Out-String
    if ($installedTargets -notmatch [regex]::Escape($TargetTriple)) {
        Write-Host "Installing rustup target $TargetTriple..." -ForegroundColor Yellow
        & rustup target add $TargetTriple
        if ($LASTEXITCODE -ne 0) { throw "rustup target add failed" }
    }

    $selfLlvm = Join-Path $sysroot "lib\rustlib\$TargetTriple\lib\self-contained"
    if (-not (Test-Path (Join-Path $selfLlvm "crt2.o"))) {
        Write-Host "Installing rust-mingw component for $TargetTriple..." -ForegroundColor Yellow
        & rustup component add rust-mingw --target $TargetTriple
        if ($LASTEXITCODE -ne 0) { throw "rustup component add rust-mingw failed" }
    }

    $llvmRoot = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\MartinStorsjo.LLVM-MinGW.UCRT*" -Directory -ErrorAction SilentlyContinue |
        Select-Object -First 1 |
        Get-ChildItem -Directory -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($llvmRoot) {
        $llvmBin = Join-Path $llvmRoot.FullName "bin"
        if ((Test-Path $llvmBin) -and ($env:PATH -notlike "*$llvmBin*")) {
            $env:PATH = "$llvmBin;$env:PATH"
        }
    }

    $hostBin = Join-Path $sysroot "lib\rustlib\x86_64-pc-windows-gnu\bin"
    $lld = Join-Path $hostBin "rust-lld.exe"
    $selfGnu = Join-Path $sysroot "lib\rustlib\x86_64-pc-windows-gnu\lib\self-contained"
    if (-not (Test-Path $lld)) {
        throw "rust-lld.exe not found under $hostBin"
    }

    $crtLlvm = Join-Path $selfLlvm "crt2.o"
    $crtGnu = Join-Path $selfGnu "crt2.o"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = $lld
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-C linker-flavor=ld.lld -C link-arg=$crtGnu -L $selfGnu"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $lld
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS = "-C linker-flavor=ld.lld -C link-arg=$crtLlvm -L $selfLlvm -L $selfGnu"
}

$mode = Resolve-TargetMode -Requested $Toolchain
$target = if ($mode -eq "Msvc") { "x86_64-pc-windows-msvc" } else { "x86_64-pc-windows-gnullvm" }
Write-Host "=== sAmavarCHiK Tauri v2 Release Builder ($mode / $target) ===" -ForegroundColor Cyan

$envBackup = @{
    PATH = $env:PATH
    GNU_LINKER = $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER
    GNU_FLAGS = $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS
    GNULLVM_LINKER = $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER
    GNULLVM_FLAGS = $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS
}

$tempNsisConfig = Join-Path $env:TEMP "samavarchik_nsis_override.json"

try {
    if ($mode -eq "Gnullvm") {
        Ensure-GnullvmEnv -TargetTriple $target
    }

    # [1/5] Build Frontend
    Write-Host "[1/5] Building React + TypeScript + Tailwind frontend..." -ForegroundColor Yellow
    Push-Location (Join-Path $PSScriptRoot "frontend")
    try {
        if (-not (Test-Path "node_modules")) {
            $env:PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD = "1"
            & npm.cmd install
            if ($LASTEXITCODE -ne 0) { throw "npm install failed" }
        }
        & npm.cmd run typecheck
        if ($LASTEXITCODE -ne 0) { throw "frontend typecheck failed" }
        & npm.cmd run build
        if ($LASTEXITCODE -ne 0) {
            if (Test-Path "node_modules\esbuild\install.js") {
                & node "node_modules\esbuild\install.js"
                & npm.cmd run build
            }
            if ($LASTEXITCODE -ne 0) { throw "frontend build failed" }
        }
    }
    finally {
        Pop-Location
    }

    # Inspect actual JS bundle filename produced by Vite so we can verify embedding later
    $builtJsAsset = Get-ChildItem (Join-Path $PSScriptRoot "frontend\dist\assets\index-*.js") |
        Select-Object -First 1
    if (-not $builtJsAsset) {
        throw "Expected Vite JS asset matching frontend\dist\assets\index-*.js"
    }

    # [2/5] Tests (Rust workspace + custom-protocol asset embed + Playwright UI E2E)
    if (-not $SkipTests) {
        Write-Host "[2/5] Running Rust workspace unit & IPC tests ($target)..." -ForegroundColor Yellow
        & cargo test --workspace --target $target
        if ($LASTEXITCODE -ne 0) { throw "cargo test --workspace failed" }

        & cargo test -p samavarchik-tauri --features custom-protocol --target $target
        if ($LASTEXITCODE -ne 0) { throw "custom-protocol embedded asset test failed" }

        Write-Host "[2/5] Running Playwright UI & geometric layout tests (Edge / BrowserMockRuntime)..." -ForegroundColor Yellow
        Remove-Item (Join-Path $PSScriptRoot "frontend\test-results") -Recurse -Force -ErrorAction SilentlyContinue
        & npm.cmd --prefix frontend run test:ui
        if ($LASTEXITCODE -ne 0) { throw "Playwright UI tests failed" }
    }
    else {
        Write-Host "[2/5] Skipping tests (-SkipTests)." -ForegroundColor DarkGray
    }

    # [3/5] Compile release binary with custom-protocol first so WebView2Loader.dll exists before NSIS resource staging
    Write-Host "[3/5] Building Tauri v2 release binary ($target, --features custom-protocol)..." -ForegroundColor Yellow
    & cargo build --release -p samavarchik-tauri --features custom-protocol --target $target
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

    $releaseDir = Join-Path $PSScriptRoot "target\$target\release"
    $builtExe = Join-Path $releaseDir "sAmavarCHiK.exe"
    if (-not (Test-Path $builtExe)) {
        throw "Release binary not found: $builtExe"
    }

    # Verify the actual compiled binary contains the freshly built frontend bundle (never localhost:1420 dev mode)
    $exeBytes = [System.IO.File]::ReadAllBytes($builtExe)
    $exeLatin1 = [System.Text.Encoding]::GetEncoding(28591).GetString($exeBytes)
    $jsOffset = $exeLatin1.IndexOf($builtJsAsset.Name, [System.StringComparison]::Ordinal)
    if ($jsOffset -lt 0) {
        throw "Embedded frontend verification failed: $($builtJsAsset.Name) not found in $builtExe!"
    }
    Write-Host ("  Verified embedded frontend asset '{0}' inside binary at offset {1}" -f $builtJsAsset.Name, $jsOffset) -ForegroundColor Green

    # [4/5] Package NSIS Setup installer (with WebView2Loader.dll staged on gnullvm)
    Write-Host "[4/5] Building NSIS Windows Installer..." -ForegroundColor Yellow
    $webviewDll = Join-Path $releaseDir "WebView2Loader.dll"
    $tauriArgs = @("--prefix", "frontend", "tauri", "build", "--target", $target, "--bundles", "nsis")

    if ($mode -eq "Gnullvm") {
        if (-not (Test-Path $webviewDll)) {
            throw "Expected WebView2Loader.dll at $webviewDll for gnullvm build"
        }
        @{
            bundle = @{
                resources = @{
                    "../target/$target/release/WebView2Loader.dll" = "WebView2Loader.dll"
                }
            }
        } | ConvertTo-Json -Depth 5 | Set-Content -Encoding UTF8 $tempNsisConfig
        $tauriArgs += @("--config", $tempNsisConfig)
    }

    & npx.cmd @tauriArgs
    if ($LASTEXITCODE -ne 0) { throw "tauri build --bundles nsis failed" }

    if ($mode -eq "Gnullvm") {
        $nsiScript = Join-Path $releaseDir "nsis\x64\installer.nsi"
        if (-not (Select-String -Path $nsiScript -Pattern 'oname=WebView2Loader\.dll' -Quiet)) {
            throw "NSIS safety check failed: WebView2Loader.dll was not included in $nsiScript"
        }
    }

    $nsisSetup = Get-ChildItem (Join-Path $releaseDir "bundle\nsis\*setup.exe") |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $nsisSetup) {
        throw "NSIS installer executable was not produced under $releaseDir\bundle\nsis"
    }

    # [5/5] Populate clean dist/ outputs
    Write-Host "[5/5] Packaging dist artifacts..." -ForegroundColor Yellow
    $distDir = Join-Path $PSScriptRoot "dist"
    New-Item -ItemType Directory -Path $distDir -Force | Out-Null

    # Remove obsolete standalone dist/sAmavarCHiK.exe if left from pre-Tauri builds
    Remove-Item (Join-Path $distDir "sAmavarCHiK.exe") -Force -ErrorAction SilentlyContinue
    Remove-Item (Join-Path $distDir "sAmavarCHiK_Portable.exe") -Force -ErrorAction SilentlyContinue
    Remove-Item (Join-Path $distDir "sAmavarCHiK_Portable") -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item (Join-Path $distDir "sAmavarCHiK_Portable.zip") -Force -ErrorAction SilentlyContinue

    $distSetup = Join-Path $distDir "sAmavarCHiK_Setup.exe"
    Copy-Item -Path $nsisSetup.FullName -Destination $distSetup -Force

    if ($mode -eq "Msvc") {
        $distPortableExe = Join-Path $distDir "sAmavarCHiK_Portable.exe"
        Copy-Item -Path $builtExe -Destination $distPortableExe -Force
        Write-Host "=== Release Complete! ===" -ForegroundColor Green
        Get-Item $distSetup, $distPortableExe | Select-Object Name, Length, LastWriteTime
    }
    else {
        $portableDir = Join-Path $distDir "sAmavarCHiK_Portable"
        New-Item -ItemType Directory -Path $portableDir -Force | Out-Null
        Copy-Item -Path $builtExe -Destination (Join-Path $portableDir "sAmavarCHiK.exe") -Force
        Copy-Item -Path $webviewDll -Destination (Join-Path $portableDir "WebView2Loader.dll") -Force

        $distPortableZip = Join-Path $distDir "sAmavarCHiK_Portable.zip"
        Compress-Archive -Path "$portableDir\*" -DestinationPath $distPortableZip -Force

        Write-Host "=== Release Complete! ===" -ForegroundColor Green
        Write-Host ("  Installer : {0} ({1:N0} bytes)" -f $distSetup, (Get-Item $distSetup).Length)
        Write-Host ("  Portable  : {0}\ (sAmavarCHiK.exe + WebView2Loader.dll)" -f $portableDir)
        Write-Host ("  Archive   : {0} ({1:N0} bytes)" -f $distPortableZip, (Get-Item $distPortableZip).Length)
    }
}
finally {
    Remove-Item $tempNsisConfig -Force -ErrorAction SilentlyContinue
    $env:PATH = $envBackup.PATH
    if ($null -eq $envBackup.GNU_LINKER) { Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER -ErrorAction SilentlyContinue } else { $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = $envBackup.GNU_LINKER }
    if ($null -eq $envBackup.GNU_FLAGS) { Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS -ErrorAction SilentlyContinue } else { $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = $envBackup.GNU_FLAGS }
    if ($null -eq $envBackup.GNULLVM_LINKER) { Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER -ErrorAction SilentlyContinue } else { $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $envBackup.GNULLVM_LINKER }
    if ($null -eq $envBackup.GNULLVM_FLAGS) { Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS -ErrorAction SilentlyContinue } else { $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS = $envBackup.GNULLVM_FLAGS }
}
