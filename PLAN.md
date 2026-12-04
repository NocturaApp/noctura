# Plan: Noctura, client torrent pentru streaming video și poze

**Nume: Noctura** (în cod, binar și pachete: `noctura`). Vine de la „nocturn”: filmele
se văd seara, cu lumina stinsă. Se citește la fel în orice limbă. Logo-ul e o eclipsă cu
butonul de redare în ea (`scripts/icon/`). Până în noiembrie 2026 aplicația s-a numit
Swell; datele de atunci se mută singure la prima pornire (`crates/library/src/old_name.rs`).
Înainte de lansare: verificare la mărci (EUIPO, USPTO, clasa 9), domeniu și numele
pachetelor (crates.io, winget, Homebrew, Flathub).

**Culori: marea la apus.** Toate perechile text/fundal trec de WCAG AA.

| Rol | Culoare | Unde |
|---|---|---|
| Fundal | `#0B0F1A` | albastru-cerneală, nu negru pur; imaginile ies mai bine în evidență |
| Suprafețe | `#151B2B`, `#1B2234`, `#252D42` | carduri, ferestre, hover |
| Linii | `#2A3247` | separatoare |
| Text | `#FFFFFF`, `#B8C0D4`, `#8A93AA` | principal, secundar, discret |
| Accent | `#FF7A59` (coral) | progres, fila activă, logo; diferit de Netflix (roșu), Plex (galben), Stremio (mov) |
| Protejat / gata | `#4FD1C5` (turcoaz) | „IP protejat”, „pregătit” |
| Atenție | `#F5C46B` | erori de sursă, „prea lent” |

Butonul principal „Redă” rămâne alb, ca pe Netflix: cel mai ușor de găsit pe orice imagine.

Client desktop în Rust, cross-platform (Windows, Linux, macOS). Pornește video-ul
în timp ce se descarcă, are interfață în stil Netflix, surse de căutare definite în
JSON și protejează IP-ul utilizatorului prin VPN/proxy.

Stil de cod: KISS. Fișiere și funcții mici (~50 de linii), fiecare fișier cu un antet
care spune ce face și de ce, cod care se citește de sus în jos, fără `dyn`, generice
sau macro-uri decât dacă sunt chiar necesare.

---

## 1. Arhitectură

```
            ┌──────────── App (GPUI) ────────────┐
            │  Acasă · Căutare · Titlu · Player  │
            │  Galerie · Descărcări · Setări     │
            └───┬──────────┬──────────┬──────────┘
                │          │          │
         indexers/    library/     player/
       (surse JSON)  (SQLite:      (mpv)
                │    istoric,         │
                │    metadate)        │ http://127.0.0.1:PORT/stream/…
                ▼                     ▼
              net/  ◄────────── torrent/ + stream/
   (VPN, SOCKS5, kill switch,   (librqbit + server HTTP cu Range)
    UDP on/off)
```

Regula de bază: **tot traficul trece prin `net/`**, inclusiv căutările la indexere
și cererile de metadate. Altfel IP-ul real scapă pe acolo.

## 2. Structura proiectului (workspace Cargo)

```
crates/
  net/        politica de rețea, kill switch, verificare interfață
  torrent/    wrapper subțire peste librqbit, prioritizare bucăți, seed, cache
  stream/     server HTTP local cu Range (axum)
  indexers/   încarcă definițiile JSON, caută, parsează rezultatele
  addons/     client pentru add-on-uri Stremio (manifest, catalog, meta, stream)
  metadata/   lanțul de surse de metadate (TMDB → … → ce oferă torrentul)
  library/    SQLite: istoric, progres, metadate, postere în cache
  player/     pornește și controlează mpv
  app/        interfața GPUI
indexers/     definițiile JSON ale surselor (fișiere, nu cod)
```

---

## 3. Cross-platform

| Zonă | Windows | Linux | macOS |
|---|---|---|---|
| GPUI | DirectX 11 | Vulkan (X11 / Wayland) | Metal |
| mpv | `libmpv-2.dll` inclus în pachet | pachetul `libmpv` din distribuție sau inclus | inclus în `.app` |
| Legare de interfața VPN | `IP_UNICAST_IF` | `SO_BINDTODEVICE` | `IP_BOUND_IF` |
| Pachet | `.msi` / `.exe` semnat | AppImage + `.deb` / Flatpak | `.dmg` semnat și notarizat |

