// .NET から `zumen serve --stdio` を呼んで図面または IFC を要約する検証エントリーポイント。
//
// 使い方:
//   dotnet run --project examples/hosts/dotnet-process -- <zumen CLI のパス> <図面または IFC ファイル>

#nullable enable

using System;
using System.Collections.Generic;
using System.IO;
using ZumenHostExamples;

if (args.Length < 2)
{
    Console.Error.WriteLine("使い方: dotnet run --project examples/hosts/dotnet-process -- <zumen CLI> <図面ファイル>");
    return 2;
}

var cliPath = args[0];
var drawingPath = args[1];
var name = Path.GetFileName(drawingPath);
var bytes = File.ReadAllBytes(drawingPath);

var budget = new Dictionary<string, object>
{
    ["input_bytes"] = 64 * 1024 * 1024,
    ["decoded_bytes"] = 256 * 1024 * 1024,
};

using var client = new ZumenStdioClient(cliPath);
client.Push(name, bytes);

var opened = client.Call(new Dictionary<string, object>
{
    ["v"] = 1,
    ["op"] = "open",
    ["input"] = name,
    ["budget"] = budget,
    ["time_limit_ms"] = 30_000,
});
var openResult = opened.GetProperty("result");
var doc = openResult.GetProperty("doc").GetString()!;
var format = openResult.GetProperty("format").GetString()!;

Console.WriteLine($"format {format}");

if (format == "ifc")
{
    var building = client.Call(new Dictionary<string, object>
    {
        ["v"] = 1,
        ["op"] = "building",
        ["doc"] = doc,
        ["budget"] = budget,
    });
    var schema = building.GetProperty("result").GetProperty("schema").GetString();
    Console.WriteLine($"schema {schema}");
}
else
{
    var entities = client.Call(new Dictionary<string, object>
    {
        ["v"] = 1,
        ["op"] = "entities",
        ["doc"] = doc,
        ["limit"] = 1,
        ["budget"] = budget,
    });
    var total = entities.GetProperty("result").GetProperty("total").GetUInt64();
    Console.WriteLine($"entities {total}");
}

return 0;
