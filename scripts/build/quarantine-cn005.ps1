# CN.006: quarantine only files added by the withdrawn CN.005 candidate.
# Called by check/build after the replacement ZIP has been overlaid.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).ProviderPath
$known = @{
    'crates/color/data/.gitattributes' = @('97CDE51741C4AFB36B8A203DBFD8F58579D006B7CD065330D2E9460DEF548DC7')
    'crates/color/data/FOGRA51.txt' = @('AD472A1C0BDAFD558597FF93EEDA5175805086565AF814CB6346E910E2F25AA5')
    'crates/color/data/FOGRA52.txt' = @('BE4F0732328ED62ADE63EC7F317D3B9E9DAD6BBE2430FEFDDAF0F901D5BA13D6')
    'crates/color/src/cms/measured.rs' = @('F50CE87EBA3DB9859793ACD33A3C216E579078546CAB0D11D365AFCE150F2580')
    'crates/color/src/cms/tests_measured.rs' = @('A88772EE8D478F606E60AD9197B0B9DD22819E519F3FBA900CE33AEB605DB928')
    'crates/color/src/css.rs' = @('BD420DD864DB29C6858E5373E0F63E6E2DCA1C4C9307C92BA4EB69D8CD117A71')
    'crates/pathops/src/thickness.rs' = @('A7C4187D6A7C9A1F3116B021E9AF7D33133D305328FE5FDE1A587FFDF50DC9A4')
    'docs/contracts/color-pathops.md' = @('A5A99D5172FDFAC032BFF2564335B1316D204FC3E1E66A75EDF6A01EFA7D817A')
    'docs/upstream-0.25.1.md' = @('1A45157F41791F7AA12265CAC6B38EB97C60CBCE2FB7A9786D5D1F244047A28A','E5B3C22E12985582F573ECA9FEBDBB12AEF9C15C812731D67EA48714EC2289D3')
}
$pending = @()
foreach ($rel in ($known.Keys | Sort-Object)) {
    $path = Join-Path $root $rel
    if (-not (Test-Path -LiteralPath $path)) { continue }
    $item = Get-Item -LiteralPath $path -Force
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Refusing non-regular CN.005 path: $rel" }
    # Refuse linked parent directories, too.
    $parent = $item.Directory
    while ($parent -and $parent.FullName -ne $root) {
        if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Refusing linked directory: $($parent.FullName)" }
        $parent = $parent.Parent
    }
    if (-not $parent) { throw "Path outside repository: $rel" }
    $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    if ($known[$rel] -notcontains $hash) { throw "CN.005-only file has been locally changed; review manually before continuing: $rel" }
    $pending += $rel
}
if ($pending.Count -gt 0) {
    $backup = Join-Path ([IO.Path]::GetTempPath()) ('craft-nurbs-withdrawn-CN005-' + (Get-Date -Format 'yyyyMMdd_HHmmss_fff') + '-' + [Guid]::NewGuid().ToString('N'))
    [Console]::WriteLine("Backing up withdrawn CN.005-only files to: $backup")
    foreach ($rel in $pending) {
        $dest = Join-Path $backup $rel
        New-Item -ItemType Directory -Path (Split-Path -Parent $dest) -Force | Out-Null
        Move-Item -LiteralPath (Join-Path $root $rel) -Destination $dest
        [Console]::WriteLine("Quarantined: $rel")
    }
}
