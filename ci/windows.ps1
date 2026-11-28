# Run by .local-ci inside win-sandbox (a throwaway Windows VM): the workspace's tests on the
# VM's NTFS C: drive. win-sandbox sets $ErrorActionPreference = 'Stop'.
$fs = (Get-Volume -DriveLetter C).FileSystem
Write-Output "C: is $fs; $(cargo --version)"
if ($fs -ne 'NTFS') { throw "expected NTFS on C:, got $fs" }
$env:RUSTFLAGS = '-D warnings'
cargo test --workspace --locked --offline
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
