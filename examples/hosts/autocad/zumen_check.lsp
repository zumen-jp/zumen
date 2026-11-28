;; Windows 版 AutoCAD の AutoLISP から公開 CLI（zumen.exe）を呼び出す連携例。
;; 既存の最小検証例は examples/tier3/autolisp/cli.lsp（AutoCAD 2027 実機で照合済み）。
;; このファイルは、形式・要素数の要約に加え、JWW・SXF を DXF へ変換する手順を示す。
;; 製品の付属ファイルは参照しない。jq.exe を PATH に置き、zumen.exe のパスを渡して使う。
(vl-load-com)

(defun zumen-repeat-bs (n / out)
  (setq out "")
  (repeat n (setq out (strcat out "\\")))
  out)

(defun zumen-quote-arg (arg / i len ch bs out)
  (setq i 1 len (strlen arg) bs 0 out "\"")
  (while (<= i len)
    (setq ch (substr arg i 1))
    (cond
      ((= ch "\\") (setq bs (1+ bs)))
      ((= ch "\"")
        (setq out (strcat out (zumen-repeat-bs (+ (* bs 2) 1)) "\""))
        (setq bs 0))
      (t
        (setq out (strcat out (zumen-repeat-bs bs) ch))
        (setq bs 0)))
    (setq i (1+ i)))
  (strcat out (zumen-repeat-bs (* bs 2)) "\""))

(defun zumen-budget-args ()
  (strcat " --budget "
    (zumen-quote-arg "{\"input_bytes\":67108864,\"decoded_bytes\":268435456}")
    " --time_limit_ms 30000"))

(defun zumen-run-jq (shell command jq-filter / proc json parser output)
  (setq proc (vlax-invoke-method shell 'Exec command))
  (vlax-invoke-method (vlax-get-property proc 'StdIn) 'Close)
  (setq json (vlax-invoke-method (vlax-get-property proc 'StdOut) 'ReadAll))
  (vlax-invoke-method (vlax-get-property proc 'StdErr) 'ReadAll)
  (while (= 0 (vlax-get-property proc 'Status)))
  (if (= 0 (vlax-get-property proc 'ExitCode))
    (progn
      (setq parser (vlax-invoke-method shell 'Exec (strcat "jq.exe -er " (zumen-quote-arg jq-filter))))
      (vlax-invoke-method (vlax-get-property parser 'StdIn) 'WriteLine json)
      (vlax-invoke-method (vlax-get-property parser 'StdIn) 'Close)
      (setq output (vlax-invoke-method (vlax-get-property parser 'StdOut) 'ReadAll))
      (vlax-invoke-method (vlax-get-property parser 'StdErr) 'ReadAll)
      (while (= 0 (vlax-get-property parser 'Status)))
      (if (= 0 (vlax-get-property parser 'ExitCode))
        (setq output (vl-string-right-trim "\r\n" output))
        (setq output nil))
      (vlax-release-object parser)))
  (vlax-release-object proc)
  output)

(defun zumen-inspect (exe drawing / shell fmt total limits)
  (setq shell (vlax-create-object "WScript.Shell"))
  (setq limits (zumen-budget-args))
  (setq fmt
    (zumen-run-jq shell
      (strcat (zumen-quote-arg exe) " open " (zumen-quote-arg drawing) limits)
      ".result.format"))
  (if fmt
    (setq total
      (zumen-run-jq shell
        (strcat (zumen-quote-arg exe) " entities " (zumen-quote-arg drawing) " --limit 1" limits)
        ".result.total")))
  (vlax-release-object shell)
  (if (and fmt total)
    (strcat "format " fmt "\nentities " total "\n")
    nil))

(defun zumen-convert-dxf (exe source out-dir / shell converted-doc)
  (setq shell (vlax-create-object "WScript.Shell"))
  (setq converted-doc
    (zumen-run-jq shell
      (strcat (zumen-quote-arg exe) " convert " (zumen-quote-arg source)
        " --format dxf --to converted.dxf --blobs " (zumen-quote-arg out-dir)
        (zumen-budget-args))
      ".result.doc"))
  (vlax-release-object shell)
  converted-doc)
