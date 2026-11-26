param([ValidateSet('build','test')][string]$Mode = 'build')
$ErrorActionPreference = 'Continue'
$env:CARGO_TERM_COLOR = 'never'
$started = Get-Date
$timer = [Diagnostics.Stopwatch]::StartNew()
$warnings = 0
$errors = 0
$rc = 1
[Console]::WriteLine("Craft NURBS CN.002 - $Mode")
[Console]::WriteLine('Started: ' + $started.ToString('yyyy-MM-dd HH:mm:ss zzz'))
try {
    $cargo = Get-Command cargo -CommandType Application -ErrorAction Stop
    $cargoArgs = if ($Mode -eq 'build') { @('build','--workspace','--release') } else { @('test','--workspace','--all-targets') }
    & $cargo.Source @cargoArgs 2>&1 | ForEach-Object {
        $line = $_.ToString()
        if ($line -match '^\s*warning(?:\[[^\]]+\])?:') { $warnings++ }
        if ($line -match '^\s*error(?:\[[^\]]+\])?:') { $errors++ }
        [Console]::WriteLine($line)
    }
    $rc = $LASTEXITCODE
    if ($rc -eq 0 -and $Mode -eq 'test') {
        & $cargo.Source test --workspace --doc 2>&1 | ForEach-Object {
            $line = $_.ToString()
            if ($line -match '^\s*warning(?:\[[^\]]+\])?:') { $warnings++ }
            if ($line -match '^\s*error(?:\[[^\]]+\])?:') { $errors++ }
            [Console]::WriteLine($line)
        }
        $rc = $LASTEXITCODE
    }
} catch {
    [Console]::WriteLine('error: ' + $_.Exception.Message)
    $errors++
    $rc = 1
} finally {
    $timer.Stop()
    [Console]::WriteLine('Result: ' + $(if ($rc -eq 0) {'SUCCESS'} else {'FAILED'}))
    [Console]::WriteLine('Finished: ' + (Get-Date).ToString('yyyy-MM-dd HH:mm:ss zzz'))
    [Console]::WriteLine('Duration: ' + $timer.Elapsed.ToString())
    [Console]::WriteLine('Warning lines: ' + $warnings)
    [Console]::WriteLine('Error lines: ' + $errors)
    [Console]::WriteLine('exit_code=' + $rc)
}
exit $rc
