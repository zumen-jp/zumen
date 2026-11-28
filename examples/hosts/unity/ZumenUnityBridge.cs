// Unity 6 LTS（.NET Standard 2.1 / .NET 64 bit）向け zumen process 形態ブリッジ。
//
// Unity Editor やスタンドアロン 64 bit 実行環境では、大きな図面や壊れた入力で本体を落とさないよう
// `System.Diagnostics.Process` から `zumen serve --stdio` を起動して 2D シーン（ZMSC）の blob を受け取る。
// Unity の商用 SDK への依存を持たず、#if UNITY_5_3_OR_NEWER がない通常 .NET 環境でも単体検証できる。

#nullable enable

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Text.Json;

namespace ZumenHostExamples.Unity;

public sealed record UnityScenePayload(
    string Format,
    ulong EntityTotal,
    string SpaceId,
    byte[] SceneBlob);

public sealed class ZumenUnityBridge
{
    private readonly string _cliPath;

    public ZumenUnityBridge(string cliPath)
    {
        _cliPath = Path.GetFullPath(cliPath);
    }

    private static JsonElement Rpc(StreamWriter stdin, StreamReader stdout, int id, string method, object parameters)
    {
        var payload = JsonSerializer.Serialize(new Dictionary<string, object>
        {
            ["jsonrpc"] = "2.0",
            ["id"] = id,
            ["method"] = method,
            ["params"] = parameters,
        });
        stdin.WriteLine(payload);
        stdin.Flush();

        while (true)
        {
            var line = stdout.ReadLine()
                ?? throw new IOException($"zumen serve --stdio が {method} の応答前に終了した");
            using var doc = JsonDocument.Parse(line);
            var root = doc.RootElement;
            if (!root.TryGetProperty("id", out var replyId) || replyId.ValueKind != JsonValueKind.Number || replyId.GetInt32() != id)
            {
                continue;
            }
            if (root.TryGetProperty("error", out var error))
            {
                throw new InvalidOperationException($"{method} エラー: {error.GetRawText()}");
            }
            return root.GetProperty("result").Clone();
        }
    }

    private static JsonElement CallOp(StreamWriter stdin, StreamReader stdout, int id, object request)
    {
        var reply = Rpc(stdin, stdout, id, "call", new Dictionary<string, object> { ["request"] = request });
        var status = reply.GetProperty("status").GetString();
        var text = reply.TryGetProperty("response", out var resp) ? resp.GetString() : null;
        if (status != "ok" || text is null)
        {
            throw new InvalidOperationException($"call が {status} を返した: {text}");
        }
        using var parsed = JsonDocument.Parse(text);
        return parsed.RootElement.Clone();
    }

    /// <summary>
    /// 図面を子プロセスで開き、先頭の空間から ZMSC（2D シーン）blob を取得する。
    /// </summary>
    public UnityScenePayload LoadSceneBlob(string drawingPath)
    {
        var startInfo = new ProcessStartInfo(_cliPath)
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

        using var process = Process.Start(startInfo)
            ?? throw new InvalidOperationException($"CLI を起動できない: {_cliPath}");
        try
        {
            var stdin = process.StandardInput;
            var stdout = process.StandardOutput;
            var name = Path.GetFileName(drawingPath);
            var bytes = File.ReadAllBytes(drawingPath);
            var budget = new Dictionary<string, object>
            {
                ["input_bytes"] = 64 * 1024 * 1024,
                ["decoded_bytes"] = 256 * 1024 * 1024,
            };

            var pushed = Rpc(stdin, stdout, 1, "push", new Dictionary<string, object>
            {
                ["name"] = name,
                ["base64"] = Convert.ToBase64String(bytes),
            });
            if (pushed.GetProperty("status").GetString() != "ok")
            {
                throw new InvalidOperationException($"push が失敗した: {pushed.GetRawText()}");
            }

            var opened = CallOp(stdin, stdout, 2, new Dictionary<string, object>
            {
                ["v"] = 1,
                ["op"] = "open",
                ["input"] = name,
                ["budget"] = budget,
                ["time_limit_ms"] = 30_000,
            });
            var doc = opened.GetProperty("result").GetProperty("doc").GetString()!;
            var format = opened.GetProperty("result").GetProperty("format").GetString()!;

            var entities = CallOp(stdin, stdout, 3, new Dictionary<string, object>
            {
                ["v"] = 1,
                ["op"] = "entities",
                ["doc"] = doc,
                ["limit"] = 1,
                ["budget"] = budget,
            });
            var total = entities.GetProperty("result").GetProperty("total").GetUInt64();

            var drawing = CallOp(stdin, stdout, 4, new Dictionary<string, object>
            {
                ["v"] = 1,
                ["op"] = "drawing",
                ["doc"] = doc,
                ["budget"] = budget,
            });
            var spaceId = drawing.GetProperty("result").GetProperty("spaces")[0].GetProperty("id").GetString()!;

            var scene = CallOp(stdin, stdout, 5, new Dictionary<string, object>
            {
                ["v"] = 1,
                ["op"] = "scene",
                ["doc"] = doc,
                ["from"] = spaceId,
                ["budget"] = budget,
            });
            var blobId = scene.GetProperty("blobs")[0].GetProperty("id").GetUInt32();
            var taken = Rpc(stdin, stdout, 6, "take", new Dictionary<string, object> { ["blob"] = blobId });
            var blob = Convert.FromBase64String(taken.GetProperty("base64").GetString()!);

            return new UnityScenePayload(format, total, spaceId, blob);
        }
        finally
        {
            try
            {
                process.StandardInput.Close();
                if (!process.WaitForExit(3000))
                {
                    process.Kill(entireProcessTree: true);
                    process.WaitForExit(3000);
                }
            }
            catch
            {
                // 後始末の例外を隠す
            }
        }
    }

    /// <summary>取得した blob が 2D シーン（ZMSC）のマジックバイトで始まることを確かめる。</summary>
    public static bool HasValidSceneMagic(byte[] blob) =>
        blob.Length >= 4 && blob[0] == 'Z' && blob[1] == 'M' && blob[2] == 'S' && blob[3] == 'C';
}
