# Instala la ultima version de Dualrec desde GitHub.
# Uso:  irm https://dualrec.malkadigital.com/install.ps1 | iex
# Baja el instalador oficial del release, comprueba su huella SHA-256
# contra la que publica GitHub, lo instala para el usuario actual y abre Dualrec.

& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    Write-Host ''
    Write-Host 'Dualrec - instalador' -ForegroundColor Magenta

    if (Get-Process -Name dualrec -ErrorAction SilentlyContinue) {
        Write-Host 'Dualrec esta abierto. Cerralo y volve a correr el comando.' -ForegroundColor Yellow
        return
    }

    $release = Invoke-RestMethod -UseBasicParsing -Uri 'https://api.github.com/repos/MalkSof/Dualrec/releases/latest' -Headers @{ 'User-Agent' = 'dualrec-install' }
    $asset = $release.assets | Where-Object { $_.name -eq 'Dualrec-setup.exe' } | Select-Object -First 1
    if (-not $asset) { throw 'No encontre el instalador en el ultimo release.' }

    $dir = Join-Path $env:TEMP ('dualrec-install-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $dir | Out-Null
    $exe = Join-Path $dir 'Dualrec-setup.exe'

    try {
        Write-Host "Bajando Dualrec $($release.tag_name)..."
        Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $exe

        if ($asset.digest -match '^sha256:([0-9a-fA-F]{64})$') {
            $got = (Get-FileHash -Algorithm SHA256 -Path $exe).Hash
            if ($got -ne $Matches[1].ToUpper()) { throw 'La huella del archivo no coincide con la publicada. No se instalo nada.' }
            Write-Host 'Archivo verificado.'
        } else {
            throw 'GitHub no informo la huella del archivo. No se instalo nada.'
        }

        Write-Host 'Instalando...'
        $p = Start-Process -FilePath $exe -ArgumentList '/S' -Wait -PassThru
        if ($p.ExitCode -ne 0) { throw "El instalador termino con error ($($p.ExitCode))." }
    } finally {
        Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
    }

    $app = Join-Path $env:LOCALAPPDATA 'Dualrec\dualrec.exe'
    Write-Host 'Listo: Dualrec quedo instalado.' -ForegroundColor Green
    if (Test-Path $app) { Start-Process -FilePath $app }
}
