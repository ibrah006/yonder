Refresh-Path
if (-not (Has php)) { Missing 'PHP is not installed' }
$version = Starts php @('--version')
if (-not ((& php -m) -contains 'zip')) { Missing 'PHP is installed, but its zip extension (which Composer needs) is off' }
Found $version