- Cea mai simplă legare de VPN care merge pe toate trei: socket-ul se leagă de
  **adresa IP a interfeței VPN**. Opțiunile specifice fiecărui sistem (tabelul) se
  adaugă peste, unde trebuie. De verificat în Faza 0 cât face deja librqbit.
- Directoarele de date și cache vin din crate-ul `directories`, nu din căi scrise
  de mână.
- CI pe toate trei sistemele de la prima zi (GitHub Actions, matrice), ca să nu
  descoperim târziu că ceva merge doar pe Mac.
- Pachete cu `cargo-packager` sau `cargo-dist`.

---

## 4. Surse de căutare în JSON

O sursă e **date, nu cod**: nu rulează scripturi, deci o definiție luată de undeva
nu poate face rău. Sunt două tipuri: API JSON și pagină HTML.

**API JSON:**
```json
{
  "format": 1,
  "id": "archive-org",
  "name": "Internet Archive",
  "kind": ["video", "photo"],
  "search": {
    "url": "https://archive.org/advancedsearch.php?q={query}&rows=50&page={page}&output=json",
    "response": "json",
    "results": "response.docs",
    "fields": {
      "title": "title",
      "id":    "identifier",
      "size":  "item_size"
    },
    "torrent": "https://archive.org/download/{id}/{id}_archive.torrent"
  }
}
```

**Pagină HTML** (selectori CSS, cu mini-sintaxa `| text` / `| attr:nume`):
```json
{
  "format": 1,
  "id": "exemplu-html",
  "name": "Exemplu HTML",
  "kind": ["video"],
  "search": {
    "url": "https://exemplu.org/search?q={query}&p={page}",
    "response": "html",
    "results": "table.results tr",
    "fields": {
      "title":   "td.name a | text",
      "magnet":  "a[href^='magnet:'] | attr:href",
      "size":    "td.size | text",
      "seeders": "td.seeds | text"
    }
  }
}
```

Reguli:
- obligatoriu: `title` plus una dintre `magnet`, `infohash` sau `torrent`;
- `format` e versiunea schemei, ca formatul să poată evolua fără să strice surse vechi;
- la încărcare, definiția se validează și eroarea spune exact unde e problema
  („`fields.title` lipsește în `exemplu.json`”);
- `cli test-indexer exemplu.json "big buck bunny"` arată rezultatele brute, pentru
  depanare.

## 4b. Add-on-uri Stremio

Protocolul de add-on-uri Stremio e public și simplu: un add-on e un server HTTP care
răspunde cu JSON. Clientul nostru îl poate folosi ca pe al doilea fel de sursă, lângă
definițiile JSON proprii.

Ce cere clientul (GET, răspuns JSON):

| Cerere | Ce primește |
|---|---|
| `/manifest.json` | numele, versiunea, `resources` (ce știe să facă), `types` (`movie`, `series`…), `catalogs`, `idPrefixes` (de obicei `tt`, adică ID IMDb) |
| `/catalog/{type}/{id}.json` (+ `/{extra}.json`: `search=…`, `skip=…`, `genre=…`) | liste de titluri pentru rândurile din Acasă și pentru căutare |
| `/meta/{type}/{id}.json` | detaliile unui titlu: poster, fundal, descriere, episoade |
| `/stream/{type}/{id}.json` | sursele de redare; la seriale ID-ul e `tt…:sezon:episod` |
| `/subtitles/{type}/{id}.json` | subtitrări |

Un stream poate veni ca:
- `infoHash` + `fileIdx` (+ `sources` cu trackere): îl redă motorul nostru de torrent,
  cu aceleași setări de confidențialitate;
- `url` direct (HTTP): merge direct în mpv, tot prin `net/`;
- `externalUrl` sau `ytId`: le afișăm, dar nu le redăm noi.

Cum îl integrăm:
- un crate nou, `addons/`: câteva structuri `serde` și un client HTTP, cam 200–300 de
  linii; nu folosim cod de la Stremio, doar protocolul;
- instalare după URL-ul manifestului, plus link-uri `stremio://…/manifest.json`
  (protocol înregistrat în sistem);
- **Cinemeta** (add-on-ul oficial de metadate) poate intra în lanțul de metadate de la
  secțiunea 9, ca sursă fără cheie API;
