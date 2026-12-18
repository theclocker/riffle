# Recompiles gpui's Direct3D shaders for Linux cross-builds (see README.md
# in build/windows-shaders). Run on Windows with the Windows SDK installed,
# after `cargo fetch`.
$ErrorActionPreference = 'Stop'
$fxc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\fxc.exe" |
    Sort-Object FullName | Select-Object -Last 1
$source = Get-ChildItem "$env:USERPROFILE\.cargo\registry\src\*\gpui_renderer_d3d11-0.3.0\src\shaders.hlsl" |
    Select-Object -First 1
$out = Join-Path $PSScriptRoot 'windows-shaders'
$modules = 'quad', 'opaque_quad', 'shadow', 'path_tile', 'underline',
    'monochrome_sprite', 'subpixel_sprite', 'polychrome_sprite'
foreach ($module in $modules) {
    foreach ($stage in @(@('vertex', 'vs'), @('fragment', 'ps'))) {
        & $fxc.FullName /nologo /T "$($stage[1])_4_1" /E "${module}_$($stage[0])" `
            /Fo (Join-Path $out "${module}_$($stage[1]).cso") /O3 $source.FullName | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "fxc failed for $module $($stage[0])" }
    }
}
Write-Host "Compiled $($modules.Count * 2) shaders into $out"
