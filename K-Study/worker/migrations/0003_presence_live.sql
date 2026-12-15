-- 状態と一緒に、いま計測中のセッションの時間と打鍵数を送る（友達の画面でリアルタイムに増やすため）。
ALTER TABLE presence ADD COLUMN live_ms INTEGER NOT NULL DEFAULT 0;
ALTER TABLE presence ADD COLUMN live_keys INTEGER NOT NULL DEFAULT 0;
