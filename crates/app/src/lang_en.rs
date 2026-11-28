//! Traducerile în engleză: perechi („text în română”, „text în engleză”).
//! Ce lipsește de aici apare în română, deci o traducere uitată nu strică nimic.

use std::collections::HashMap;
use std::sync::LazyLock;

/// Tabelul se construiește o singură dată, la prima căutare.
static TABLE: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| PAIRS.iter().copied().collect());

pub fn find(ro: &str) -> Option<&'static str> {
    TABLE.get(ro).copied()
}

const PAIRS: &[(&str, &str)] = &[
    // Meniul de sus și meniurile derulante
    ("Acasă", "Home"),
    ("Filme", "Movies"),
    ("Seriale", "Series"),
    ("Poze", "Photos"),
    ("Lista mea", "My List"),
    ("Profilul tău", "Your profile"),
    ("Biblioteca de pe acest Mac", "The library on this Mac"),
    ("Setări", "Settings"),
    ("Surse și add-on-uri", "Sources and add-ons"),
    ("Refă configurarea", "Run setup again"),
    ("Ieși din Swell", "Quit Swell"),
    ("Limba", "Language"),
    ("Ești protejat", "You're protected"),
    (
        "Ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.",
        "Other users see the VPN's address, not yours.",
    ),
    ("Conexiunea", "Connection"),
    ("VPN ({}) · activă", "VPN ({}) · active"),
    ("VPN ({}) · deconectată", "VPN ({}) · disconnected"),
    (
        "Proxy SOCKS5 ({}) · răspunde",
        "SOCKS5 proxy ({}) · answering",
    ),
    (
        "Proxy SOCKS5 ({}) · nu răspunde",
        "SOCKS5 proxy ({}) · not answering",
    ),
    ("Direct, fără VPN", "Direct, no VPN"),
    ("Kill switch-ul e oprit", "The kill switch is off"),
    ("Dacă proxy-ul cade", "If the proxy drops"),
    ("Torentele nu se pot conecta", "Torrents can't connect"),
    ("Dacă VPN-ul cade", "If the VPN drops"),
    ("Totul se oprește", "Everything stops"),
    ("Setări de confidențialitate", "Privacy settings"),
    ("Descărcări active · {}", "Active downloads · {}"),
    ("Stocare și descărcări", "Storage and downloads"),
    // Acasă
    ("Redă", "Play"),
    ("Mai multe", "More info"),
    ("Ai rămas la {}", "You stopped at {}"),
    ("Continuă vizionarea", "Continue watching"),
    ("Rămas {} min", "{} min left"),
    ("Cap. {}", "Ch. {}"),
    ("{p}% · {v} · în player", "{p}% · {v} · in the player"),
    ("Gata · trimite altora cu {u}", "Done · sharing at {u}"),
    ("{p}% · pe pauză", "{p}% · paused"),
    (
        "Nicio descărcare de când ai deschis Swell.",
        "No downloads since you opened Swell.",
    ),
    ("Oprește", "Stop"),
    ("În cache: {}", "In the cache: {}"),
    ("liber pe disc: {}", "free on disk: {}"),
    ("Șters din cache", "Removed from cache"),
    // Filme și Lista mea
    (
        "Filme din domeniul public de pe Internet Archive și din add-on-urile tale.",
        "Public-domain films from the Internet Archive and from your add-ons.",
    ),
    (
        "Filmele apar aici când răspunde Internet Archive.",
        "Films show up here once the Internet Archive answers.",
    ),
    ("{} filme", "{} movies"),
    ("Toate", "All"),
    (
        "Ce vrei să vezi mai târziu, pe acest Mac.",
        "What you want to watch later, on this Mac.",
    ),
    ("Lista ta e goală", "Your list is empty"),
    (
        "Deschide un titlu și apasă + ca să-l adaugi aici.",
        "Open a title and press + to add it here.",
    ),
    // Fereastra de detalii
    ("Redă de la {}", "Play from {}"),
    (
        "Păstrat pe disc, nu se șterge automat",
        "Kept on disk, never deleted automatically",
    ),
    (
        "Informații greșite? Alege alt titlu din căutare.",
        "Wrong information? Pick another title from search.",
    ),
    ("[Add-on de stream-uri]", "[Stream add-on]"),
    ("Mai multe ca acesta", "More like this"),
    ("Licență", "License"),
    ("{} min rămase", "{} min left"),
    // Căutare
    (
        "Caută filme, genuri sau studiouri",
        "Search movies, genres or studios",
    ),
    ("Niciun rezultat pentru „{}”", "No results for “{}”"),
    ("Ai putea căuta și:", "You could also search for:"),
    ("Rezultate pentru „{}”", "Results for “{}”"),
    // Seriale
    ("Urmează", "Up next"),
    ("Pornește în {} s", "Starts in {} s"),
    ("Pornește acum", "Play now"),
    ("Anulează", "Cancel"),
    (
        "Serialele începute, cele din Lista mea și seriale de cinema din domeniul public.",
        "Series you started, the ones in My List and public-domain movie serials.",
    ),
    ("Serial", "Series"),
    ("Serial de cinema", "Movie serial"),
    ("SERIAL", "SERIES"),
    ("SERIAL · {} CAPITOLE", "SERIAL · {} CHAPTERS"),
    ("SERIAL · {} SEZOANE", "SERIES · {} SEASONS"),
    ("SERIAL · {} EPISOADE", "SERIES · {} EPISODES"),
    (
        "Toate cele {} capitole sunt într-un singur torrent. Descărcăm doar capitolul pe care îl vezi și începutul celui următor, ca să treci direct mai departe.",
        "All {} chapters are in a single torrent. We only download the chapter you're watching and the start of the next one, so you can go straight on.",
    ),
    ("Capitole", "Chapters"),
    ("Capitolul {}", "Chapter {}"),
    ("Episodul {}", "Episode {}"),
    ("Sezonul {}", "Season {}"),
    ("Speciale", "Specials"),
    ("Continuă: {}", "Continue: {}"),
    ("Redă: {}", "Play: {}"),
    ("Toate episoadele", "All episodes"),
    ("Păstrează serialul pe disc", "Keep the series on disk"),
    (
        "Serialul se păstrează pe disc",
        "The series is kept on disk",
    ),
    ("Se citesc episoadele…", "Reading the episodes…"),
    (
        "Nu am găsit episoadele acestui serial.",
        "We couldn't find this series' episodes.",
    ),
    ("≈ {} min", "≈ {} min"),
    ("Încă nu l-ai văzut", "Not watched yet"),
    ("Văzut", "Watched"),
    ("Se caută variante…", "Looking for versions…"),
    (
        "Niciun add-on nu are o variantă pentru acest episod.",
        "No add-on has a version of this episode.",
    ),
    (
        "Se descarcă doar când ajungi la el",
        "Downloads only when you get to it",
    ),
    // Setări
    ("Avansat", "Advanced"),
    ("DHT, PEX, UPnP, criptare", "DHT, PEX, UPnP, encryption"),
    ("Cum te conectezi", "How you connect"),
    ("Prin VPN", "Through a VPN"),
    ("Recomandat", "Recommended"),
    (
        "Tot traficul trece prin conexiunea VPN pe care o alegi.",
        "All traffic goes through the VPN connection you choose.",
    ),
    ("Prin proxy SOCKS5", "Through a SOCKS5 proxy"),
    (
        "Pentru cine are deja un proxy. Unele funcții se opresc automat.",
        "For those who already have a proxy. Some features turn off automatically.",
    ),
    (
        "Cel mai simplu, dar adresa ta IP e vizibilă.",
        "The simplest, but your IP address is visible.",
    ),
    ("Criptarea protocolului", "Protocol encryption"),
    ("Preferată", "Preferred"),
    ("Obligatorie", "Required"),
    ("Oprită", "Off"),
    ("Alege…", "Choose…"),
    ("Folderul pentru filme", "Movies folder"),
    (
        "Poate fi și pe un disc extern.",
        "It can also be on an external drive.",
    ),
    (
        "Folderul ales nu se poate folosi: lipsește sau nu se poate scrie în el. Până îl repari, filmele se descarcă în folderul obișnuit al aplicației.",
        "The chosen folder can't be used: it's missing or can't be written to. Until you fix it, movies download to the app's usual folder.",
    ),
    ("Conexiunea VPN", "VPN connection"),
    ("socks5://gazdă:1080", "socks5://host:1080"),
    ("Adresa proxy-ului", "Proxy address"),
    (
        "În acest mod oprim DHT și uTP, care ar ocoli proxy-ul. Trackerele UDP din torrent pot vedea totuși adresa ta reală (o limită a motorului).",
        "In this mode we turn off DHT and uTP, which would bypass the proxy. UDP trackers in the torrent can still see your real address (an engine limit).",
    ),
    (
        "Fără VPN, ceilalți utilizatori îți văd adresa IP reală.",
        "Without a VPN, other users see your real IP address.",
    ),
    (
        "Oprește totul dacă VPN-ul cade",
        "Stop everything if the VPN drops",
    ),
    (
        "Descărcările se pun pe pauză până revine conexiunea.",
        "Downloads pause until the connection is back.",
    ),
    (
        "Ceilalți utilizatori văd adresa proxy-ului, nu pe a ta.",
        "Other users see the proxy's address, not yours.",
    ),
    ("Nu ești protejat", "You're not protected"),
    (
        "Ceilalți utilizatori îți văd adresa IP reală.",
        "Other users see your real IP address.",
    ),
    ("acum 2 minute", "2 minutes ago"),
    ("chiar acum", "just now"),
    ("Ultima verificare: {}.", "Last checked: {}."),
    ("Verifică din nou", "Check again"),
    (
        "Găsește surse fără tracker, dar te face vizibil întregii rețele.",
        "Finds sources without a tracker, but makes you visible to the whole network.",
    ),
    (
        "Sursele își trimit una alteia liste de alte surse.",
        "Sources share lists of other sources with each other.",
    ),
    ("Descoperire locală", "Local discovery"),
    (
        "Caută surse în rețeaua ta de acasă.",
        "Looks for sources on your home network.",
    ),
    (
        "Deschide automat un port în router.",
        "Opens a port on your router automatically.",
    ),
    ("Oprit de proxy.", "Turned off by the proxy."),
    ("Confidențialitate", "Privacy"),
    ("Stocare și seed", "Storage and seeding"),
    ("Stocare", "Storage"),
    ("Șterge după ce văd", "Delete after I watch"),
    ("Nu ocupă spațiu deloc.", "Takes up no space at all."),
    ("Păstrează până la o limită", "Keep up to a limit"),
    ("Cele mai vechi pleacă primele.", "The oldest go first."),
    ("Păstrează tot", "Keep everything"),
    (
        "Nimic nu se șterge automat.",
        "Nothing is deleted automatically.",
    ),
    (
        "Ajută și pe alții după ce termini",
        "Help others after you finish",
    ),
    (
        "Până trimiți cât ai primit, cel mult o oră, doar cât e aplicația deschisă. În timpul filmului, trimiterea e limitată ca să nu te încetinească.",
        "Until you've sent back what you received, for an hour at most, only while the app is open. During the movie, uploading is limited so it doesn't slow you down.",
    ),
    ("Spațiu folosit pentru filme", "Space used for movies"),
    ("{folosit} din {limita} GB", "{folosit} of {limita} GB"),
    (
        "Ce marchezi cu „Păstrează pe disc” nu se șterge. Istoricul rămâne chiar și după ce fișierele sunt șterse.",
        "Anything you mark with “Keep on disk” is never deleted. Your history stays even after the files are deleted.",
    ),
    (
        "Limita e mai mică decât ce ai acum: cele mai vechi filme se vor șterge.",
        "The limit is lower than what you have now: the oldest movies will be deleted.",
    ),
    ("Adaugă o sursă", "Add a source"),
    (
        "Lipește linkul unui add-on Stremio (manifest.json) sau alege un fișier JSON cu definiția unei surse.",
        "Paste the link of a Stremio add-on (manifest.json) or choose a JSON file with a source definition.",
    ),
    ("Adaugă", "Add"),
    ("Alege fișier JSON", "Choose JSON file"),
    ("Sursele tale", "Your sources"),
    ("Elimină", "Remove"),
    ("Vezi eroarea", "Show error"),
    ("Ascunde eroarea", "Hide error"),
    (
        "Sursele află ce titlu cauți sau vezi, dar nu și adresa ta: cererile trec prin VPN. Nu rulăm cod din ele, doar citim răspunsurile JSON.",
        "Sources learn which title you search for or watch, but not your address: requests go through the VPN. We never run code from them, we only read their JSON responses.",
    ),
    ("ADD-ON STREMIO", "STREMIO ADD-ON"),
    ("SURSĂ JSON", "JSON SOURCE"),
    (
        "Cataloage și informații despre filme și seriale",
        "Catalogs and info about movies and series",
    ),
    ("Filme și seriale", "Movies and series"),
    ("Filme, seriale și poze", "Movies, series and photos"),
    ("Internet Archive (imagini)", "Internet Archive (images)"),
    ("Definiție stricată", "Broken definition"),
    (
        "Definiția are o greșeală și nu se poate folosi.",
        "The definition has a mistake and can't be used.",
    ),
    // Configurare
    ("Începe", "Get started"),
    (
        "Filme bune, gratuite și legale. Le pornești într-o clipă.",
        "Good movies, free and legal. Start them in an instant.",
    ),
    (
        "Filme libere, din domeniul public sau cu licențe deschise.",
        "Free movies, from the public domain or under open licenses.",
    ),
    (
        "Pornesc imediat, cât timp se descarcă.",
        "They start right away, while they download.",
    ),
    (
        "Adresa ta IP rămâne ascunsă, prin VPN sau proxy.",
        "Your IP address stays hidden, through a VPN or proxy.",
    ),
    (
        "Durează un minut. Poți schimba totul oricând din Setări.",
        "It takes a minute. You can change everything anytime in Settings.",
    ),
    ("Înapoi", "Back"),
    ("Continuă", "Continue"),
    ("Intră în Swell", "Enter Swell"),
    ("Pasul {pas} din {total}", "Step {pas} of {total}"),
    ("PASUL {pas} DIN {total}", "STEP {pas} OF {total}"),
    ("Protecția IP", "IP protection"),
    (
        "Alege cum te conectezi. Prin VPN, ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.",
        "Choose how you connect. Through a VPN, other users see the VPN's address, not yours.",
    ),
    ("Interfața VPN", "VPN interface"),
    (
        "Filmele se descarcă pe disc cât le vezi. Alege cât spațiu le dai.",
        "Movies download to disk while you watch. Choose how much space they get.",
    ),
    ("Limita", "Limit"),
    (
        "Până trimiți cât ai primit, cel mult o oră, doar cât e aplicația deschisă.",
        "Until you've sent back what you received, for an hour at most, only while the app is open.",
    ),
    ("Surse", "Sources"),
    (
        "Swell caută filme în sursele pornite aici. Poți adăuga altele oricând din Setări.",
        "Swell looks for movies in the sources turned on here. You can add more anytime in Settings.",
    ),
    ("Gata", "Done"),
    (
        "Așa e configurat Swell. Poți schimba orice oricând din Setări.",
        "This is how Swell is set up. You can change anything anytime in Settings.",
    ),
    (
        "Direct: adresa IP e vizibilă",
        "Direct: your IP address is visible",
    ),
    ("Descărcările continuă", "Downloads keep going"),
    ("Nu se aplică", "Doesn't apply"),
    ("Se șterg după ce le vezi", "Deleted after you watch them"),
    ("Păstrate până la {} GB", "Kept up to {} GB"),
    ("Păstrate toate", "All kept"),
    ("Filmele văzute", "Watched movies"),
    ("Folderul", "Folder"),
    ("Surse pornite", "Sources on"),
    ("{pornite} din {total}", "{pornite} of {total}"),
    // Poze
    ("Se încarcă albumele…", "Loading albums…"),
    (
        "Albumele nu s-au putut încărca. Verifică rețeaua din Setări.",
        "Albums couldn't be loaded. Check the network in Settings.",
    ),
    (
        "Se încarcă pozele albumului…",
        "Loading the album's photos…",
    ),
    ("Se descarcă poza…", "Downloading the photo…"),
    (
        "Poza nu s-a putut descărca.",
        "The photo couldn't be downloaded.",
    ),
    (
        "Fără restricții de copyright cunoscute",
        "No known copyright restrictions",
    ),
    ("{} din {} gata", "{} of {} ready"),
    (
        "Pozele pe care le vezi pe ecran se descarcă primele. Cele estompate urmează.",
        "Photos you can see on screen download first. The dimmed ones come next.",
    ),
    // Player
    ("Fără VPN", "No VPN"),
    ("Flash Gordon · Cap. 4", "Flash Gordon · Ch. 4"),
    ("Calitate", "Quality"),
    ("Pregătit înainte", "Buffered ahead"),
    ("{} s", "{} s"),
    ("Descărcat", "Downloaded"),
    ("Furnizor", "Provider"),
    ("Link direct", "Direct link"),
    ("Seederi conectați", "Connected seeders"),
    ("{} din {}", "{} of {}"),
    ("Trimis altora", "Shared with others"),
    ("limitat la 1 MB/s", "limited to 1 MB/s"),
    ("Conexiune", "Connection"),
    ("Directă · fără VPN", "Direct · no VPN"),
    (
        "Pe bara de progres: părți descărcate, poți sări acolo instant",
        "On the progress bar: downloaded parts, you can jump there instantly",
    ),
    // Fără „pentru acest film”: mesajul apare și la episoadele unui serial.
    ("Nu există subtitrări", "No subtitles available"),
    ("Subtitrări oprite", "Subtitles off"),
    // Limbile subtitrărilor (vezi `subs_pick.rs`)
    ("Română", "Romanian"),
    ("Engleză", "English"),
    ("Franceză", "French"),
    ("Germană", "German"),
    ("Spaniolă", "Spanish"),
    ("Italiană", "Italian"),
    ("Maghiară", "Hungarian"),
    ("Portugheză", "Portuguese"),
    ("Portugheză (Brazilia)", "Portuguese (Brazil)"),
    ("Volum {}%", "Volume {}%"),
    ("Sunet oprit", "Sound off"),
    (
        "Nu mai e loc pe disc pentru acest film. Fă loc (cel puțin 1 GB liber) și încearcă din nou.",
        "There is no room left on the disk for this movie. Free up some space (at least 1 GB) and try again.",
    ),
    (
        "Filmul nu a putut porni. Încearcă din nou puțin mai târziu.",
        "The movie could not start. Try again a little later.",
    ),
    ("Liber pe disc: {}", "Free on disk: {}"),
    (
        "filmele pot ocupa cel mult {}, 90% din spațiu",
        "movies can use at most {}, 90% of the space",
    ),
    // Căutarea în surse și detaliile de la archive.org
    ("O sursă căutată", "One source searched"),
    ("{} surse căutate", "{} sources searched"),
    ("{} cu probleme", "{} with problems"),
    (
        "Scrie un titlu, un regizor sau un actor. Căutăm în toate sursele de filme.",
        "Type a title, a director or an actor. We search every movie source.",
    ),
    ("Se caută „{}”…", "Searching for “{}”…"),
    ("Căutarea n-a mers", "The search didn't work"),
    (
        "Nicio sursă n-a răspuns. Verifică legătura la internet și încearcă din nou.",
        "No source answered. Check your internet connection and try again.",
    ),
    (
        "Încearcă alt titlu sau un nume. Sursele au mai ales titluri în engleză.",
        "Try another title or a name. The sources mostly have English titles.",
    ),
    ("Se citesc detaliile…", "Reading the details…"),
    (
        "Se alege cel mai mare fișier video din torrent.",
        "The largest video file in the torrent is picked.",
    ),
    ("Se redă de la {}", "Plays from {}"),
    ("Autor", "Author"),
    ("Regie", "Director"),
    // Add-on-urile Stremio, în Setări → Surse și add-on-uri
    (
        "Se citește manifestul add-on-ului…",
        "Reading the add-on's manifest…",
    ),
    (
        "Nu e un add-on pe care să-l putem folosi: {}",
        "This isn't an add-on we can use: {}",
    ),
    ("Instalează", "Install"),
    ("Renunță", "Cancel"),
    (
        "Add-on-ul va afla ID-urile titlurilor pe care le cauți și le vezi (de obicei ID-ul IMDb). Cererile trec pe drumul ales în Confidențialitate, dar ce aduce add-on-ul e alegerea și răspunderea ta.",
        "The add-on will learn the IDs of the titles you search for and watch (usually the IMDb ID). Requests take the route chosen in Privacy, but what the add-on brings is your choice and your responsibility.",
    ),
    (
        "Știe: {can} · pentru: {kinds}",
        "Can do: {can} · for: {kinds}",
    ),
    ("cataloage", "catalogs"),
    ("detalii", "details"),
    ("surse de redare", "playback sources"),
    ("subtitrări", "subtitles"),
    ("filme", "movies"),
    ("seriale", "series"),
    ("canale", "channels"),
    ("Distribuție", "Cast"),
    ("Episoade", "Episodes"),
    ("Se încarcă episoadele…", "Loading the episodes…"),
    ("Automat (VPN-ul pornit)", "Automatic (the VPN that is on)"),
    (
        "Lasă câmpul gol și Swell folosește VPN-ul pornit, oricare ar fi. Scrie o interfață (de exemplu utun4) doar dacă vrei una anume.",
        "Leave it empty and Swell uses whichever VPN is on. Type an interface (for example utun4) only if you want a specific one.",
    ),
    ("VPN · niciunul pornit", "VPN · none is on"),
    (
        "Subtitrări pentru filme și seriale, în limba ta",
        "Subtitles for films and series, in your language",
    ),
    ("Informații de la", "Details from"),
    ("Domeniu public", "Public domain"),
    (
        "Detaliile nu s-au putut aduce acum. Titlul se poate reda oricum.",
        "The details couldn't be fetched right now. The title can still be played.",
    ),
    // Protecția rețelei: semnul din player, fila Confidențialitate, kill switch-ul
    ("Protejat", "Protected"),
    ("VPN deconectat", "VPN disconnected"),
    ("Proxy indisponibil", "Proxy unavailable"),
    (
        "Modul nou se aplică după ce ieși din Setări.",
        "The new mode applies once you leave Settings.",
    ),
    (
        "VPN-ul nu e conectat, așa că torentele nu pornesc până revine.",
        "The VPN isn't connected, so torrents won't start until it's back.",
    ),
    (
        "Proxy-ul nu răspunde, așa că torentele nu se pot conecta.",
        "The proxy isn't answering, so torrents can't connect.",
    ),
    (
        "Protecția nu merge acum (VPN-ul nu e conectat sau proxy-ul nu răspunde), așa că torrentul e oprit, ca să nu ți se vadă adresa IP. Verifică în Setări → Confidențialitate, apoi deschide filmul din nou.",
        "Protection isn't working right now (the VPN isn't connected or the proxy isn't answering), so the torrent is stopped to keep your IP address hidden. Check Settings → Privacy, then open the film again.",
    ),
    ("Episodul {} din {}", "Episode {} of {}"),
    (
        "Se caută variante în add-on-uri…",
        "Looking for versions in add-ons…",
    ),
    (
        "Niciun add-on instalat nu are o variantă de redare pentru acest titlu.",
        "None of the installed add-ons has a version to play for this title.",
    ),
    (
        "Alege întâi o variantă din fereastra de detalii.",
        "Pick a version in the details window first.",
    ),
    (
        "Această variantă se deschide doar în afara aplicației.",
        "This version only opens outside the app.",
    ),
    ("Aleasă de tine", "Your choice"),
    ("Redă de la {}", "Play from {}"),
];