- cererile către add-on-uri trec prin `net/`: un add-on vede ID-ul titlului pe care îl
  cauți sau îl vezi, așa că utilizatorul e avertizat la instalare;
- nu venim cu add-on-uri de stream preinstalate. Utilizatorul le adaugă singur și
  răspunde pentru ce conținut accesează.

---

## 4c. Alegerea automată a celei mai bune surse

Același film vine adesea de la mai mulți furnizori (indexere JSON, add-on-uri Stremio),
fiecare cu mai multe variante. Utilizatorul apasă doar „Redă”; aplicația alege.

1. **Grupare.** Rezultatele cu același infohash se unesc (un singur candidat, cu toate
   sursele lui). Restul se grupează pe titlu prin metadate.
2. **Filtrare.** Se elimină ce nu se poate reda sau nu se potrivește: cam, fișiere
   suspecte (`.exe`, arhive cu parolă), mărime absurdă pentru durată, limbă exclusă.
3. **Scor inițial**, din ce spun sursele, fără nicio conexiune:
   calitatea preferată (implicit 1080p), apoi numărul de seederi, cu o limită superioară
   ca să nu câștige mereu un număr umflat. Seederii raportați de indexere pot fi vechi
   sau falși, deci contează doar ca prim filtru.
4. **Cursă scurtă.** Primii 3 candidați pornesc în paralel, maxim ~5 secunde: metadate,
   peers conectați, viteza reală a primelor piese. Câștigă cel care ajunge primul la
   bufferul de pornire; ceilalți se opresc imediat.
5. **Rezervă în timpul redării.** Dacă viteza scade sub bitrate-ul fișierului ~20 de
   secunde, se trece pe următorul candidat cu aceeași calitate, la aceeași poziție.
   Pentru utilizator e o pauză scurtă de buffer, nu o eroare.

Reguli:
- Cursa înseamnă conexiuni la mai mulți peers, deci se face doar cu protecția activă
  (VPN sau proxy), ca tot traficul. Numărul de seederi se ia din ce trimite sursa sau
  prin scrape la tracker tot prin `net/`, niciodată direct.
- Alegerea manuală („Alege altă versiune”) are prioritate și se ține minte per titlu.
- Viteza măsurată se salvează câteva zile per sursă/tracker (tabela `source_stats`),
  ca data viitoare scorul inițial să fie mai bun.
- Cod: `stream/pick.rs` (scor, funcție pură, ușor de testat) și `stream/race.rs` (cursa).

---

## 5. Rețea și confidențialitate

```json
"network": {
  "mode": "interface",
  "interface": "wg0",
  "kill_switch": true,
  "socks5": null,
  "dht": false, "pex": false, "lsd": false,
  "upnp": false,
  "encryption": "prefer"
}
```

| Mod | Comportament |
|---|---|
| `direct` | normal, cu avertisment vizibil în interfață |
| `interface` (VPN) | se leagă **doar** de interfața dată; dacă dispare sau își schimbă IP-ul, totul intră pe pauză (kill switch, verificat la câteva secunde) |
| `socks5` | TCP prin proxy, **UDP oprit complet** (fără DHT, uTP sau trackere UDP) |

Întăriri:
- UPnP/NAT-PMP, DHT, PEX și LSD oprite implicit, cu explicație în Setări. Fără DHT,
  un magnet merge doar dacă include trackere.
- Criptare MSE/PE.
- **Test de scurgere IP** în Setări: arată ce IP vede un tracker de test.
- Client ținut la zi: `cargo-deny` + `cargo-audit` în CI, fuzzing (`cargo-fuzz`) pe
  tot ce vine din rețea (bencode, mesaje de la peeri, JSON/HTML de la indexere),
  verificare de actualizări.

---

## 6. Cache (ales de utilizator)

| Opțiune | Ce face |
|---|---|
| Șterge după vizionare | fișierul dispare când închizi playerul și s-a terminat seed-ul |
| **Limită de spațiu (implicit, 20 GB)** | păstrează, iar când se umple, șterge ce n-a mai fost deschis de cel mai mult timp |
| Păstrează tot | nu șterge nimic automat |

