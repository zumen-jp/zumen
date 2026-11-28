// Excel 向け .NET（64 bit アドイン・外部集計ツール）の zumen process 形態ブリッジ。
// 公開 NuGet パッケージ `Zumen`（v0.4.0 以降）と `zumen.exe` だけを使い、
// 図面のレイヤ一覧と要素総数を Excel へ貼り付け・取り込みしやすい TSV テキストとして返す。

#nullable enable

using System;
using System.IO;
using System.Text;
using System.Text.Json;
using Zumen;
using Zumen.Messages;

namespace ZumenHostExamples.Excel;

public sealed class ZumenExcelBridge
{
    private readonly ZumenLibrary _library;
    private readonly string _cliPath;

    public ZumenExcelBridge(string cliPath, string? nativeLibraryPath = null)
    {
        _cliPath = Path.GetFullPath(cliPath);
        _library = nativeLibraryPath is null
            ? ZumenLibrary.Load()
            : ZumenLibrary.Load(nativeLibraryPath);
    }

    /// <summary>
    /// 図面を子プロセスで開き、形式・要素数とレイヤ一覧を UTF-8 の TSV 文字列で返す。
    /// </summary>
    public string ExportLayersTsv(string drawingPath)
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

        var sb = new StringBuilder();
        sb.AppendLine("file\tformat\tentities\tlayer_id\tlayer_name");
        foreach (var layer in tables.Result!.Layers)
        {
            var safeName = layer.Name.Replace('\t', ' ').Replace('\r', ' ').Replace('\n', ' ');
            sb.Append(name).Append('\t')
              .Append(opened.Result.Format).Append('\t')
              .Append(entities.Result!.Total).Append('\t')
              .Append(layer.Id).Append('\t')
              .AppendLine(safeName);
        }
        return sb.ToString();
    }
}
