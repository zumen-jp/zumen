# frozen_string_literal: true

# SketchUp 2024 以降（Ruby 3.2、Tier 3）向けの zumen process 形態連携例。
#
# SketchUp の拡張は本体と同じプロセスで動くため、標準ライブラリの `Open3.popen3` で
# `zumen serve --stdio` を子プロセス起動し、JSON-RPC 2.0 で図面を開いて要素を取得する。
# SketchUp 外から CLI で単体実行したときは `examples/tier3/expected.txt` と同じ 2 行を書く。
#
# 使い方（単体検証）:
#   ruby examples/hosts/sketchup/zumen_stdio.rb <zumen 実行ファイルのパス> <図面ファイル>

require "base64"
require "json"
require "open3"

module ZumenSketchUpExample
  DEFAULT_BUDGET = {
    "input_bytes" => 64 * 1024 * 1024,
    "decoded_bytes" => 256 * 1024 * 1024
  }.freeze

  module_function

  def rpc(stdin, stdout, req_id, method, params)
    message = {
      "jsonrpc" => "2.0",
      "id" => req_id,
      "method" => method,
      "params" => params
    }
    stdin.puts(JSON.generate(message))
    stdin.flush
    while (line = stdout.gets)
      reply = JSON.parse(line)
      next unless reply["id"] == req_id
      raise "#{method} がエラーを返した: #{reply['error']}" if reply["error"]

      return reply["result"]
    end
    raise "#{method} の応答前に zumen serve --stdio が終了した"
  end

  def call_op(stdin, stdout, req_id, request)
    result = rpc(stdin, stdout, req_id, "call", { "request" => request })
    unless result["status"] == "ok"
      raise "#{request['op']} が #{result['status']} を返した: #{result['response']}"
    end

    JSON.parse(result["response"])
  end

  def extract_drawing(cli_path, drawing_path)
    name = File.basename(drawing_path)
    bytes = File.binread(drawing_path)
    Open3.popen3(cli_path, "serve", "--stdio") do |stdin, stdout, stderr, wait_thr|
      stdin.set_encoding(Encoding::UTF_8)
      stdout.set_encoding(Encoding::UTF_8)
      begin
        pushed = rpc(stdin, stdout, 1, "push", { "name" => name, "base64" => Base64.strict_encode64(bytes) })
        raise "push が #{pushed['status']} を返した" unless pushed["status"] == "ok"

        opened = call_op(stdin, stdout, 2, {
          "v" => 1,
          "op" => "open",
          "input" => name,
          "budget" => DEFAULT_BUDGET,
          "time_limit_ms" => 30_000
        })
        doc = opened["result"]["doc"]
        entities = call_op(stdin, stdout, 3, {
          "v" => 1,
          "op" => "entities",
          "doc" => doc,
          "fields" => %w[kind layer geometry],
          "limit" => 1000,
          "budget" => DEFAULT_BUDGET
        })
        {
          "format" => opened["result"]["format"],
          "total" => entities["result"]["total"],
          "items" => entities["result"]["items"],
          "diagnostics" => opened["diagnostics"] || []
        }
      ensure
        stdin.close unless stdin.closed?
        wait_thr.value
        stderr.read
      end
    end
  end

  # SketchUp 内で呼ぶときの取り込み関数（mm 単位を SketchUp の内部単位へ換算）
  def import_into_sketchup(cli_path, drawing_path)
    data = extract_drawing(cli_path, drawing_path)
    return data unless defined?(Sketchup)

    model = Sketchup.active_model
    entities = model.active_entities
    model.start_operation("zumen 図面読み込み", true)
    begin
      data["items"].each do |item|
        geom = item["geometry"]
        next unless geom

        case geom["shape"]
        when "line"
          s = geom["start"]
          e = geom["end"]
          entities.add_line([s[0].mm, s[1].mm, 0], [e[0].mm, e[1].mm, 0])
        when "polyline"
          pts = geom["points"].map { |p| [p[0].mm, p[1].mm, 0] }
          pts << pts.first if geom["closed"] && pts.length >= 2
          entities.add_edges(*pts) if pts.length >= 2
        when "circle"
          c = geom["center"]
          entities.add_circle([c[0].mm, c[1].mm, 0], [0, 0, 1], geom["radius"].mm, 32)
        end
      end
      model.commit_operation
    rescue StandardError
      model.abort_operation
      raise
    end
    data
  end
end

if $PROGRAM_NAME == __FILE__
  cli_path, drawing_path = ARGV
  abort "使い方: ruby zumen_stdio.rb <zumen 実行ファイルのパス> <図面ファイル>" unless cli_path && drawing_path

  data = ZumenSketchUpExample.extract_drawing(cli_path, drawing_path)
  puts "format #{data['format']}"
  puts "entities #{data['total']}"
end