- Lângă limită apare spațiul liber de pe disc; limita nu poate depăși 90% din el.
- Folderul de cache se poate alege (de exemplu un disc extern).
- Ce e marcat „Păstrează” (o stea pe titlu) nu e șters niciodată automat.
- Când un fișier e șters, seed-ul lui se oprește, dar istoricul rămâne (secțiunea 8).

## 7. Seed (ales de utilizator, implicit de bun-simț)

Setări implicite:
- **în timpul descărcării:** seed activ, pentru că BitTorrent dă viteză celor care
  dau și ei înapoi;
- **în timpul redării:** upload limitat automat (implicit 1 MB/s), ca să nu încetinească
  descărcarea bucăților de care are nevoie playerul;
- **după terminare:** seed până la raport 1.0 **sau** 60 de minute, ce vine primul;
- **doar cât e aplicația deschisă:** fără proces în fundal;
- **niciodată fără protecție:** dacă kill switch-ul e activ și VPN-ul a căzut, nu există
  seed.

Toate se pot schimba în Setări: limita de upload, raportul țintă, timpul, „seed
nelimitat”, „fără seed după terminare”.

---

## 8. Istoric de vizionare (SQLite, local)

Istoricul **nu depinde de existența fișierului**. Un titlu șters din cache rămâne în
„Continuă vizionarea” cu poster, poziție și magnet, iar la Play torrentul pornește din
nou de unde ai rămas.

```sql
-- Ce este (film, episod, album foto); vine din metadate.
CREATE TABLE titles (
  id           INTEGER PRIMARY KEY,
  kind         TEXT NOT NULL,          -- movie / series / episode / collection / photos / other
  parent_id    INTEGER REFERENCES titles(id), -- episod → serial, film → colecție
  part_no      INTEGER,                -- ordinea filmului în colecție (Partea 1, 2…)
  title        TEXT NOT NULL,
  year         INTEGER,
  season       INTEGER,
  episode      INTEGER,
  overview     TEXT,
  poster_file  TEXT,                   -- poster salvat local, separat de cache
  source       TEXT NOT NULL,          -- tmdb / tvmaze / anilist / wikidata / torrent
  source_id    TEXT,                   -- id-ul din sursa respectivă
  user_fixed   INTEGER DEFAULT 0       -- 1 = ales manual de utilizator, nu se suprascrie
);

-- Fișierul concret: identificat stabil prin infohash + indexul fișierului.
CREATE TABLE media_files (
  id          INTEGER PRIMARY KEY,
  title_id    INTEGER REFERENCES titles(id),
  infohash    TEXT NOT NULL,
  file_index  INTEGER NOT NULL,
  file_name   TEXT NOT NULL,
  magnet      TEXT NOT NULL,           -- ca să poată fi pornit din nou după ștergere
  duration_s  REAL,
  UNIQUE (infohash, file_index)
);

-- Unde ai rămas (un rând per fișier).
CREATE TABLE watch_progress (
  media_file_id  INTEGER PRIMARY KEY REFERENCES media_files(id),
  position_s     REAL NOT NULL,
  finished       INTEGER DEFAULT 0,    -- 1 după ~90% din durată
  updated_at     TEXT NOT NULL
);

-- Fiecare sesiune de vizionare, pentru statistici și „văzut recent”.
CREATE TABLE watch_sessions (
  id             INTEGER PRIMARY KEY,
  media_file_id  INTEGER REFERENCES media_files(id),
  started_at     TEXT NOT NULL,
  ended_at       TEXT,
  watched_s      REAL DEFAULT 0
);

-- Viteza văzută de curând la fiecare sursă, pentru alegerea automată (secțiunea 4c).
CREATE TABLE source_stats (
  source       TEXT NOT NULL,          -- id-ul indexerului sau add-on-ului
  infohash     TEXT NOT NULL,
  seen_at      TEXT NOT NULL,
  peers        INTEGER,
  bytes_per_s  REAL,
  PRIMARY KEY (source, infohash)
);
```

- Progresul se salvează la ~10 secunde (din `time-pos` al mpv) și la închidere.
- Același film din două torrente diferite ajunge la același `titles.id` prin metadate,
  deci progresul se vede la titlu, nu doar la fișier.
- Migrări simple: `PRAGMA user_version` plus fișiere SQL numerotate (`001.sql`,
  `002.sql`…), fără framework.
