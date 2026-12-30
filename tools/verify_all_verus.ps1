param(
    [string]$TargetFile = "",
    [string]$VerusExe = "C:\Dev\dungeon-rpg\tools\verus\verus.exe"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")

if (-not (Test-Path $VerusExe)) {
    $cmd = Get-Command verus -ErrorAction SilentlyContinue
    if ($cmd) {
        $VerusExe = $cmd.Source
    } else {
        Write-Error "No se encontro verus.exe en $VerusExe ni en PATH"
        exit 1
    }
}

$Targets = if ([string]::IsNullOrWhiteSpace($TargetFile)) {
    @(
        "verus/verified_tag.rs",
        "verus/verified_utf8.rs",
        "verus/verified_swar.rs",
        "verus/verified_ptr.rs",
        "verus/verified_arena.rs"
    )
} else {
    @($TargetFile)
}

$AntiCheatPatterns = @(
    '\b(assume|admit)\s*\(',
    'external_body',
    'external_fn_specification',
    '\bunsafe\b',
    '#!\[allow\(',
    '#\[allow\('
)

$totalVerified = 0

Push-Location $RepoRoot
try {
    foreach ($t in $Targets) {
        if (-not (Test-Path $t)) {
            Write-Host "FAILED (missing target): $t" -ForegroundColor Red
            exit 1
        }

        $lineNum = 0
        foreach ($line in Get-Content $t) {
            $lineNum++
            $trimmed = $line.TrimStart()
            if ($trimmed.StartsWith("//")) {
                continue
            }
            $codeOnly = ($line -split '//', 2)[0]
            foreach ($pat in $AntiCheatPatterns) {
                if ($codeOnly -match $pat) {
                    Write-Host "FAILED (anti-cheat violation '$pat' at ${t}:${lineNum}): $line" -ForegroundColor Red
                    exit 1
                }
            }
        }

        $vArgs = @(
            "--no-cheating",
            "--no-external-by-default",
            "-V", "spinoff-all",
            "-V", "check-api-safety",
            "--rlimit", "10",
            "-D", "warnings",
            "--crate-type=lib"
        )

        Write-Host "`n=== VERUS (STRICT): $t ===" -ForegroundColor Cyan
        $out = & $VerusExe @vArgs $t 2>&1
        $rc = $LASTEXITCODE
        $out | ForEach-Object { Write-Host $_ }

        if ($rc -ne 0) {
            Write-Host "FAILED: $t" -ForegroundColor Red
            exit $rc
        }

        $joined = ($out -join "`n")
        if ($joined -match '(?m)^warning:') {
            Write-Host "FAILED (warnings detected): $t" -ForegroundColor Red
            exit 1
        }

        if ($joined -match 'verification results::\s+([1-9]\d*)\s+verified,\s+0\s+errors') {
            $totalVerified += [int]$Matches[1]
        } else {
            Write-Host "FAILED (no verified items or non-zero errors): $t" -ForegroundColor Red
            exit 1
        }
    }

    Write-Host "`nALL_VERUS_TARGETS_OK ($($Targets.Count)/$($Targets.Count) files, $totalVerified verified, 0 errors, 0 warnings)" -ForegroundColor Green
    exit 0
} finally {
    Pop-Location
}
