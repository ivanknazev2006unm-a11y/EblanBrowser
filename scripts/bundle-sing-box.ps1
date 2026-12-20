param(
    [Parameter(Mandatory = $false)]
    [string]$Destination = (Join-Path $PSScriptRoot '..\dist')
)

$ErrorActionPreference = 'Stop'
$version = '1.14.10'
$asset = "sing-box-$version-windows-amd64.zip"
$url = "https://github.com/SagerNet/sing-box/releases/download/v$version/$asset"
$expectedSha256 = 'd7511909646e200c4e37ca518755d9c111d890eb41db7314e88c92c5f8005a77'
$destinationPath = [System.IO.Path]::GetFullPath($Destination)
$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("EblanBrowser-sing-box-" + [guid]::NewGuid().ToString('N'))

try {
    New-Item -ItemType Directory -Force -Path $destinationPath, $tempRoot | Out-Null
    $archive = Join-Path $tempRoot $asset
    Write-Host "Downloading sing-box $version..."
    Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing

    $actualSha256 = (Get-FileHash -Path $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualSha256 -ne $expectedSha256) {
        throw "sing-box SHA256 mismatch. Expected $expectedSha256, got $actualSha256"
    }

    $expanded = Join-Path $tempRoot 'expanded'
    Expand-Archive -Path $archive -DestinationPath $expanded -Force
    $binary = Get-ChildItem -Path $expanded -Filter 'sing-box.exe' -File -Recurse | Select-Object -First 1
    if (-not $binary) { throw 'sing-box.exe was not found in the verified release archive.' }
    Copy-Item -Path $binary.FullName -Destination (Join-Path $destinationPath 'sing-box.exe') -Force

    $license = Get-ChildItem -Path $expanded -File -Recurse | Where-Object { $_.Name -in @('LICENSE', 'LICENSE.txt', 'COPYING') } | Select-Object -First 1
    if ($license) {
        Copy-Item -Path $license.FullName -Destination (Join-Path $destinationPath 'LICENSE-sing-box.txt') -Force
    } else {
        Invoke-WebRequest -Uri "https://raw.githubusercontent.com/SagerNet/sing-box/v$version/LICENSE" -OutFile (Join-Path $destinationPath 'LICENSE-sing-box.txt') -UseBasicParsing
    }

    $notice = @(
        'EblanBrowser bundles sing-box as its browser-only proxy engine.',
        'sing-box is licensed under GPL-3.0-or-later.',
        "Source code: https://github.com/SagerNet/sing-box/tree/v$version",
        "Binary: $url",
        "SHA256: $expectedSha256"
    ) -join [Environment]::NewLine
    [System.IO.File]::WriteAllText((Join-Path $destinationPath 'THIRD-PARTY-NOTICES.txt'), $notice, [System.Text.UTF8Encoding]::new($false))
    Write-Host "sing-box $version verified and copied to $destinationPath"
}
finally {
    if (Test-Path $tempRoot) { Remove-Item -Path $tempRoot -Recurse -Force -ErrorAction SilentlyContinue }
}