- Crate: `rusqlite` (cu SQLite inclus, ca să meargă identic pe toate sistemele).

---

## 9. Metadate: lanț de surse, cu torrentul la final

Ordinea, oprindu-se la prima care reușește:

1. **Ce știm deja:** titlu corectat manual sau găsit anterior (din SQLite).
2. **ID IMDb din torrent:** multe torrente au un `.nfo` cu `tt1234567`. Dacă există,
   se caută direct după ID, fără ghicit.
3. **Parsarea numelui:** `Film.Name.2019.1080p.WEB` → titlu, an, sezon/episod, calitate.
4. **TMDB:** filme și seriale, cea mai bună acoperire. Cheie API gratuită; utilizatorul
   își poate pune cheia lui.
5. **TVmaze:** seriale, fără cheie.
6. **AniList:** anime, fără cheie.
7. **Wikidata:** rezervă generală, fără cheie.
8. **Ce oferă torrentul:** numele curățat, tag-urile și coperta din MKV/MP4, o captură
   din video la ~10% din durată ca poster, EXIF la poze (dată, cameră).

- Orice titlu are butonul „Nu e ăsta? Caută altul”. Alegerea manuală se salvează cu
  `user_fixed = 1` și nu mai e suprascrisă.
- Rezultatele și posterele se păstrează local, ca interfața să arate bine și offline.
- Cererile de metadate trec prin `net/`, ca orice alt trafic.
- Respectăm condițiile fiecărei surse (de exemplu atribuirea cerută de TMDB în „Despre”).

---

## 9b. Seriale și filme în mai multe părți

Două cazuri diferite, tratate la fel în interfață („părți” cu elemente în ordine):

**Seriale** (inclusiv seriale vechi de cinema, cu capitole):
- Metadatele dau lista completă: sezoane, episoade, titluri, durate (TMDB, TVmaze,
  Cinemeta prin `videos` din `/meta`). Add-on-urile Stremio cer stream-uri cu id-ul
  `tt…:sezon:episod`.
- **Pachete de sezon:** un singur torrent cu multe fișiere. Fiecare fișier se leagă de
  un episod după nume (`S01E04`, `1x04`, `Chapter 4`, `Ep 04`), apoi după ordine și
  durată dacă numele nu ajută. Se descarcă doar fișierul vizionat (prioritate 0 pentru
  restul), nu tot pachetul.
- **Episodul următor:** pe la 90% din episodul curent se descarcă primele ~30 de secunde
  din următorul, așa că pornește instant. La final apare „Urmează” cu numărătoare inversă
  și „Sari peste generic” (marcajele de generic vin din capitole MKV, dacă există).
- Progres per episod; „Continuă” pe Acasă arată episodul, nu serialul
  („Cap. 4 · Rămas 8 min”).
- Când lipsesc titlurile episoadelor, le numerotăm („Capitolul 3”) în loc să le ascundem.
- Opțiune „Păstrează tot sezonul pe disc” pentru vizionare offline.

**Filme în mai multe părți** (francize, „Partea 1/2”):
- Se recunosc din colecțiile TMDB (`belongs_to_collection`) și din nume („Part 2”,
  „Vol. 1”). Titlul colecției apare ca rând propriu, cu filmele în ordine (`part_no`).
- După ce termini o parte, următoarea apare în „Continuă”, ca un episod.
- Același lucru acoperă filmele împărțite în mai multe fișiere (`CD1`, `CD2`): se redau
  unul după altul ca un singur film, cu o singură bară de progres.

---

## 10. Interfața în stil Netflix

- **Acasă:** „Continuă vizionarea”, apoi rânduri pe categorii sau surse, postere mari.
- **Căutare:** toate sursele în paralel, filtre (calitate, mărime, seeders), duplicate
  grupate.
- **Pagina titlului:** poster, descriere, alegerea fișierului sau a calității, Play.
- **Player:** ecran complet, cu bara de progres care arată și ce s-a descărcat.
- **Galerie poze:** grilă de miniaturi; se descarcă întâi ce e vizibil pe ecran.
- **Descărcări** și **Setări** (rețea, surse, cache, seed, metadate).

## 11. GPUI și video

GPUI e alegerea: nativ, randat pe GPU, un singur limbaj, folosit în Zed și acum de
Discord. Riscurile: API-ul se schimbă des, documentația e subțire și **nu are
componentă video**.

