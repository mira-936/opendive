# Builds the Microsoft Store package, an MSIX, from the program that `cargo build --release` made.
#
#   powershell -File native/installer/windows-msix.ps1 [-Program path\to\the.exe]
#
# The Store gives the app its identity, publisher and publisher name, in Partner Center under
# Product identity, and its name is the one reserved there. They are taken from STORE_IDENTITY_NAME,
# STORE_PUBLISHER, STORE_PUBLISHER_NAME and STORE_DISPLAY_NAME, which the release sets from the
# repository's variables; without them the package is built under stand-in names, only to see that
# it builds. It is not signed: the Store signs what it hands out. It needs makeappx.exe from the
# Windows SDK, which GitHub's Windows machines have. The package is written to target\release\store,
# apart from the installers the website hands out.

param([string]$Program)

$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
if (-not $Program) { $Program = Join-Path $root 'target\release\opendive.exe' }
$Program = (Resolve-Path $Program).Path

# The version is the workspace's, the one line that starts so in Cargo.toml. The Store wants four
# numbers, the last one 0.
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"$').Matches[0].Groups[1].Value
$fields = @{
    Name                 = if ($env:STORE_IDENTITY_NAME) { $env:STORE_IDENTITY_NAME } else { 'opendive.standin' }
    Publisher            = if ($env:STORE_PUBLISHER) { $env:STORE_PUBLISHER } else { 'CN=opendive' }
    DisplayName          = if ($env:STORE_DISPLAY_NAME) { $env:STORE_DISPLAY_NAME } else { 'opendive' }
    PublisherDisplayName = if ($env:STORE_PUBLISHER_NAME) { $env:STORE_PUBLISHER_NAME } else { 'opendive' }
    Version              = "$version.0"
}

# The newest SDK's tool, for this computer's kind of processor.
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$makeappx = Get-ChildItem $kits -Filter makeappx.exe -Recurse | Where-Object { $_.Directory.Name -eq 'x64' } |
    Sort-Object { [version]$_.Directory.Parent.Name } -ErrorAction SilentlyContinue | Select-Object -Last 1
if (-not $makeappx) { throw "makeappx.exe is not in ${kits}: install the Windows SDK." }

$out = Join-Path $root 'target\release\store'
$layout = Join-Path $out 'layout'
if (Test-Path $layout) { Remove-Item -Recurse -Force $layout }
New-Item -ItemType Directory -Force (Join-Path $layout 'icons') | Out-Null

Copy-Item $Program (Join-Path $layout 'opendive.exe')
Copy-Item (Join-Path $root 'native\icons\store\*.png') (Join-Path $layout 'icons')
$manifest = Get-Content -Raw (Join-Path $PSScriptRoot 'AppxManifest.xml')
foreach ($field in $fields.Keys) {
    $manifest = $manifest.Replace("{{$field}}", [Security.SecurityElement]::Escape($fields[$field]))
}
[IO.File]::WriteAllText((Join-Path $layout 'AppxManifest.xml'), $manifest)

$msix = Join-Path $out "opendive_${version}_x64.msix"
& $makeappx.FullName pack /o /h SHA256 /d $layout /p $msix | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Remove-Item -Recurse $layout
Write-Output $msix
