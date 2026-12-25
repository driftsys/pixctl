# Takes the screenshots of src/ with Microsoft Edge on Windows: see README.md.
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$userData = Join-Path ([IO.Path]::GetTempPath()) 'pixctl-screenshots'
foreach ($font in 'segoeui', 'calibri', 'consola', 'tahoma', 'verdana', 'arial') {
    # Without the font, Edge would use another one, and the results per font
    # would be wrong.
    if (-not (Test-Path "$env:windir\Fonts\$font.ttf")) { throw "missing font: $font.ttf" }
}
foreach ($shot in Import-Csv "$here\shots.csv") {
    $png = "$here\png\$($shot.name).png"
    $page = ([Uri]"$here\src\$($shot.name).html").AbsoluteUri
    if (Test-Path $png) { Remove-Item $png }
    Start-Process $edge -Wait -ArgumentList '--headless=new', '--no-first-run',
        "--force-device-scale-factor=$($shot.scale)",
        "--window-size=$($shot.width),$($shot.height)",
        "--user-data-dir=`"$userData`"", "--screenshot=`"$png`"", $page
    if (-not (Test-Path $png)) { throw "no screenshot: $($shot.name)" }
}
