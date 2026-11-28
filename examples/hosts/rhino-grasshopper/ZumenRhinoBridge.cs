// Rhino 8 / 9（.NET 8 以降）のプラグインまたは C# スクリプト向け zumen process 形態ブリッジ。
// 公開 NuGet パッケージ `Zumen` と `zumen` CLI のみを使い、Rhino SDK は参照・同梱しない。

#nullable enable

using System;
using System.IO;
using System.Text.Json;
using Zumen;
using Zumen.Messages;

namespace ZumenHostExamples.Rhino;

public sealed record RhinoDrawingSummary(string Format, ulong EntityTotal, int LayerCount);

public sealed class ZumenRhinoBridge
{
    private readonly ZumenLibrary _library;
    private readonly string _cliPath;

    public ZumenRhinoBridge(string cliPath, string? nativeLibraryPath = null)
    {
        _cliPath = Path.GetFullPath(cliPath);
        _library = nativeLibraryPath is null
            ? ZumenLibrary.Load()
            : ZumenLibrary.Load(nativeLibraryPath);
    }

    public RhinoDrawingSummary InspectDrawing(string drawingPath)
    {
        var name = Path.GetFileName(drawingPath);
        using var session = _library.Open(new SessionOptions
        {
            V = Versions.SchemaMajor,
            Engine = Engine.Process,
            ProcessPath = _cliPath,
        });
        session.Push(name, File.ReadAllBytes(drawingPath));

        var budget = new Budget
        {
            InputBytes = JsonSerializer.SerializeToElement(64UL * 1024 * 1024),
            DecodedBytes = JsonSerializer.SerializeToElement(256UL * 1024 * 1024),
        };
        var opened = session.Call<OpenResult>(new OpenRequest
        {
            V = Versions.SchemaMajor,
            Input = name,
            Budget = budget,
            TimeLimitMs = 30_000,
        });
        var doc = opened.Result!.Doc;
        var entities = session.Call<EntitiesResult>(new EntitiesRequest
        {
            V = Versions.SchemaMajor,
            Doc = doc,
            Limit = 1,
            Budget = budget,
        });
        var tables = session.Call<TablesResult>(new TablesRequest
        {
            V = Versions.SchemaMajor,
            Doc = doc,
            Budget = budget,
        });
        return new RhinoDrawingSummary(opened.Result.Format, entities.Result!.Total, tables.Result!.Layers.Count);
    }
}
