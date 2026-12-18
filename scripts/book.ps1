[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet("build", "serve", "clean", "test", "version")]
    [string]$Command = "build",

    [switch]$Open,

    [string]$Output,

    [ValidateRange(1, 65535)]
    [int]$Port = 3000,

    [switch]$NativeWatcher,

    [string]$Chapter
)

$ErrorActionPreference = "Stop"

$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$mdbook = Join-Path $projectRoot "tools\bin\mdbook.exe"

if (-not (Test-Path -LiteralPath $mdbook)) {
    throw "Không tìm thấy mdBook tại '$mdbook'. Tải mdbook.exe và đặt vào tools\\bin."
}

function Invoke-MdBook {
    param([string[]]$Arguments)

    & $mdbook @Arguments
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}

Push-Location $projectRoot
try {
    switch ($Command) {
        "build" {
            $arguments = @("build")
            if ($Output) { $arguments += @("--dest-dir", $Output) }
            if ($Open) { $arguments += "--open" }
            Invoke-MdBook $arguments
        }

        "serve" {
            $arguments = @("serve", "--port", $Port)
            if ($Output) { $arguments += @("--dest-dir", $Output) }
            if ($Open) { $arguments += "--open" }
            if ($NativeWatcher) { $arguments += @("--watcher", "native") }
            Invoke-MdBook $arguments
        }

        "clean" {
            if ($Output) {
                throw "Tác vụ clean chỉ xóa thư mục build mặc định trong book.toml; không dùng cùng -Output."
            }
            Invoke-MdBook @("clean")
        }

        "test" {
            Push-Location (Join-Path $projectRoot "packages\trpl")
            try {
                cargo build
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            }
            finally {
                Pop-Location
            }

            $arguments = @("test", "--library-path", "packages/trpl/target/debug/deps")
            if ($Chapter) { $arguments += @("--chapter", $Chapter) }
            Invoke-MdBook $arguments
        }

        "version" {
            Invoke-MdBook @("--version")
        }
    }
}
finally {
    Pop-Location
}