Planul pentru video, în pași:
1. **mpv într-o fereastră separată:** merge din prima zi, redă orice format.
2. **Integrat în fereastra aplicației:** API-ul de randare libmpv într-o textură GPUI
   (n-am găsit pe nimeni care să fi făcut asta) sau `gpui-video-player` (GStreamer,
   încă tânăr).

Playerul stă izolat în `player/`, ca să poată fi schimbat fără să atingă restul.

---

## 12. Etape

**Faza 0: verificare.** Confirmăm că librqbit face ce ne trebuie: streaming cu seek,
SOCKS5, legare de interfață pe toate trei sistemele, DHT/UDP oprite, MSE/PE, limite de
upload. Ce lipsește devine o contribuție la librqbit sau un motiv să alegem altă
bibliotecă. Tot aici: o fereastră GPUI cu o grilă de postere care pornește pe Windows,
Linux și macOS, plus mpv care redă din serverul nostru HTTP.

**Faza 1: MVP în linie de comandă.** Magnet → stream → mpv. Politica de rețea completă
(secțiunea 5), cache și seed cu setările implicite.

**Faza 2: biblioteca locală.** SQLite cu istoric și progres, apoi lanțul de metadate,
inclusiv seriale (episoade din pachete de sezon) și colecții de filme (secțiunea 9b).

**Faza 3: surse.** Indexere JSON (formatul, validarea, comanda de test, 1–2 surse de
exemplu) și client pentru add-on-uri Stremio (manifest, catalog, meta, stream,
subtitrări; Cinemeta în lanțul de metadate). Alegerea automată a sursei (secțiunea 4c).

**Faza 4: interfața GPUI.** Acasă, Căutare, Titlu, Serial, Descărcări, Setări. Playerul
rămâne mpv extern; „Urmează” și „Sari peste generic” prin IPC-ul mpv.

**Faza 5: player integrat și galerie de poze.**

**Faza 6: finisare.** Fuzzing, testul de scurgere IP, actualizări, pachete semnate
pentru toate trei sistemele.

**Faza 7: Noctura Server** (secțiunea 13). Începe abia după ce clientul e gata și
merge cu add-on-urile Stremio (secțiunea 4b).

---

## 13. Noctura Server: program separat, pentru biblioteca ta

Un server pe care îl pornești pe un calculator, NAS sau VPS și în care îți pui
filmele, serialele și pozele. Le vezi apoi din Noctura și, cât permite protocolul, din
Stremio. E un program separat de client (alt binar, altă instalare), dar folosește
aceleași crate-uri: `torrent/`, `metadata/`, `library/`.

### Compatibilitate

| Client | Ce primește |
|---|---|
| **Noctura** | tot: filme, seriale, galerii de poze, conturi, progres |
| **Stremio** | serverul e și un add-on Stremio: `manifest`, `catalog`, `meta`, `stream`, `subtitles` (secțiunea 4b) |

- Pentru Stremio, un stream vine ca `infoHash` + `fileIdx`, cu trackerele serverului
  în `sources`, sau ca `url` HTTP direct (fișierul din S3 sau de pe disc).
- **Limite Stremio:** nu are galerie de poze și nici conturi în protocol. Accesul se
  face printr-un URL de manifest cu un token personal care se poate revoca. Pozele
  rămân doar în Noctura.

### Mai mulți utilizatori, cu roluri

Serverul are mai mulți utilizatori. Fiecare are contul lui, cu progresul, „Lista mea”
și istoricul lui. Ce poate face un cont depinde de rolul lui:

| Rol | Ce poate |
|---|---|
| **Administrator** | tot: utilizatori și roluri, stocare și S3, setări, jurnal |
| **Editor** | adaugă, editează și șterge filme, seriale și albume în bibliotecile primite |
| **Membru** | vede bibliotecile primite; își face albume proprii de poze, cât îi permite cota |
| **Invitat** | doar ce i s-a dat printr-un link de partajare, fără cont |

- **Biblioteci:** conținutul stă în biblioteci, de pildă „Filme”, „Seriale”, „Poze de
  familie”. Fiecare utilizator primește acces la anumite biblioteci, deci doi membri pot
  vedea lucruri diferite pe același server.
