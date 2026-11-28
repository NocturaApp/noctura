-- Episodul din fiecare fișier, pentru seriale (PLAN.md, secțiunea 9b): un pachet de
-- sezon e un torrent cu multe fișiere, fiecare cu progresul lui, iar „Continuă”
-- spune episodul („S1 E4”). `season` lipsește la capitolele fără sezoane („Cap. 4”).
ALTER TABLE media_files ADD COLUMN season INTEGER;
ALTER TABLE media_files ADD COLUMN episode INTEGER;
