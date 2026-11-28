# Jw_cad 外部変形（JWC_TEMP.TXT）と zumen CLI を連携する補助スクリプト。
#
# Jw_cad 外部変形の公開されている作法に従い、JWC_TEMP.TXT を Shift_JIS（CP932）・CRLF で読み書きする。
# 図面の生成・変換・チェックはすべて `zumen serve --stdio` に任せ、アプリ側で DXF バイト列を直接組み立てない。
#
# モード:
#   selection-to-dxf : JWC_TEMP.TXT の線分・円・円弧・点・文字を zumen の create + apply で DXF 化し、
#                      要約注記を JWC_TEMP.TXT へ返す。
#   check-file       : 指定した図面ファイル（JWW・DXF・DWG・SXF）を zumen で開き、
#                      任意のプロファイルチェック結果または抽出図形を JWC_TEMP.TXT へ返す。

[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [ValidateSet('selection-to-dxf', 'check-file')]
    [string]$Mode = 'selection-to-dxf',

    [Parameter(Mandatory = $true)]
    [string]$Cli,

    [Parameter(Mandatory = $true)]
    [string]$TempFile,

    [Parameter(Mandatory = $false)]
    [string]$OutDxf = '',

    [Parameter(Mandatory = $false)]
    [string]$TargetFile = '',

    [Parameter(Mandatory = $false)]
    [string]$Profile = '',

    [Parameter(Mandatory = $false)]
    [string]$ProfileId = 'mlit-cad',

    [Parameter(Mandatory = $false)]
    [string]$ProfileEdition = '2025-12',

    [Parameter(Mandatory = $false)]
    [switch]$ImportGeometry,

    [Parameter(Mandatory = $false)]
    [switch]$ReplaceSelection
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# .NET 8/10（PowerShell 7）で CP932（Shift_JIS）を有効化する
$codePagesType = [Type]::GetType('System.Text.CodePagesEncodingProvider, System.Text.Encoding.CodePages')
if ($null -ne $codePagesType) {
    [System.Text.Encoding]::RegisterProvider($codePagesType::Instance)
}
$cp932 = [System.Text.Encoding]::GetEncoding(932)
$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
$inv = [System.Globalization.CultureInfo]::InvariantCulture

function Format-Num([double]$Value) {
    if ([Math]::Abs($Value) -lt 1e-12) {
        $Value = 0.0
    }
    $Value.ToString('0.######', $inv)
}

function Parse-Double([string]$Token, [ref]$Out) {
    [double]::TryParse($Token, [System.Globalization.NumberStyles]::Float, $inv, $Out)
}

function Read-JwcTemp([string]$Path) {
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    $text = $cp932.GetString($bytes)
    $lines = $text -split "`r?`n"

    $state = @{
        layerGroup = '0'
        layer      = '0'
        color      = 1
        lineType   = 1
        textType   = 1
    }
    $textHeights = @(2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0)
    $hpPoints = [System.Collections.Generic.List[double[]]]::new()
    $bbox = $null
    $entities = [System.Collections.Generic.List[hashtable]]::new()
    $commentCount = 0
    $skippedCount = 0

    foreach ($rawLine in $lines) {
        $line = $rawLine.TrimEnd("`r")
        $trimmed = $line.Trim()
        if ($trimmed -eq '') {
            continue
        }
        if ($trimmed.StartsWith('#')) {
            $commentCount++
            continue
        }
        # ヘッダー・設定・指示点
        if ($trimmed -eq 'hq' -or $trimmed -eq 'hd') {
            continue
        }
        if ($trimmed -match '^hk\s+' -or $trimmed -match '^hs\s+' -or $trimmed -match '^hc[wdc]\s+' -or $trimmed -match '^h#') {
            continue
        }
        if ($trimmed -match '^hch\s+(.+)$') {
            $parts = $Matches[1].Trim() -split '\s+'
            for ($i = 0; $i -lt [Math]::Min($parts.Length, 10); $i++) {
                $val = 0.0
                if ((Parse-Double $parts[$i] ([ref]$val)) -and $val -gt 0.0) {
                    $textHeights[$i] = $val
                }
            }
            continue
        }
        if ($trimmed -match '^hn\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)$') {
            $x1 = 0.0; $y1 = 0.0; $x2 = 0.0; $y2 = 0.0
            if ((Parse-Double $Matches[1] ([ref]$x1)) -and (Parse-Double $Matches[2] ([ref]$y1)) -and
                (Parse-Double $Matches[3] ([ref]$x2)) -and (Parse-Double $Matches[4] ([ref]$y2))) {
                $bbox = @($x1, $y1, $x2, $y2)
            }
            continue
        }
        if ($trimmed -match '^hp\d+-?\s+(\S+)\s+(\S+)$') {
            $px = 0.0; $py = 0.0
            if ((Parse-Double $Matches[1] ([ref]$px)) -and (Parse-Double $Matches[2] ([ref]$py))) {
                $hpPoints.Add(@($px, $py))
            }
            continue
        }
        if ($trimmed -match '^lg([0-9a-fA-F])$') {
            $state.layerGroup = $Matches[1].ToLowerInvariant()
            continue
        }
        if ($trimmed -match '^ly([0-9a-fA-F])$') {
            $state.layer = $Matches[1].ToLowerInvariant()
            continue
        }
        if ($trimmed -match '^lc(\d+)$') {
            $state.color = [int]$Matches[1]
            continue
        }
        if ($trimmed -match '^lt(\d+)$') {
            $state.lineType = [int]$Matches[1]
            continue
        }
        if ($trimmed -match '^cn(\d+)(?:\s|$)') {
            $idx = [int]$Matches[1]
            if ($idx -ge 1 -and $idx -le 10) {
                $state.textType = $idx
            }
            continue
        }

        # 文字: ch <x> <y> <dx> <dy> "<text>
        if ($trimmed -match '^ch\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+"(.*)$') {
            $x = 0.0; $y = 0.0; $dx = 0.0; $dy = 0.0
            if ((Parse-Double $Matches[1] ([ref]$x)) -and (Parse-Double $Matches[2] ([ref]$y)) -and
                (Parse-Double $Matches[3] ([ref]$dx)) -and (Parse-Double $Matches[4] ([ref]$dy))) {
                $content = $Matches[5]
                if ($content -ne '') {
                    $rot = 0.0
                    if ($dx -ne 0.0 -or $dy -ne 0.0) {
                        $rot = [Math]::Atan2($dy, $dx) * 180.0 / [Math]::PI
                    }
                    $h = $textHeights[$state.textType - 1]
                    $entities.Add(@{
                        shape    = 'text'
                        content  = $content
                        position = @($x, $y)
                        height   = $h
                        rotation = $rot
                    })
                }
                continue
            }
        }

        # 点: pt <x> <y> [...]
        if ($trimmed -match '^pt\s+(\S+)\s+(\S+)(?:\s|$)') {
            $x = 0.0; $y = 0.0
            if ((Parse-Double $Matches[1] ([ref]$x)) -and (Parse-Double $Matches[2] ([ref]$y))) {
                $entities.Add(@{
                    shape    = 'point'
                    position = @($x, $y)
                    rotation = 0.0
                })
                continue
            }
        }

        # 円・円弧: ci <cx> <cy> <r> [<startDeg> <endDeg> <flatness> <angleDeg>]
        if ($trimmed -match '^ci\s+(.+)$') {
            $parts = $Matches[1].Trim() -split '\s+'
            if ($parts.Length -eq 3) {
                $cx = 0.0; $cy = 0.0; $r = 0.0
                if ((Parse-Double $parts[0] ([ref]$cx)) -and (Parse-Double $parts[1] ([ref]$cy)) -and
                    (Parse-Double $parts[2] ([ref]$r)) -and $r -gt 0.0) {
                    $entities.Add(@{
                        shape  = 'circle'
                        center = @($cx, $cy)
                        radius = $r
                    })
                    continue
                }
            }
            elseif ($parts.Length -ge 7) {
                $cx = 0.0; $cy = 0.0; $r = 0.0; $sa = 0.0; $ea = 0.0; $flat = 1.0; $ang = 0.0
                if ((Parse-Double $parts[0] ([ref]$cx)) -and (Parse-Double $parts[1] ([ref]$cy)) -and
                    (Parse-Double $parts[2] ([ref]$r)) -and (Parse-Double $parts[3] ([ref]$sa)) -and
                    (Parse-Double $parts[4] ([ref]$ea)) -and (Parse-Double $parts[5] ([ref]$flat)) -and
                    (Parse-Double $parts[6] ([ref]$ang)) -and $r -gt 0.0 -and [Math]::Abs($flat - 1.0) -lt 1e-9) {
                    $entities.Add(@{
                        shape       = 'arc'
                        center      = @($cx, $cy)
                        radius      = $r
                        start_angle = $sa + $ang
                        end_angle   = $ea + $ang
                    })
                    continue
                }
            }
            $skippedCount++
            continue
        }

        # 線分: <x1> <y1> <x2> <y2>
        $tokens = $trimmed -split '\s+'
        if ($tokens.Length -eq 4) {
            $x1 = 0.0; $y1 = 0.0; $x2 = 0.0; $y2 = 0.0
            if ((Parse-Double $tokens[0] ([ref]$x1)) -and (Parse-Double $tokens[1] ([ref]$y1)) -and
                (Parse-Double $tokens[2] ([ref]$x2)) -and (Parse-Double $tokens[3] ([ref]$y2))) {
                $entities.Add(@{
                    shape = 'line'
                    start = @($x1, $y1)
                    end   = @($x2, $y2)
                })
                continue
            }
        }

        # 未対応の図形行は黙って捨てず、件数を数えて注記で報告する
        $skippedCount++
    }

    # 注記の配置位置: hp1 -> 選択範囲の左上 + 5 mm -> 原点 (0, 0)
    $anchor = @(0.0, 0.0)
    if ($hpPoints.Count -gt 0) {
        $anchor = $hpPoints[0]
    }
    elseif ($null -ne $bbox) {
        $anchor = @($bbox[0], $bbox[3] + 5.0)
    }

    return @{
        entities     = $entities
        anchor       = $anchor
        commentCount = $commentCount
        skippedCount = $skippedCount
    }
}

function Write-JwcTemp([string]$Path, [string[]]$OutputLines) {
    $joined = ($OutputLines -join "`r`n") + "`r`n"
    $bytes = $cp932.GetBytes($joined)
    [System.IO.File]::WriteAllBytes($Path, $bytes)
}

function Start-ZumenStdio([string]$CliPath) {
    $psi = [System.Diagnostics.ProcessStartInfo]::new($CliPath)
    $psi.ArgumentList.Add('serve')
    $psi.ArgumentList.Add('--stdio')
    $psi.RedirectStandardInput = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.StandardInputEncoding = $utf8NoBom
    $psi.StandardOutputEncoding = $utf8NoBom

    $proc = [System.Diagnostics.Process]::Start($psi)
    return @{
        proc   = $proc
        nextId = 1
    }
}

function Invoke-ZumenRpc([hashtable]$Conn, [string]$Method, [hashtable]$Params) {
    $id = $Conn.nextId
    $Conn.nextId = $id + 1
    $payload = @{
        jsonrpc = '2.0'
        id      = $id
        method  = $Method
        params  = $Params
    } | ConvertTo-Json -Depth 20 -Compress
    $Conn.proc.StandardInput.WriteLine($payload)
    $Conn.proc.StandardInput.Flush()

    while ($null -ne ($line = $Conn.proc.StandardOutput.ReadLine())) {
        $msg = $line | ConvertFrom-Json
        if ($null -eq $msg.PSObject.Properties['id'] -or [int]$msg.id -ne $id) {
            continue
        }
        if ($null -ne $msg.PSObject.Properties['error']) {
            throw "$Method が JSON-RPC エラーを返した: $($msg.error | ConvertTo-Json -Compress)"
        }
        return $msg.result
    }
    throw "zumen serve --stdio が $Method の応答前に終了した"
}

function Invoke-ZumenOp([hashtable]$Conn, [hashtable]$Request) {
    $reply = Invoke-ZumenRpc $Conn 'call' @{ request = $Request }
    if ($reply.status -ne 'ok') {
        throw "$($Request.op) が $($reply.status) を返した: $($reply.response)"
    }
    return ($reply.response | ConvertFrom-Json)
}

function Stop-ZumenStdio([hashtable]$Conn) {
    try {
        $Conn.proc.StandardInput.Close()
        if (-not $Conn.proc.WaitForExit(3000)) {
            $Conn.proc.Kill()
            $Conn.proc.WaitForExit(3000) | Out-Null
        }
    }
    finally {
        $Conn.proc.Dispose()
    }
}

$parsed = Read-JwcTemp $TempFile
$ax = Format-Num $parsed.anchor[0]
$ay = Format-Num $parsed.anchor[1]
$budget = @{
    input_bytes   = 64 * 1024 * 1024
    decoded_bytes = 256 * 1024 * 1024
}

$conn = Start-ZumenStdio $Cli
try {
    $outLines = [System.Collections.Generic.List[string]]::new()
    if ($ReplaceSelection) {
        $outLines.Add('hd')
    }
    else {
        $outLines.Add('hq')
    }

    if ($Mode -eq 'selection-to-dxf') {
        $created = Invoke-ZumenOp $conn @{
            v      = 1
            op     = 'create'
            format = 'dxf'
            to     = 'selection.dxf'
            unit   = 'millimeter'
            budget = $budget
        }
        $docName = $created.result.doc
        $docHash = $created.result.hash
        $blobId = [uint32]$created.blobs[0].id
        $diagCount = @($created.diagnostics).Count

        if ($parsed.entities.Count -gt 0) {
            $edits = [System.Collections.Generic.List[hashtable]]::new()
            foreach ($geom in $parsed.entities) {
                $edits.Add(@{
                    kind     = 'add'
                    place    = 'space/0'
                    geometry = $geom
                })
            }
            $applied = Invoke-ZumenOp $conn @{
                v      = 1
                op     = 'apply'
                doc    = $docName
                hash   = $docHash
                edits  = @($edits)
                budget = $budget
            }
            $blobId = [uint32]$applied.blobs[0].id
            $diagCount += @($applied.diagnostics).Count
        }

        if ($OutDxf -ne '') {
            $taken = Invoke-ZumenRpc $conn 'take' @{ blob = $blobId }
            if ($taken.status -ne 'ok') {
                throw "take が $($taken.status) を返した"
            }
            $dxfBytes = [Convert]::FromBase64String($taken.base64)
            $parentDir = [System.IO.Path]::GetDirectoryName([System.IO.Path]::GetFullPath($OutDxf))
            if ($parentDir -and -not (Test-Path $parentDir)) {
                New-Item -ItemType Directory -Path $parentDir | Out-Null
            }
            [System.IO.File]::WriteAllBytes($OutDxf, $dxfBytes)
        }

        $entResp = Invoke-ZumenOp $conn @{
            v      = 1
            op     = 'entities'
            doc    = $docName
            limit  = 1
            budget = $budget
        }
        $total = [int]$entResp.result.total
        $diagCount += @($entResp.diagnostics).Count

        $findingText = ''
        if ($Profile -ne '') {
            $profBytes = [System.IO.File]::ReadAllBytes($Profile)
            $pushedProf = Invoke-ZumenRpc $conn 'push' @{
                name   = 'profile.json'
                base64 = [Convert]::ToBase64String($profBytes)
            }
            if ($pushedProf.status -ne 'ok') {
                throw "profile push が $($pushedProf.status) を返した"
            }
            $chk = Invoke-ZumenOp $conn @{
                v         = 1
                op        = 'check'
                doc       = $docName
                profiles  = @('profile.json')
                profile   = @{ id = $ProfileId; edition = $ProfileEdition }
                file_name = 'selection.dxf'
                palette   = 'builtin:cad-v1'
                budget    = $budget
            }
            $findingText = " findings=$([int]$chk.result.total)"
            $diagCount += @($chk.diagnostics).Count
        }

        $statusMsg = "zumen: DXF $total 件を変換 (未対応 $($parsed.skippedCount) 件 / 診断 $diagCount 件)"
        $noteText = "zumen: format=dxf entities=$total skipped=$($parsed.skippedCount) diag=$diagCount$findingText"

        $outLines.Add("h#$statusMsg")
        $outLines.Add('# generated by examples/jwcad-ext/jwcad-zumen.ps1')
        $outLines.Add('cn1')
        $outLines.Add("ch $ax $ay 1 0 `"$noteText")
    }
    else {
        if ($TargetFile -eq '' -or -not (Test-Path $TargetFile)) {
            throw "検査対象の図面ファイルが見つからない: $TargetFile"
        }
        $targetName = [System.IO.Path]::GetFileName($TargetFile)
        $targetBytes = [System.IO.File]::ReadAllBytes($TargetFile)
        $pushed = Invoke-ZumenRpc $conn 'push' @{
            name   = $targetName
            base64 = [Convert]::ToBase64String($targetBytes)
        }
        if ($pushed.status -ne 'ok') {
            throw "push が $($pushed.status) を返した"
        }

        $opened = Invoke-ZumenOp $conn @{
            v             = 1
            op            = 'open'
            input         = $targetName
            budget        = $budget
            time_limit_ms = 30000
        }
        $docName = $opened.result.doc
        $fmt = $opened.result.format
        $diagCount = @($opened.diagnostics).Count

        $entResp = Invoke-ZumenOp $conn @{
            v      = 1
            op     = 'entities'
            doc    = $docName
            fields = @('kind', 'geometry')
            limit  = 500
            budget = $budget
        }
        $total = [int]$entResp.result.total
        $diagCount += @($entResp.diagnostics).Count

        $findings = -1
        if ($Profile -ne '') {
            $profBytes = [System.IO.File]::ReadAllBytes($Profile)
            $pushedProf = Invoke-ZumenRpc $conn 'push' @{
                name   = 'profile.json'
                base64 = [Convert]::ToBase64String($profBytes)
            }
            if ($pushedProf.status -ne 'ok') {
                throw "profile push が $($pushedProf.status) を返した"
            }
            $chk = Invoke-ZumenOp $conn @{
                v         = 1
                op        = 'check'
                doc       = $docName
                profiles  = @('profile.json')
                profile   = @{ id = $ProfileId; edition = $ProfileEdition }
                file_name = $targetName
                palette   = 'builtin:cad-v1'
                budget    = $budget
            }
            $findings = [int]$chk.result.total
            $diagCount += @($chk.diagnostics).Count
        }

        if ($OutDxf -ne '') {
            $conv = Invoke-ZumenOp $conn @{
                v      = 1
                op     = 'convert'
                doc    = $docName
                format = 'dxf'
                to     = 'converted.dxf'
                budget = $budget
            }
            $taken = Invoke-ZumenRpc $conn 'take' @{ blob = [uint32]$conv.blobs[0].id }
            [System.IO.File]::WriteAllBytes($OutDxf, [Convert]::FromBase64String($taken.base64))
            $diagCount += @($conv.diagnostics).Count
        }

        if ($findings -ge 0) {
            $statusMsg = "zumen: $targetName ($fmt) 要素 $total 件 / 指摘 $findings 件 / 診断 $diagCount 件"
            $noteText = "zumen: file=$targetName format=$fmt entities=$total findings=$findings diag=$diagCount"
        }
        else {
            $statusMsg = "zumen: $targetName ($fmt) 要素 $total 件 / 診断 $diagCount 件"
            $noteText = "zumen: file=$targetName format=$fmt entities=$total diag=$diagCount"
        }

        $outLines.Add("h#$statusMsg")
        $outLines.Add('# generated by examples/jwcad-ext/jwcad-zumen.ps1')
        $outLines.Add('cn1')
        $outLines.Add("ch $ax $ay 1 0 `"$noteText")

        if ($ImportGeometry) {
            foreach ($item in @($entResp.result.items)) {
                if ($null -eq $item.PSObject.Properties['geometry'] -or $null -eq $item.geometry) {
                    continue
                }
                $g = $item.geometry
                switch ($g.shape) {
                    'line' {
                        $outLines.Add("$(Format-Num $g.start[0]) $(Format-Num $g.start[1]) $(Format-Num $g.end[0]) $(Format-Num $g.end[1])")
                    }
                    'polyline' {
                        $pts = @($g.points)
                        for ($i = 0; $i -lt $pts.Count - 1; $i++) {
                            $outLines.Add("$(Format-Num $pts[$i][0]) $(Format-Num $pts[$i][1]) $(Format-Num $pts[$i + 1][0]) $(Format-Num $pts[$i + 1][1])")
                        }
                        if ($g.closed -and $pts.Count -ge 2) {
                            $last = $pts[$pts.Count - 1]
                            $outLines.Add("$(Format-Num $last[0]) $(Format-Num $last[1]) $(Format-Num $pts[0][0]) $(Format-Num $pts[0][1])")
                        }
                    }
                    'circle' {
                        $outLines.Add("ci $(Format-Num $g.center[0]) $(Format-Num $g.center[1]) $(Format-Num $g.radius)")
                    }
                    'arc' {
                        $outLines.Add("ci $(Format-Num $g.center[0]) $(Format-Num $g.center[1]) $(Format-Num $g.radius) $(Format-Num $g.start_angle) $(Format-Num $g.end_angle) 1 0")
                    }
                    'point' {
                        $outLines.Add("pt $(Format-Num $g.position[0]) $(Format-Num $g.position[1])")
                    }
                    'text' {
                        $rad = [double]$g.rotation * [Math]::PI / 180.0
                        $dx = Format-Num ([Math]::Cos($rad))
                        $dy = Format-Num ([Math]::Sin($rad))
                        $outLines.Add("ch $(Format-Num $g.position[0]) $(Format-Num $g.position[1]) $dx $dy `"$($g.content)")
                    }
                }
            }
        }
    }

    Write-JwcTemp $TempFile $outLines.ToArray()
}
finally {
    Stop-ZumenStdio $conn
}
