# Deno's release zip from GitHub, unpacked with Windows' own unzip (its installer's tar
# can choke on what it downloads).
Step "installing Deno for $env:USERNAME"
$bin = Join-Path $HOME '.deno\bin'
New-Item -ItemType Directory -Force $bin | Out-Null
$zip = Join-Path $env:TEMP 'deno.zip'
Invoke-WebRequest -UseBasicParsing 'https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip' -OutFile $zip
Expand-Archive -LiteralPath $zip -DestinationPath $bin -Force
Remove-Item -LiteralPath $zip -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $bin 'deno.exe'))) { Fail "Deno didn't unpack into $bin" }
