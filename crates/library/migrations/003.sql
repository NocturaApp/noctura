-- Varianta aleasă de om pentru un titlu (PLAN.md, secțiunea 4c): „Redă” o folosește
-- data viitoare în locul alegerii automate. Titlul se știe după sursă și id, ca în
-- `titles`, dar fără rând acolo: o alegere se face și înainte de prima vizionare.
CREATE TABLE chosen_versions (
  source     TEXT NOT NULL,   -- archive-org / stremio
  source_id  TEXT NOT NULL,   -- id-ul titlului în sursa lui
  version    TEXT NOT NULL,   -- cheia variantei: infohash:fișier sau linkul
  chosen_at  TEXT NOT NULL,
  PRIMARY KEY (source, source_id)
);
