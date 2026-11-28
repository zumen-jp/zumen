// `zumen serve --stdio` を子プロセスで起動し、標準入出力の JSON-RPC 2.0 で図面を扱う .NET クライアント。
// NuGet の追加依存を持たず、.NET 8 / .NET 10 と .NET Standard 系のホスト環境で共通に使える。

#nullable enable

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Text.Json;

namespace ZumenHostExamples;

public sealed class ZumenStdioClient : IDisposable
{
    private readonly Process _process;
    private readonly StreamWriter _stdin;
    private readonly StreamReader _stdout;
    private int _nextId = 1;
    private bool _disposed;

    public ZumenStdioClient(string cliPath)
    {
        var startInfo = new ProcessStartInfo(cliPath)
        {
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            UseShellExecute = false,
            CreateNoWindow = true,
            StandardInputEncoding = new UTF8Encoding(false),
            StandardOutputEncoding = new UTF8Encoding(false),
        };
        startInfo.ArgumentList.Add("serve");
        startInfo.ArgumentList.Add("--stdio");

        _process = Process.Start(startInfo)
            ?? throw new InvalidOperationException($"CLI を起動できない: {cliPath}");
        _stdin = _process.StandardInput;
        _stdout = _process.StandardOutput;
    }

    private JsonElement Rpc(string method, object parameters)
    {
        var id = _nextId++;
        var payload = JsonSerializer.Serialize(new Dictionary<string, object?>
        {
            ["jsonrpc"] = "2.0",
            ["id"] = id,
            ["method"] = method,
            ["params"] = parameters,
        });
        _stdin.WriteLine(payload);
        _stdin.Flush();

        while (true)
        {
            var line = _stdout.ReadLine()
                ?? throw new IOException($"zumen serve --stdio が {method} の応答前に終了した");
            using var doc = JsonDocument.Parse(line);
            var root = doc.RootElement;
            if (!root.TryGetProperty("id", out var replyId) || replyId.ValueKind != JsonValueKind.Number || replyId.GetInt32() != id)
            {
                continue;
            }
            if (root.TryGetProperty("error", out var error))
            {
                throw new InvalidOperationException($"{method} が JSON-RPC エラーを返した: {error.GetRawText()}");
            }
            return root.GetProperty("result").Clone();
        }
    }

    public void Push(string name, byte[] bytes)
    {
        var result = Rpc("push", new Dictionary<string, object>
        {
            ["name"] = name,
            ["base64"] = Convert.ToBase64String(bytes),
        });
        var status = result.GetProperty("status").GetString();
        if (status != "ok")
        {
            throw new InvalidOperationException($"push が {status} を返した");
        }
    }

    public JsonElement Call(object request)
    {
        var result = Rpc("call", new Dictionary<string, object> { ["request"] = request });
        var status = result.GetProperty("status").GetString();
        var responseText = result.TryGetProperty("response", out var resp) ? resp.GetString() : null;
        if (status != "ok" || responseText is null)
        {
            throw new InvalidOperationException($"call が {status} を返した: {responseText}");
        }
        using var parsed = JsonDocument.Parse(responseText);
        return parsed.RootElement.Clone();
    }

    public byte[] Take(uint blobId)
    {
        var result = Rpc("take", new Dictionary<string, object> { ["blob"] = blobId });
        var status = result.GetProperty("status").GetString();
        if (status != "ok")
        {
            throw new InvalidOperationException($"take({blobId}) が {status} を返した");
        }
        return Convert.FromBase64String(result.GetProperty("base64").GetString()!);
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }
        _disposed = true;
        try
        {
            _stdin.Close();
            if (!_process.WaitForExit(3000))
            {
                _process.Kill(entireProcessTree: true);
                _process.WaitForExit(3000);
            }
        }
        catch
        {
            // 終了時の例外で元の処理を隠さない
        }
        finally
        {
            _process.Dispose();
        }
    }
}