- **Rolurile sunt fixe.** Sunt cele patru de mai sus, nu roluri făcute de mână. Pe
  lângă ele, contul poate avea câteva bife: „poate descărca pentru offline”, „poate
  partaja”, o cotă de spațiu și o limită de vârstă pentru conținut (pentru copii).
- **Invitații:** administratorul creează un link de invitație cu rolul și bibliotecile
  deja alese. Fără înregistrare liberă: nimeni nu-și face singur cont.
- **Stremio:** fiecare utilizator are tokenul lui în URL-ul manifestului, deci și în
  Stremio vede doar bibliotecile lui. Tokenul se revocă din cont.
- **Verificare pe server:** drepturile se verifică la fiecare cerere: catalog, stream,
  poză, miniatură. Un link ghicit sau copiat nu ocolește rolul.
- **Jurnal:** jurnalul de acces arată cine a adăugat, a șters sau a partajat ceva.

### Adăugare ușoară

O interfață web de administrare, făcută pentru oameni care nu știu ce e un torrent:
1. **Tragi fișierele sau un folder** în pagină (sau dai un magnet sau un link).
2. **Serverul recunoaște singur ce e.** Folosește lanțul de metadate din secțiunea 9:
   titlul, anul, posterul, iar la seriale sezonul și episodul din nume (`S01E04`). Pachetele
   de sezon se împart pe episoade.
3. **Vezi o previzualizare și corectezi** ce n-a ghicit („Nu e ăsta? Caută altul”).
   Abia apoi apeși „Publică”.
4. **Serverul verifică dacă se poate reda.** Cu ffprobe vede codecurile și te avertizează
   dacă un client nu le poate reda. Tot aici se pot adăuga subtitrări.
5. **Serverul face torrentul, îl seed-ează și titlul apare în catalog.**

Pe lângă asta: editarea metadatelor, colecții, „Partea 1/2” (secțiunea 9b), ștergere și
spațiul folosit.

### Stocare: disc local sau S3

- Merge cu orice serviciu compatibil S3: AWS S3, MinIO, Cloudflare R2, Backblaze B2,
  Wasabi.
- Serverul seed-ează direct din S3, citind doar bucățile cerute (cereri cu `Range`).
  Ce se cere des rămâne într-un cache local, cu limită de spațiu.
- Torrentele generate au și **webseed** (BEP 19): un URL HTTP (pre-semnat sau public)
  spre fișierul din S3, ca un client să poată descărca și când nu e niciun peer.
  Clientul Noctura trebuie deci să știe webseed: librqbit nu știe încă, iar ce avem
  acum (rezerva HTTP din `crates/torrent`) e un început.
- Cheile S3 stau doar pe server, nu ajung niciodată la clienți.

### Galerie de poze cu autentificare

- Albume, cu miniaturi și variante mai mici generate pe server; datele din EXIF
  (data, camera). Pozele mari se încarcă abia când le deschizi.
- **Conturi și roluri,** ca mai sus. Un album e privat, partajat cu anumiți
  utilizatori sau dat printr-un link de partajare cu expirare și parolă opțională.
