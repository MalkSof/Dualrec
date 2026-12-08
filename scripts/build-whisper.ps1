# Compila whisper-cli (whisper.cpp, licencia MIT) y lo deja como sidecar de Tauri
# en apps/desktop/src-tauri/binaries/whisper-<triple>.exe. Lo usa la transcripción.
#
#   powershell -ExecutionPolicy Bypass -File scripts/build-whisper.ps1
#
# Necesita git y CMake. Con la toolchain GNU de Rust usa gcc y ninja (WinLibs);
# con la de MSVC, Visual Studio. El ejecutable sale estático (no pide DLL ni el
# runtime de Visual C++) y necesita un procesador con AVX2.
param(
    [string]$Source = "",   # carpeta con whisper.cpp ya descargado (opcional)
    [int]$Jobs = 4
)

$ErrorActionPreference = "Stop"
$tag = "v1.9.6"
$commit = "96ec4d9823e9d0211944172da35f9f29134af990"

function Invoke-Native([string]$Exe, [string[]]$Arguments) {
    # git y cmake escriben avisos por stderr: solo cuenta el código de salida.
    $ErrorActionPreference = "Continue"
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Exe terminó con código $LASTEXITCODE" }
}

$triple = (& rustc -vV | Select-String "^host: ").ToString().Substring(6).Trim()
$binDir = Join-Path $PSScriptRoot "..\apps\desktop\src-tauri\binaries"
New-Item -ItemType Directory -Force $binDir | Out-Null
$target = Join-Path $binDir "whisper-$triple.exe"

$work = Join-Path ([System.IO.Path]::GetTempPath()) ("dualrec-whisper-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force $work | Out-Null
try {
    if (-not $Source) {
        $Source = Join-Path $work "src"
        Invoke-Native git @("-c", "advice.detachedHead=false", "clone", "--quiet", "--depth", "1", "--branch", $tag, "https://github.com/ggml-org/whisper.cpp", $Source)
    }
    $head = (& git -C $Source rev-parse HEAD).Trim()
    if ($head -ne $commit) { throw "whisper.cpp no está en el commit esperado ($head)" }

    $build = Join-Path $work "build"
    $config = @(
        "-S", $Source, "-B", $build,
        "-DCMAKE_BUILD_TYPE=Release", "-DBUILD_SHARED_LIBS=OFF",
        "-DGGML_NATIVE=OFF", "-DGGML_OPENMP=OFF", "-DGGML_CCACHE=OFF",
        "-DGGML_SSE42=ON", "-DGGML_AVX=ON", "-DGGML_AVX2=ON", "-DGGML_BMI2=ON", "-DGGML_FMA=ON", "-DGGML_F16C=ON",
        "-DWHISPER_BUILD_TESTS=OFF", "-DWHISPER_BUILD_SERVER=OFF", "-DWHISPER_BUILD_EXAMPLES=ON"
    )
    if ($triple -like "*-gnu") {
        $config += @("-G", "Ninja", "-DCMAKE_C_COMPILER=gcc", "-DCMAKE_CXX_COMPILER=g++", "-DCMAKE_EXE_LINKER_FLAGS=-static -s")
    } else {
        $config += @("-A", "x64", "-DCMAKE_POLICY_DEFAULT_CMP0091=NEW", "-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded")
    }
    Invoke-Native cmake $config
    Invoke-Native cmake @("--build", $build, "--config", "Release", "--target", "whisper-cli", "--parallel", "$Jobs")

    $exe = Get-ChildItem $build -Recurse -Filter whisper-cli.exe | Select-Object -First 1
    if (-not $exe) { throw "No se generó whisper-cli.exe" }
    Copy-Item -LiteralPath $exe.FullName -Destination $target -Force
    $mb = [math]::Round((Get-Item $target).Length / 1MB, 1)
    Write-Output "Listo: $target ($mb MB)"
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
