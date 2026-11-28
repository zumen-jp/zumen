;; #924 寸法・弧長寸法・表の AutoCAD 実機校正用ダンプスクリプト。
;; 画面なしの accoreconsole で動かす（vla-* 関数は使わない）。
;; 注記を除く全行は ASCII のみ、200 文字以内に保つ。
(defun z9-num (v) (rtos v 2 12))
(defun z9-str (s / out)
  (if (not (= (type s) 'STR))
    ""
    (if (vl-some '(lambda (c) (or (< c 32) (= c 94))) (vl-string->list s))
      (progn
        (setq out "")
        (foreach c (vl-string->list s)
          (setq out (strcat out (cond ((= c 94) "^ ")
                                      ((< c 32) (strcat "^" (chr (+ c 64))))
                                      (t (chr c))))))
        out)
      s)))
(defun z9-val (code v)
  (cond ((and (listp v) (numberp (car v)))
         (strcat (z9-num (car v)) "," (z9-num (cadr v))))
        ((= (type v) 'REAL) (z9-num (if (member code '(50 51 52 53)) (* 180.0 (/ v pi)) v)))
        ((= (type v) 'INT) (itoa v))
        ((= (type v) 'STR) (z9-str v))
        ((= (type v) 'ENAME) (z9-str (cdr (assoc 5 (entget v)))))
        (t "?")))
(setq z9-codes '(1 2 3 10 11 13 14 15 16 17 40 41 42 50 52 53 70 71 91 92 141 142 171 173 175 176 302 303))
(defun z9-fields (d codes / s)
  (setq s "")
  (foreach p d
    (if (member (car p) codes)
      (setq s (strcat s "\t" (itoa (car p)) "=" (z9-val (car p) (cdr p))))))
  s)
(defun z9-xdata (d / xd app s)
  (setq s "" xd (cdr (assoc -3 d)))
  (if xd
    (foreach app xd
      (if (= (strcase (car app)) "ACAD")
        (foreach p (cdr app)
          (setq s (strcat s "\tX" (itoa (car p)) "=" (z9-val (car p) (cdr p))))))))
  s)
(defun z9-ent (e f / d h tp ly)
  (setq d (vl-catch-all-apply 'entget (list e '("ACAD"))))
  (if (and d (not (vl-catch-all-error-p d)))
    (progn
      (setq h (z9-str (cdr (assoc 5 d))) tp (z9-str (cdr (assoc 0 d))) ly (z9-str (cdr (assoc 8 d))))
      (write-line (strcat h "\t" tp "\t" ly (z9-fields d z9-codes) (z9-xdata d)) f)
      (setq z9-count (1+ z9-count)))))
(defun z9-blks (f / r nm e)
  (setq r (tblnext "BLOCK" T))
  (while r
    (setq nm (cdr (assoc 2 r)))
    (if (and nm (or (wcmatch (strcase nm) "`*D*") (wcmatch (strcase nm) "`*T*")))
      (progn
        (write-line (strcat "@BLOCK\t" (z9-str nm)) f)
        (setq e (cdr (assoc -2 r)))
        (while e
          (z9-ent e f)
          (setq e (entnext e)))))
    (setq r (tblnext "BLOCK"))))
(defun z9-dump (path handles / f e h)
  (setq f (if (getvar "LISPSYS") (open path "w" "utf8") (open path "w")))
  (setq z9-count 0)
  (if handles
    (foreach h handles
      (setq e (handent h))
      (if e (z9-ent e f)))
    (progn
      (setq e (entnext))
      (while e
        (z9-ent e f)
        (setq e (entnext e)))))
  (z9-blks f)
  (write-line (strcat "@END\t" (itoa z9-count)) f)
  (close f)
  (princ (strcat "\nz9-dump: " (itoa z9-count)))
  (princ))