- **Securitate:**
  - parolele se salvează cu argon2;
  - sesiunile au token-uri care expiră și se pot revoca;
  - încercările de autentificare au o limită;
  - HTTPS e obligatoriu în afara rețelei locale (Let's Encrypt sau un reverse proxy);
  - un jurnal de acces.

### Cum se instalează

- Un singur binar pentru Linux, macOS și Windows, plus o imagine Docker.
- Configurarea se face într-un fișier (porturi, stocare, S3, domeniu). Tot restul se
  face din interfața web.
- Prima pornire are un asistent: contul de administrator, unde stau fișierele și
  conectarea la S3.
- Codul stă în `server/` în același workspace, pe lângă crate-urile comune. Licența e
  tot GPL-3.0-or-later.
- Serverul publică doar ce încarcă cel care îl administrează, iar responsabilitatea
  pentru conținut e a lui.

---

## 14. Sincronizare între dispozitive

Două variante, fiecare pornită din Setări, pe profil: **prin Noctura Server** sau **prin
Trakt.tv**. Pot merge și amândouă deodată. Fără niciuna, totul rămâne local, ca acum.

| Ce | Noctura Server | Trakt.tv |
|---|---|---|
| Unde ai rămas într-un film sau episod | da | da (`sync/playback`) |
| Ce ai văzut | da | da (`sync/history`) |
| Lista mea | da | da, ca watchlist (cel mult 250 de titluri la contul gratuit) |
| Gusturile pentru recomandări | da | nu |
| Setările (VPN, cache, sursele) | nu: diferă de la un dispozitiv la altul | nu |

Biblioteca locală rămâne locul de lucru: aplicația scrie întâi acolo, ca până acum,
iar sincronizarea trimite și aduce schimbările în fundal. Fără rețea, schimbările stau
la coadă și pleacă la următoarea legătură.

### A. Prin Noctura Server

- **Legarea:** adresa serverului, numele și parola contului. Merge prin
  `POST /addon/login`, care există deja și dă o sesiune de 30 de zile. Fiecare profil
  local se leagă de un cont de pe server.
- **Pe server, două rute noi:** `POST /api/sync` primește schimbările aplicației, iar
  `GET /api/sync?since=N` dă schimbările contului primite după pasul N, pe pagini.
  O schimbare are un fel (`progress`, `list`, `taste`), o cheie (de pildă
  `infohash:fișier`) și un JSON al aplicației, pe care serverul îl păstrează fără să-l
  înțeleagă (`sync_store.rs`, în `accounts.db`). Așa o dată nouă de sincronizat cere
  schimbări doar în aplicație.
- **Când:** la pornire, la ieșirea din player, la o schimbare în Lista mea și la câteva
  minute cât aplicația e deschisă.
- **Conflicte:** pentru fiecare cheie câștigă schimbarea cea mai nouă, după ora
  dispozitivului. Așa o schimbare făcută fără rețea și trimisă mai târziu nu trece
  înaintea uneia mai noi. O oră din viitor (ceas greșit) devine ora serverului. Un
  titlu scos din Lista mea se trimite ca ștergere, ca să nu reapară de pe alt
  dispozitiv.
- **Din afara casei:** serverul răspunde doar în rețeaua din casă și pe Tailscale
  (`lan.rs`). Nu deschidem nimic nou spre internet.
- Fiecare cont își vede doar istoricul lui; drepturile se verifică la fiecare cerere,
  ca peste tot pe server.

### B. Prin Trakt.tv

- **Conectarea, cu cod pe dispozitiv:** aplicația arată un cod scurt și adresa
  trakt.tv/activate; omul scrie codul în browser, iar aplicația primește tokenul și
  tokenul de reîmprospătare, salvate în folderul profilului. Noctura se înregistrează
  o dată ca aplicație pe trakt.tv; `client_id` stă în cod, ca la orice aplicație
  open source.
- **Ce trimitem:** din player, `scrobble/start`, `scrobble/pause` și `scrobble/stop`
  (peste 80% înseamnă văzut), plus schimbările din Lista mea.
- **Ce citim:** întâi `sync/last_activities`, ca să cerem doar ce s-a schimbat; apoi
  `sync/playback`, `sync/watchlist` și `sync/history`, mereu pe pagini, pentru că fără
  paginare Trakt dă doar prima pagină.
- **Doar titluri cu ID:** Trakt cunoaște filmele după IMDb sau TMDB. Filmele de pe
  Internet Archive fără un astfel de ID nu ajung acolo.
- **Confidențialitate:** Trakt află tot ce vezi. La conectare spunem asta clar.
  Cererile trec prin `net/`, pe drumul ales în Confidențialitate.
- **Limite:** codul 420 înseamnă o limită a contului atinsă, iar 426 o funcție doar
  pentru VIP; amândouă devin un mesaj, nu o eroare. Limitele se citesc din
  `users/settings`, nu le scriem în cod. Se spune că un cont gratuit poate avea o
  singură aplicație conectată, deci conectarea Noctura poate deconecta Stremio;
  trebuie verificat la implementare.

### Ordinea

1. Serverul: `/api/sync`, cu teste (repo-ul noctura-server). Făcut.
2. Aplicația: legarea profilului de un cont (Setări → Server acasă), coada de
   schimbări (`sync.json` în folderul profilului) și bucla de sincronizare
   (`noctura_sync.rs`). Făcut.
3. Trakt: conectarea cu cod, scrobble din player, apoi citirea istoricului și a listei.

Aplicațiile de mobil de mai târziu folosesc aceleași două variante.
