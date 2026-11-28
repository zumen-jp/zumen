// Revit 2025〜2027（.NET 8 / .NET 10）向け zumen process 形態ブリッジ。
//
// 公開 NuGet パッケージ `Zumen`（v0.4.0 以降）と `zumen` CLI だけを使う。
// Revit API のアセンブリ（RevitAPI.dll 等）は参照・同梱せず、IExternalCommand から
// このサービス層を呼ぶ構成にすることで、単体テストとホスト本体の保護を両立する（決定 0013）。

#nullable enable

using System;
using System.IO;
using System.Text.Json;
using Zumen;
using Zumen.Messages;

namespace ZumenHostExamples.Revit;

public sealed record RevitDrawingSummary(string Format, ulong EntityTotal, int DiagnosticCount);

public sealed record RevitIfcSummary(string Format, string Schema, string? ProjectName, int DiagnosticCount);

public sealed class ZumenRevitBridge
{
    private readonly ZumenLibrary _library;
    private readonly string _cliPath;

    public ZumenRevitBridge(string cliPath, string? nativeLibraryPath = null)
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

    /// <summary>DXF・DWG・JWW・SXF を子プロセスで開き、形式と要素数を取得する。</summary>
    public RevitDrawingSummary InspectDrawing(string drawingPath)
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
            TimeLimitMs = 30_000,
        });

        var diagnostics = (opened.Diagnostics?.Count ?? 0) + (entities.Diagnostics?.Count ?? 0);
        return new RevitDrawingSummary(opened.Result.Format, entities.Result!.Total, diagnostics);
    }

    /// <summary>IFC を子プロセスで開き、スキーマとプロジェクト名を取得する。</summary>
    public RevitIfcSummary InspectIfc(string ifcPath)
    {
        var name = Path.GetFileName(ifcPath);
        var bytes = File.ReadAllBytes(ifcPath);
        using var session = OpenIsolatedSession();
        session.Push(name, bytes);

        var opened = session.Call<OpenResult>(new OpenRequest
        {
            V = Versions.SchemaMajor,
            Input = name,
            Budget = DefaultBudget(),
            TimeLimitMs = 60_000,
        });
        var doc = opened.Result!.Doc;

        var building = session.Call<BuildingResult>(new BuildingRequest
        {
            V = Versions.SchemaMajor,
            Doc = doc,
            Budget = DefaultBudget(),
            TimeLimitMs = 60_000,
        });

        var diagnostics = (opened.Diagnostics?.Count ?? 0) + (building.Diagnostics?.Count ?? 0);
        return new RevitIfcSummary(
            opened.Result.Format,
            building.Result!.Schema,
            building.Result.ProjectName,
            diagnostics);
    }
}
