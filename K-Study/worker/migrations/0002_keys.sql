-- 打鍵数（キーを押した回数）。入力した文字数ではない。日ごとの合計だけを、友達との比較に使う。
ALTER TABLE sessions ADD COLUMN keys INTEGER NOT NULL DEFAULT 0;
