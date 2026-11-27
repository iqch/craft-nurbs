param([ValidateSet('build','test','release')][string]$Mode = 'build')
$ErrorActionPreference = 'Continue'
$env:CARGO_TERM_COLOR = 'never'
$revision = 'CN.004'
$commitMessage = 'CN.004: Add parallel ROI rendering and progressive raster bands'
# Regenerate the exact file list for every new (possibly cumulative) delta. Do not stage local files by default.
$revisionFiles = @(
    'AGENTS.md'
    'CHANGELOG.md'
    'README.md'
    'crates/craft-nurbs-math/src/lib.rs'
    'crates/craft-nurbs-math/src/nurbs.rs'
    'crates/craft-nurbs-math/src/nurbs/path.rs'
    'crates/craft-nurbs-math/src/nurbs/path/paste.rs'
    'crates/craft-nurbs-math/src/nurbs/path/sampling.rs'
    'crates/craft-nurbs-math/src/nurbs/path/sampling/tests.rs'
    'crates/craft-nurbs/examples/native_curve.rs'
    'crates/craft-nurbs/src/bands.rs'
    'crates/craft-nurbs/src/colored.rs'
    'crates/craft-nurbs/src/lib.rs'
    'crates/craft-nurbs/src/prepare.rs'
    'crates/craft-nurbs/src/raster.rs'
    'crates/craft-nurbs/tests/bands.rs'
    'crates/craft-nurbs/tests/portable.rs'
    'docs/contracts/README.md'
    'docs/contracts/colored-nurbs.md'
    'docs/contracts/compatibility.md'
    'docs/contracts/geometry.md'
    'docs/contracts/rasterization.md'
    'docs/integration.md'
    'scripts/build/build.cmd'
    'scripts/build/cargo-output.ps1'
)
$started = Get-Date
$timer = [Diagnostics.Stopwatch]::StartNew()
$script:warnings = 0
$script:errors = 0
$rc = 1

function Invoke-CargoStep {
    param([string]$Label, [string[]]$Arguments)
    [Console]::WriteLine('--- ' + $Label + ' ---')
    [Console]::WriteLine('cargo ' + ($Arguments -join ' '))
    $stepTimer = [Diagnostics.Stopwatch]::StartNew()
    $previousWarnings = $script:warnings
    $previousErrors = $script:errors
    & $cargo.Source @Arguments 2>&1 | ForEach-Object {
        $line = $_.ToString()
        if ($line -match '^\s*warning(?:\[[^\]]+\])?:') { $script:warnings++ }
        if ($line -match '^\s*error(?:\[[^\]]+\])?:') { $script:errors++ }
        [Console]::WriteLine($line)
    }
    $stepRc = $LASTEXITCODE
    $stepTimer.Stop()
    $stepWarnings = $script:warnings - $previousWarnings
    $stepErrors = $script:errors - $previousErrors
    [Console]::WriteLine("Step finished: $Label; duration=$($stepTimer.Elapsed); warnings=$stepWarnings; errors=$stepErrors; cargo_exit=$stepRc")
    if ($stepRc -ne 0) { throw "$Label failed (cargo exit $stepRc)." }
    if ($stepWarnings -ne 0 -or $stepErrors -ne 0) { throw "$Label reported diagnostics; fix them before continuing." }
}

function Assert-StagedFiles {
    $staged = @(& $git.Source -c core.quotepath=false diff --cached --no-renames --name-only --)
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect Git index.' }
    $unexpected = @($staged | Where-Object { $revisionFiles -cnotcontains $_ })
    if ($unexpected.Count -gt 0) { throw ('Unrelated staged files; review the index before rerunning: ' + ($unexpected -join ', ')) }
}

[Console]::WriteLine("Craft NURBS $revision - $Mode")
[Console]::WriteLine('Started: ' + $started.ToString('yyyy-MM-dd HH:mm:ss zzz'))
try {
    $cargo = Get-Command cargo -CommandType Application -ErrorAction Stop
    if ($Mode -eq 'release') {
        $git = Get-Command git -CommandType Application -ErrorAction Stop
        $repoRoot = & $git.Source rev-parse --show-toplevel
        if ($LASTEXITCODE -ne 0) { throw 'Not a Git repository.' }
        if ((Resolve-Path -LiteralPath $repoRoot -ErrorAction Stop).ProviderPath -ne (Get-Location).ProviderPath) { throw 'Run from the Craft NURBS repository root.' }
        $branch = & $git.Source symbolic-ref --quiet --short HEAD
        if ($LASTEXITCODE -ne 0) { throw 'Detached HEAD; select a branch before committing.' }
        foreach ($state in @('MERGE_HEAD','CHERRY_PICK_HEAD','REVERT_HEAD','rebase-merge','rebase-apply','sequencer')) {
            $statePath = & $git.Source rev-parse --git-path $state
            if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect Git operation state.' }
            if (Test-Path -LiteralPath $statePath) { throw "Git operation in progress: $state" }
        }
        foreach ($path in $revisionFiles) {
            if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing revision file: $path" }
        }
        Assert-StagedFiles
        [Console]::WriteLine("Branch: $branch; commit: $commitMessage")
    }
    if ($Mode -eq 'test' -or $Mode -eq 'release') {
        Invoke-CargoStep 'CHECK 1/2: workspace tests' @('test','--locked','--workspace','--all-targets')
        Invoke-CargoStep 'CHECK 2/2: doctests' @('test','--locked','--workspace','--doc')
    }
    if ($Mode -eq 'build' -or $Mode -eq 'release') {
        Invoke-CargoStep 'BUILD: optimized release' @('build','--locked','--workspace','--release')
    }
    if ($Mode -eq 'release') {
        [Console]::WriteLine('--- COMMIT: validated revision files only ---')
        Assert-StagedFiles
        & $git.Source add -- @revisionFiles
        if ($LASTEXITCODE -ne 0) { throw 'git add failed.' }
        Assert-StagedFiles
        & $git.Source diff --cached --stat
        if ($LASTEXITCODE -ne 0) { throw 'git diff failed.' }
        & $git.Source diff --cached --quiet --
        $diffRc = $LASTEXITCODE
        if ($diffRc -eq 1) {
            & $git.Source commit -m $commitMessage
            if ($LASTEXITCODE -ne 0) { throw 'git commit failed; staged changes are retained.' }
        } elseif ($diffRc -eq 0) {
            [Console]::WriteLine('No revision changes to commit.')
        } else { throw 'Cannot determine staged changes.' }
        & $git.Source log -1 --oneline
        if ($LASTEXITCODE -ne 0) { throw 'Cannot display last commit.' }
        [Console]::WriteLine('Remaining working-tree changes (if any, outside the revision):')
        & $git.Source status --short
        if ($LASTEXITCODE -ne 0) { throw 'Cannot display Git status.' }
        [Console]::WriteLine('Local commit only; no push or tag.')
    }
    $rc = 0
} catch {
    [Console]::WriteLine('error: ' + $_.Exception.Message)
    $script:errors++
    $rc = 1
} finally {
    $timer.Stop()
    [Console]::WriteLine('Result: ' + $(if ($rc -eq 0) {'SUCCESS'} else {'FAILED'}))
    [Console]::WriteLine('Finished: ' + (Get-Date).ToString('yyyy-MM-dd HH:mm:ss zzz'))
    [Console]::WriteLine('Duration: ' + $timer.Elapsed.ToString())
    [Console]::WriteLine('Warning lines: ' + $script:warnings)
    [Console]::WriteLine('Error lines: ' + $script:errors)
    [Console]::WriteLine('exit_code=' + $rc)
}
exit $rc
