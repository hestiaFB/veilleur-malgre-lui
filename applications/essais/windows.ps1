# The Windows application and its screen saver, on a real Windows without a graphics card (Mesa draws, MSYS2 brings it).
param([string]$Installateur, [string]$Images)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Images | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type 'using System.Runtime.InteropServices; public static class Souris { [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, System.UIntPtr e); [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }'
[Souris]::SetProcessDPIAware() | Out-Null
function Photo($nom) {
  $e = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $b = New-Object System.Drawing.Bitmap $e.Width, $e.Height
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size)
  $b.Save("$Images\windows-$nom.png")
  # One point in eight each way: how many colours, and how much of the paper colour of the settings.
  $couleurs = @{}; $papier = 0; $n = 0
  for ($x = 0; $x -lt $e.Width; $x += 8) { for ($y = 0; $y -lt $e.Height; $y += 8) {
    $c = $b.GetPixel($x, $y); $couleurs[$c.ToArgb()] = 1; $n++
    if ($c.R -ge 254 -and [Math]::Abs($c.G - 252) -le 1 -and [Math]::Abs($c.B - 246) -le 1) { $papier++ }
  } }
  $script:Papier = [int](1000 * $papier / $n); $script:Couleurs = $couleurs.Count
  Write-Host "$nom : $($e.Width)x$($e.Height), $script:Couleurs couleurs, papier $script:Papier millièmes"
}
# Opened by the shell, a .scr always gets « /S » and loses its own order: it is started as a plain program, like Windows itself does.
function Lancer($programme, $ordre) {
  $i = New-Object System.Diagnostics.ProcessStartInfo $programme, $ordre; $i.UseShellExecute = $false
  [System.Diagnostics.Process]::Start($i)
}
function Attendre($p, $secondes, $quoi) { if (-not $p.WaitForExit($secondes * 1000)) { $p.Kill(); throw $quoi } }

$p = Start-Process $Installateur -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART" -PassThru; Attendre $p 120 "L'installateur ne finit pas."
$d = "$env:LOCALAPPDATA\Programs\Veilleur"
$choisi = (Get-ItemProperty "HKCU:\Control Panel\Desktop")."SCRNSAVE.EXE"
Write-Host "Écran de veille de Windows : $choisi"
if (-not (Test-Path $choisi) -or $choisi -match " ") { throw "L'écran de veille n'est pas choisi." }
# Only for this computer without a graphics card: the drawing library next to the program.
$mesa = "C:\msys64\ucrt64\bin"; Copy-Item "$mesa\opengl32.dll" $d; $env:PATH = "$mesa;$env:PATH"; $env:GALLIUM_DRIVER = "llvmpipe"

$p = Start-Process "$d\Veilleur.exe" -ArgumentList "--scene", "le_bois", "--capture", "$Images\windows-dessin.png" -PassThru; Attendre $p 90 "Le dessin ne finit pas."
if (-not (Test-Path "$Images\windows-dessin.png")) { throw "Rien n'est dessiné." }
# The preview asked by Windows ends at once.
$p = Lancer $choisi "/p 0"; Attendre $p 20 "L'aperçu ne se ferme pas."
# The settings.
$p = Lancer $choisi "/c:0"; Start-Sleep 12; Photo "reglages"
if ($p.HasExited) { throw "Les réglages se sont fermés seuls." }; $p.Kill()
if ($script:Papier -lt 30) { throw "Le cadre des réglages ne se voit pas." }
# The screen saver, on the whole screen, closes at the first movement.
$p = Lancer $choisi "/s"; Start-Sleep 12; Photo "veille"
if ($p.HasExited) { throw "L'écran de veille s'est fermé seul." }
if ($script:Couleurs -lt 300 -or $script:Papier -gt 5) { throw "L'île ne remplit pas l'écran." }
foreach ($i in 1..5) { [Souris]::mouse_event(1, 40, 25, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 400 }
Attendre $p 10 "L'écran de veille ne se ferme pas au mouvement."
# Leaving: Windows gets no screen saver that no longer exists.
Remove-Item "$d\opengl32.dll"
$p = Start-Process "$d\unins000.exe" -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES" -PassThru; Attendre $p 60 "La désinstallation ne finit pas."; Start-Sleep 5
if ((Get-ItemProperty "HKCU:\Control Panel\Desktop")."SCRNSAVE.EXE") { throw "L'écran de veille reste choisi." }
if (Test-Path "$d\Veilleur.exe") { throw "Le programme reste là." }
Write-Host "Tout est bon."
