;; Windows 版 AutoCAD の AutoLISP から公開 CLI（zumen.exe）を呼び出す連携例。
;; 既存の最小検証例は examples/tier3/autolisp/cli.lsp（AutoCAD 2027 実機で照合済み）。
;; このファイルは、形式・要素数の要約に加え、JWW・SXF を DXF へ変換する手順を示す。
;; 製品の付属ファイルは参照しない。jq.exe を PATH に置き、zumen.exe のパスを渡して使う。
(vl-load-com)

(defun zumen-run-jq (shell command jq-filter / proc json parser output)
  (setq proc (vlax-invoke-method shell 'Exec command))
  (vlax-invoke-method (vlax-get-property proc 'StdIn) 'Close)
  (setq json (vlax-invoke-method (vlax-get-property proc 'StdOut) 'ReadAll))
  (if (= 0 (vlax-get-property proc 'ExitCode))
    (progn
      (setq parser (vlax-invoke-method shell 'Exec (strcat "jq.exe -er " jq-filter)))
      (vlax-invoke-method (vlax-get-property parser 'StdIn) 'WriteLine json)
      (vlax-invoke-method (vlax-get-property parser 'StdIn) 'Close)
      (setq output (vlax-invoke-method (vlax-get-property parser 'StdOut) 'ReadAll))
      (if (= 0 (vlax-get-property parser 'ExitCode))
        (setq output (vl-string-right-trim "\r\n" output))
        (setq output nil))
      (vlax-release-object parser)))
  (vlax-release-object proc)
  output)

(defun zumen-inspect (exe drawing / shell fmt total)
  (setq shell (vlax-create-object "WScript.Shell"))
  (setq fmt (zumen-run-jq shell (strcat "\"" exe "\" open \"" drawing "\"") ".result.format"))
  (if fmt
    (setq total (zumen-run-jq shell (strcat "\"" exe "\" entities \"" drawing "\" --limit 1") ".result.total")))
  (vlax-release-object shell)
  (if (and fmt total)
    (strcat "format " fmt "\nentities " total "\n")
    nil))

(defun zumen-convert-dxf (exe source out-dir / shell converted-doc)
  (setq shell (vlax-create-object "WScript.Shell"))
  (setq converted-doc
    (zumen-run-jq shell
      (strcat "\"" exe "\" convert \"" source "\" --format dxf --to converted.dxf --blobs \"" out-dir "\"")
      ".result.doc"))
  (vlax-release-object shell)
  converted-doc)
