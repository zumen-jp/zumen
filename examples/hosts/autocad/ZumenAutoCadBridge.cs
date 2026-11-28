// AutoCAD・Civil 3D 2025〜2027（.NET 8 / .NET 10）向け zumen process 形態ブリッジ。
//
// 公開 NuGet パッケージ `Zumen`（v0.4.0 以降）と `zumen` CLI だけを使う。
// AutoCAD のマネージドアセンブリ（acmgd.dll・acdbmgd.dll 等）は参照・同梱せず、
// `[CommandMethod]` の入口からこのサービス層を呼び出す構成にする。

#nullable enable

using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;
using Zumen;
using Zumen.Messages;

namespace ZumenHostExamples.AutoCad;

public sealed record AutoCadCheckSummary(
    string Format,
    ulong EntityTotal,
    ulong FindingTotal,
    int DiagnosticCount);

public sealed class ZumenAutoCadBridge
{
    private readonly ZumenLibrary _library;
    private readonly string _cliPath;

    public ZumenAutoCadBridge(string cliPath, string? nativeLibraryPath = null)
    {
        _cliPath = Path.GetFullPath(cliPath);
        _library = nativeLibraryPath is null
            ? ZumenLibrary.Load()
            : ZumenLibrary.Load(nativeLibraryPath);
    }

    private Session OpenIsolatedSession() =>
        _library.Open(new SessionOptions
        {
            V = Versions.SchemaMajor,
            Engine = Engine.Process,
            ProcessPath = _cliPath,
        });

    private static Budget DefaultBudget() => new()
    {
        InputBytes = JsonSerializer.SerializeToElement(64UL * 1024 * 1024),
        DecodedBytes = JsonSerializer.SerializeToElement(256UL * 1024 * 1024),
    };

    /// <summary>
    /// 図面（DXF・DWG・JWW・SXF）を子プロセスで開き、要素数と任意のプロファイルチェック件数を返す。
    /// </summary>
    public AutoCadCheckSummary InspectAndCheck(
        string drawingPath,
        string? profileJsonPath = null,
        string profileId = "mlit-cad",
        string profileEdition = "2025-12")
    {
        var name = Path.GetFileName(drawingPath);
        var bytes = File.ReadAllBytes(drawingPath);
        using var session = OpenIsolatedSession();
        session.Push(name, bytes);

        var opened = session.Call<OpenResult>(new OpenRequest
        {
            V = Versions.SchemaMajor,
            Input = name,
            Budget = DefaultBudget(),
            TimeLimitMs = 30_000,
        });
        var doc = opened.Result!.Doc;

        var entities = session.Call<EntitiesResult>(new EntitiesRequest
        {
            V = Versions.SchemaMajor,
            Doc = doc,
            Limit = 1,
            Budget = DefaultBudget(),
        });

        ulong findings = 0;
        var diagnostics = (opened.Diagnostics?.Count ?? 0) + (entities.Diagnostics?.Count ?? 0);

        if (profileJsonPath is not null)
        {
            const string profileInput = "profile.json";
            session.Push(profileInput, File.ReadAllBytes(profileJsonPath));
            var checkedResp = session.Call<CheckResult>(new CheckRequest
            {
                V = Versions.SchemaMajor,
                Doc = doc,
                Profiles = new List<string> { profileInput },
                Profile = new ProfileRef { Id = profileId, Edition = profileEdition },
                FileName = name,
                Palette = "builtin:cad-v1",
                Budget = DefaultBudget(),
            });
            findings = checkedResp.Result!.Total;
            diagnostics += checkedResp.Diagnostics?.Count ?? 0;
        }

        return new AutoCadCheckSummary(opened.Result.Format, entities.Result!.Total, findings, diagnostics);
    }

    /// <summary>JWW・SXF 等を子プロセスで DXF へ変換し、DXF バイト列を返す。</summary>
    public byte[] ConvertToDxf(string sourcePath)
    {
        var name = Path.GetFileName(sourcePath);
        using var session = OpenIsolatedSession();
        session.Push(name, File.ReadAllBytes(sourcePath));

        var opened = session.Call<OpenResult>(new OpenRequest
        {
            V = Versions.SchemaMajor,
            Input = name,
            Budget = DefaultBudget(),
            TimeLimitMs = 30_000,
        });
        var converted = session.Call<ConvertResult>(new ConvertRequest
        {
            V = Versions.SchemaMajor,
            Doc = opened.Result!.Doc,
            Format = "dxf",
            To = "converted.dxf",
            Budget = DefaultBudget(),
            TimeLimitMs = 30_000,
        });
        return session.Take(converted.Blobs[0].Id);
    }
}
