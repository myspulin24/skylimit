# Změny

Všechny podstatné změny Skylimitu, od nejnovější verze po nejstarší.

Formát vychází z [Keep a Changelog 1.1.0](https://keepachangelog.com/cs/1.1.0/)
a čísla verzí se řídí [Semantic Versioning 2.0.0-rc.2](https://semver.org/spec/v2.0.0-rc.2.html).
Píše se pro toho, kdo aplikaci používá: co se změní na obrazovce, v datech
nebo v instalaci, ne které soubory se upravily.

**Sekce k dané verzi se stane textem vydání na GitHubu i poznámkami v okně
aktualizace.** Vydání bez sekce tady se nesestaví; hlídá to workflow i testy.

## Verzování

Číslo verze má tvar `MAJOR.MINOR.PATCH` (například `0.6.0`), tři nezáporná
celá čísla bez úvodních nul. Vydaná verze se už nikdy nemění: každá oprava
znamená nové číslo.

**Veřejné API Skylimitu** (SemVer, pravidlo 1) tvoří to, na co se spoléhají
uživatelé a jejich data, ne vzhled rozhraní:

- **Data:** složka `skylimit-data`, databáze `history.sqlite` a `settings.json`.
  Nová verze musí přečíst data každé starší verze se stejným `MAJOR`.
- **Aktualizace:** kanál `latest.json` v GitHub Releases a podpisový klíč
  zabudovaný v aplikaci. Nainstalovaná verze musí najít a ověřit každou další.
- **Instalace:** identifikátor `cz.myspulin.skylimit`, název programu
  a podporované systémy (Windows, macOS, Linux).
- **Proměnné prostředí:** `SKYLIMIT_AUTO_UPDATE` a `SKYLIMIT_FEEDBACK_URL`.
- **Zpětná vazba:** tvar zprávy, kterou aplikace posílá Workeru (`POST /v1/feedback`).

Podle toho se zvyšuje:

| Část | Kdy | Příklad |
| --- | --- | --- |
| `PATCH` | Opravy chyb, které nic z veřejného API nemění | `0.6.0` → `0.6.1` |
| `MINOR` | Nové funkce, nastavení s výchozí hodnotou, nové proměnné; zastarání (označení k pozdějšímu odstranění) | `0.6.1` → `0.7.0` |
| `MAJOR` | Cokoli nekompatibilního: data, která nová verze nepřečte, nový podpisový klíč, odebraná funkce, nastavení, proměnná nebo systém | `1.4.2` → `2.0.0` |

Dokud je `MAJOR` nula (`0.y.z`), jde o počáteční vývoj a podle SemVer se
smí změnit cokoli. I tak se tu drží pravidla z tabulky výš a data se při
změně vždy převedou (jako složka `ai-usage-data` ve verzi 0.5.0). Verze
`1.0.0` přijde, až bude veřejné API ustálené.

**Předběžné verze** mají za číslem pomlčku a označení, například
`0.7.0-rc.1`. Mají nižší přednost než stejné číslo bez označení
(`0.7.0-rc.1` < `0.7.0`). Na GitHubu vycházejí jako *pre-release* a updater
v aplikaci je nenabízí. Metadata sestavení (`+…`) se nepoužívají.

Číslo verze je na čtyřech místech, která se mění vždy společně:
`package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`
a `Cargo.lock`. Soulad hlídá `scripts/version.test.mjs`. V aplikaci je verze
v patičce widgetu, v patičce okna aplikace a v **Nastavení › O aplikaci**.

Postup vydání: sekce `[Nevydáno]` se přejmenuje na novou verzi s datem,
zvedne se číslo na všech čtyřech místech, změny se pushnou a po zeleném CI
se vytvoří tag `vX.Y.Z`, ze kterého workflow `release` sestaví a zveřejní
vydání.

## [Nevydáno]

## [0.14.2] — 2026-12-30

### Opraveno

- **Limity Claude při práci v T3 Code.** Widget po čtvrt hodině ukazoval
  „poslední známá“ a „Claude od té doby běžel mimo terminál i T3 Code“, i když
  Claude celou dobu pracoval právě v T3 Code. T3 Code totiž hlásí limity jen
  tehdy, když se číslo změní. Práce v T3 Code teď číslo nezpochybní. Hláška
  zůstává, když Claude pracoval jinde, třeba v Claude Desktopu. Kdyby T3 Code
  limity přestal hlásit úplně, widget na to po pěti hodinách práce upozorní.
- **Cena nových modelů Claude.** Skylimit neznal cenu modelů Opus 5.6,
  Sonnet 5.6 a Fable 5.2, takže jejich práce v částce chyběla a u Claude
  stálo „částečně“. Ceny jsou z oficiálního ceníku Anthropicu a započítají se
  i zpětně, částka se proto po aktualizaci může zvýšit.

## [0.14.1] — 2026-12-30

### Opraveno

- **Widget zbytečně nezatěžuje počítač.** Sunnie a Dropie se překreslovali
  při každém obnovení monitoru, na 240Hz monitoru 240× za sekundu. Správce
  úloh kvůli tomu u Skylimitu ukazoval trvalý přenos kolem 10 MB/s, i když
  aplikace nic nestahovala ani nezapisovala na disk. Teď se hýbou
  30× za sekundu na každém monitoru a stejně rychle jako dřív.

## [0.14.0] — 2026-11-01

### Přidáno

- **Nálady podle limitu 5h, nebo týdne.** V **Nastavení › Widget › Nálady
  podle limitu** zvolíš, ke kterému limitu se vztahují stavy Sunnie
  a Dropieho (pot, panika, dřímání, zmatek) a barva ikony v oznamovací
  oblasti: **5h**, **Týdenní**, nebo **Vyšší z obou**. Výchozí je Vyšší
  z obou, tedy jako dosud. S volbou 5h se třeba Sunnie nepotí celý týden jen
  proto, že je týdenní limit vysoko.

## [0.13.0] — 2026-10-31

### Přidáno

- **Widget ustoupí aplikaci přes celou obrazovku.** Když na monitoru
  s widgetem běží video na celou obrazovku (třeba YouTube), hra nebo
  prezentace, widget se schová a po skončení se zase ukáže. Klávesnici té
  aplikaci nevezme. Aplikace přes celou obrazovku na jiném monitoru
  widget nechá být, maximalizované okno se nepočítá. Vypnout jde v
  **Nastavení › Widget › Schovat při aplikaci přes celou obrazovku**
  (výchozí zapnuto). Platí pro Windows. Na macOSu má taková aplikace
  vlastní plochu, kde widget není.

## [0.12.0] — 2026-10-31

### Přidáno

- **Za jaké období ukazuje widget cenu.** V **Nastavení › Widget › Cena ve
  widgetu za** vybereš tento měsíc (výchozí), posledních 24 hodin, 7, 30
  nebo 90 dní, nebo celou historii. Násobek paušálu se přepočte na délku
  období, takže i za týden ukazuje, jak rychle paušál vytěžuješ. Codex
  hlásí jen celé dny, a proto v pohledu na 24 hodin chybí.
- **Cena ve widgetu včetně úspory z cache.** Místo ceny v cenách API může
  widget ukázat cenu s přičtenou úsporou z cache, tedy kolik by stejná
  práce stála v cenách API bez ní.

### Změněno

- **Okno aplikace se přizpůsobí šířce.** Na velké obrazovce využije celou
  šířku: grafy se roztáhnou do šířky a nezvětšují se do výšky, rozpady
  vyplní řádek a Nastavení i nálady ve Stavech se rozloží do dvou
  sloupců. Na úzkém okně se karty dál skládají pod sebe.

## [0.11.0] — 2026-10-31

### Přidáno

- **Záložka Historie** v okně aplikace. Ukáže spotřebu za posledních
  24 hodin, 7, 30 nebo 90 dní nebo za celou historii, v cenách API nebo
  v tokenech, pro Claude a Codex dohromady nebo každý zvlášť:
  - graf po hodinách nebo po dnech s tabulkou,
  - součty: zpracované tokeny, z cache, bez cache, zápis do cache, výstup
    a kolik ušetřila cache,
  - cenu podle typu tokenů (vstup, čtení z cache, zápis do cache, výstup),
  - rozpad podle modelu, dne, zdroje a projektu s cenou, podílem a tokeny.
- **Starší historie z T3 Code.** Claude Code své záznamy po 30 dnech maže,
  takže Skylimit dosud viděl jen poslední měsíc. T3 Code si čísla zpráv
  pamatuje déle a Skylimit z jeho mezipaměti doplní, co už Claude Code
  smazal. Nejdřív ověří, že čísla sedí se zprávami, které zná sám, a nic
  nezapočítá dvakrát. Obnovené zprávy mají v rozpadu zdroj **Obnoveno
  z T3 Code**. Výstupní tokeny v nich můžou být o něco nižší, protože T3
  si u zprávy pamatuje první, ještě neúplný údaj.

### Změněno

- Osy grafů končí na kulatých částkách, prostřední čára už nevychází na
  zaokrouhlenou hodnotu (například 12,5 € jako „13 €“).

### Zabezpečení

- Ze složky T3 Code se čtou jen soubory `usage-scan-cache*.json`, a z nich
  jen čísla zpráv (čas, model, tokeny, identifikátor zprávy) a název složky
  projektu. Text konverzací v nich není.

## [0.10.1] — 2026-10-29

### Změněno

- Limit Fable ve widgetu vypadá stejně jako ostatní limity: řádek
  **Claude · Fable** s odpočtem do resetu a plným pruhem.

## [0.10.0] — 2026-10-29

### Přidáno

- **Týdenní limit Fable.** Pokud má tvůj účet na Fable vlastní týdenní
  limit, ukáže ho widget menším řádkem **Fable** hned pod týdnem Claude.
  Zastaralý se ukáže jen po práci s Fable, ne s jinými modely, a na náladu
  postaviček ani barvu ikony nemá vliv.
- **Nastavení › Účty.** S jakým účtem Claude a Codexu je Skylimit spojený:
  e-mail, tarif, organizace nebo workspace, role, předplatné, extra využití,
  zbývající resety limitu, kredity a verze Codex CLI.
- Limity Claude i bez připojeného stavového řádku a bez T3 Code: Skylimit
  čte limity, které si Claude Code sám načítá a ukládá do `~/.claude.json`
  (zhruba každých 10 minut, dokud běží).

### Změněno

- **Nový vzhled nastavení.** Jeden sloupec přehledných skupin, všechna pole,
  rozbalovací seznamy a tlačítka mají na Windows, macOS i Linuxu stejnou
  výšku, místo zaškrtávátek jsou přepínače. Lišta **Uložit** se ukáže až
  s neuloženou změnou.
- Paušál už nemá zaškrtávátko „nezadáno“: prázdné pole znamená bez paušálu.
- „Nepočítat do skóre“ je teď **Co se počítá do skóre** s přepínačem
  u každého zdroje.

### Zabezpečení

- Z `~/.claude.json` se čtou jen klíče `oauthAccount` (účet) a
  `cachedUsageUtilization` (procenta limitů), zbytek souboru se přeskočí.
  Účty se ukazují jen v **Nastavení › Účty**, do widgetu ani do zpětné vazby
  se nedostanou.

## [0.9.0] — 2026-10-29

### Přidáno

- **Spouštění po přihlášení.** V **Nastavení › Widget** přibyla volba
  **Spouštět po přihlášení do počítače**. Když ji zaškrtneš, Skylimit se
  spustí sám, jakmile se přihlásíš do Windows, macOS nebo Linuxu, a widget
  naskočí na své místo. Projeví se hned, výchozí stav je vypnuto.
- Vypnout jde i přímo v systému. Vypnutí ve Správci úloh › Aplikace po
  spuštění nebo v seznamu aplikací po spuštění v GNOME či KDE Skylimit pozná
  a ukáže volbu jako vypnutou.

### Zabezpečení

- Spouštění po přihlášení zapisuje jen po zaškrtnutí a jen jeden vlastní
  záznam s cestou ke Skylimitu: na Windows hodnotu `Skylimit` v klíči `Run`
  uživatele (odinstalátor ji smaže), na macOS
  `~/Library/LaunchAgents/cz.myspulin.skylimit.plist`, na Linuxu
  `~/.config/autostart/cz.myspulin.skylimit.desktop`.

## [0.8.0] — 2026-10-29

### Přidáno

- **Snímek obrazovky do zpětné vazby rovnou ze schránky.** V okně
  **Zpětná vazba** stačí ⌘V nebo Ctrl+V. Obrázek se přiloží s náhledem a jde
  odebrat. Snímek větší než 2 MB, typicky z Retina displeje, se zmenší na
  JPEG, místo aby ho aplikace odmítla.

### Opraveno

- **Codex na macOS a Linuxu, když Skylimit neběží z terminálu.** Po
  aktualizaci, po přihlášení nebo po spuštění z Docku dostane aplikace jen
  základní `PATH` a Codex CLI z npm (Node přes nvm, Volta, Homebrew) se
  nenašel: widget hlásil „Codex CLI nenalezen“. Skylimit si teď cestu jednou
  zjistí z tvého shellu stejně jako terminál a doplní běžná umístění.
- **Widget s poznámkou pod limity.** Když pod limity přibyla poznámka (třeba
  „Codex CLI nenalezen“), obsah se nevešel do okna a panel se posunul, takže
  nahoře chybělo odsazení. Scéna s postavičkami se teď zmenší a panel se už
  posunout nedá. Vejdou se i dvě poznámky naráz.

## [0.7.0] — 2026-10-29

### Přidáno

- **Limity Claude z Claude Code v terminálu** (iTerm2, Terminál, Windows
  Terminal, terminál v editoru). V **Nastavení › Claude Code v terminálu**
  stačí kliknout na **Připojit**: Skylimit se stane stavovým řádkem Claude
  Code a po každé odpovědi si vezme procenta 5h a týdenního limitu. Funguje
  vedle T3 Code, platí novější číslo.
- **Vlastní stavový řádek zůstane.** Kdo ho v Claude Code už má, o nic
  nepřijde: Skylimit ho spustí se stejným vstupem a ukáže jeho výstup.
  **Odpojit** vrátí původní nastavení.
- **Příkaz `skylimit statusline`**, který Claude Code spouští. Bez vlastního
  stavového řádku ukáže v terminálu `☀ Claude 5h 24 % · týden 41 %`.

### Změněno

- **Bez zdroje limitů Claude** radí widget „připoj Claude Code v Nastavení“
  místo „limity Claude jen přes T3 Code“. Záložka Stavy popisuje oba zdroje.
- **Limity Claude se kontrolují každých 5 s** místo 10 s.
- **Složka Claude Code se řídí proměnnou `CLAUDE_CONFIG_DIR`**, když je
  nastavená, pro záznamy ke skóre i pro `settings.json`.

### Zabezpečení

- Do `~/.claude/settings.json` Skylimit zapisuje jen po kliknutí na
  **Připojit** nebo **Odpojit**, jen klíč `statusLine` a s kopií předchozí
  verze ve své složce s daty. Ze vstupu stavového řádku si nechá jen čísla
  limitů; pracovní složku, model ani cestu k přepisu neukládá.

## [0.6.0] — 2026-10-28

### Přidáno

- **Automatické aktualizace.** Skylimit se po spuštění a pak každých
  6 hodin podívá na GitHub, jestli nevyšla nová verze. Když ano, ukáže tečku
  na ozubeném kolečku ve widgetu a v okně aplikace pruh s tlačítkem
  **Aktualizovat a restartovat** a s tím, co je nového. Bez kliknutí se nic
  neinstaluje. Na Linuxu se aktualizuje AppImage.
- **Aktualizace v Nastavení › O aplikaci:** ruční kontrola, stav poslední
  kontroly a přepínač „Hledat novou verzi automaticky“. Proměnná
  `SKYLIMIT_AUTO_UPDATE=0` automatickou kontrolu vypne bez ohledu na nastavení.
- **Číslo verze v patičce widgetu**, vedle údaje o poslední aktualizaci dat.
- **Předběžné verze.** Tag s pomlčkou (například `v0.7.0-rc.1`) vyjde na
  GitHubu jako pre-release a updater ho nenabídne.

### Změněno

- **Okno zpětné vazby mluví lidsky.** Místo technických podrobností o tom,
  kam zpráva putuje, je nahoře krátká věta. Verze a systém se ke zprávě
  přidávají dál, jen se o nich v okně nemluví.
- **CHANGELOG podle Keep a Changelog a SemVer 2.0.0-rc.2**, se zásadami
  verzování a celou historií od verze 0.1.0.

### Zabezpečení

- **Podepsané aktualizace.** Balíčky ve vydání jsou podepsané klíčem, jehož
  veřejná část je zabudovaná v aplikaci. Aktualizace s neplatným podpisem se
  odmítne a nenainstaluje.

## [0.5.0] — 2026-10-28

### Přidáno

- **Zpětná vazba z widgetu.** Bublina vedle obnovení a nastavení otevře okno
  aplikace rovnou s formulářem.
- **O aplikaci** v Nastavení: verze, copyright a tlačítko pro zpětnou vazbu.
  Copyright a číslo verze jsou i v patičce okna aplikace.

### Změněno

- **Všude jen Skylimit.** Program se jmenuje `skylimit.exe` (dřív
  `ai-usage.exe`), identifikátor aplikace `cz.myspulin.skylimit` (dřív
  `cz.myspulin.aiusage`) a data leží ve složce `skylimit-data` (dřív
  `ai-usage-data`). Historie a nastavení se při prvním spuštění přesunou
  samy, nic se nekopíruje ani nemaže.
- **Instalátor uklidí po staré verzi:** ukončí běžící `ai-usage.exe`, smaže
  ho a odstraní mezipaměť okna pod starým identifikátorem.
- **Tlačítko Zpětná vazba** v okně aplikace má ikonu a vypadá jako záložky
  vedle něj.

## [0.4.0] — 2026-10-28

První veřejná verze, s repozitářem
[myspulin24/skylimit](https://github.com/myspulin24/skylimit).

### Přidáno

- **Windows, macOS i Linux.** Instalátor pro Windows, univerzální DMG pro Mac
  (Apple Silicon i Intel) a AppImage a balíček `.deb` pro Linux.
- **Codex na macOS a Linuxu** se spouští přes přihlašovací shell, takže se
  najde, i když je nainstalovaný přes Homebrew, npm nebo nvm.
- **Pozice oken na macOS a Linuxu.** Widget i okno aplikace si pamatují, kde
  stály, a okno mimo všechny monitory se vrátí na obrazovku.
- **Zpětná vazba přímo z aplikace.** Tlačítko **Zpětná vazba** v hlavičce
  okna a „Poslat zpětnou vazbu…“ v menu ikony otevřou formulář: chyba,
  změna, nebo vylepšení, zpráva, nepovinné jméno a e-mail a příloha do 2 MB.
  Zpráva skončí v soukromém repozitáři autora.
- **Dokumentace a vydávání:** README, SECURITY.md, licence MIT, CHANGELOG,
  CI na třech systémech a automatické vydání z tagu.

### Změněno

- **Ukázková data** v prohlížečovém režimu a na snímcích používají smyšlené
  projekty.

### Zabezpečení

- **Zpětná vazba bez tajemství v aplikaci.** Zprávu přijímá Worker na
  Cloudflare, který jediný drží přístup ke GitHubu. Adresa je v aplikaci pevná
  (jen `https://`, nebo `http://` na tento počítač), Worker přijme jen přesný
  tvar zprávy, omezí počet odeslání a zmínky `@někdo` z textu zneškodní.
- **Soukromé hlášení zranitelností** v repozitáři. Postup popisuje SECURITY.md.

## [0.3.0] — 2026-10-28

Neveřejná verze, jen místní sestavení.

### Přidáno

- **Tlačítko Obnovit** ve widgetu vedle ozubeného kolečka. Hned přečte limity
  i spotřebu Codexu, záznamy Claude a logy T3 Code, místo aby čekalo na další
  pravidelné čtení.
- **Velký náhled nálad.** V záložce **Stavy** stačí najet myší na obrázek
  nálady (nebo na něj přejít klávesnicí či klepnout) a ukáže se velký
  animovaný náhled obou postaviček.

### Změněno

- **Nové jméno: Skylimit.** Postavičky se jmenují **Sunnie** (Claude)
  a **Dropie** (Codex). Název je v titulcích oken, v hlavičce, v ikoně
  v oznamovací oblasti i v instalátoru.

## [0.2.0] — 2026-10-28

Neveřejná verze, jen místní sestavení.

### Přidáno

- **Limity Claude (5h a týden).** Skylimit je čte z logů T3 Code, kam Claude
  Agent SDK zapisuje události limitů. Když se s Claude pracuje jinde
  (terminál, Claude Desktop), dostane číslo vlnovku jako „poslední známé“; po
  resetu okna bez práce ukáže 0 %. Limity Claude ovlivňují i náladu Sunnie
  a barvu ikony v oznamovací oblasti.
- **Záložka Stavy.** Všech osm nálad s vysvětlením, kdy která nastane, stavy
  řádků limitů, odkud se čísla berou, značky u skóre a barvy ikony. Najetí
  myší na postavičky ve widgetu ukáže, co právě dělají.
- **Průhlednost widgetu** v nastavení (0–90 %). Průhledné je jen pozadí,
  text a postavičky zůstanou čitelné; projeví se hned.

### Opraveno

- **Okno aplikace se přizpůsobí šířce.** Dlouhé názvy projektů se zkrátí
  a částky zůstanou v kartě, rozpady ukazují osm řádků a zbytek po rozbalení,
  karty se řadí do tří, dvou nebo jednoho sloupce a nastavení je na širokém
  okně ve dvou sloupcích.

## [0.1.0] — 2026-10-28

Neveřejná verze, jen místní sestavení. Pracovní název „AI Usage“.

### Přidáno

- **Plovoucí widget**, průhledný, vždy navrchu, mimo hlavní panel i Alt+Tab.
  Dá se přetáhnout za scénu s postavičkami a pamatuje si pozici.
- **Dvě animované postavičky** pro Claude a Codex s osmi náladami (klid,
  soustředění, oslava, pot, panika, dřímání, zmatek, spánek) podle limitů
  a aktivity.
- **Limity Codexu 5h a týden** z oficiálního `codex app-server`: procenta,
  odpočet do resetu, barva podle zaplnění, „poslední známá“ hodnota, když
  Codex neodpovídá.
- **Skóre měsíce v cenách API.** Claude ze záznamů Claude Code
  (`~/.claude/projects`) podle ceníku API včetně cache, dlouhého kontextu
  a vyhledávání na webu; Codex jako odhad z denních součtů tokenů. Částky
  v EUR nebo CZK podle kurzu ČNB.
- **Násobek paušálu** („vytěženo 4,6×“) z ceny předplatného v nastavení
  a **milníky s oslavou**: 1×, 2×, 3×, 5× a 10× paušálu, denní rekord, série
  7, 14 a 30 dní.
- **Okno aplikace:** skóre a násobek po poskytovatelích, denní graf, série
  dnů a rozpad podle zdroje (terminál, T3 Code, Claude Desktop, Codex),
  modelu a projektu.
- **Nastavení:** paušál, měna, započítání odhadu Codexu, zdroje, které se do
  skóre nepočítají, průchod kliknutí a smazání historie.
- **Ikona v oznamovací oblasti** s barvou podle nejvyššího limitu a menu
  (widget, průchod kliknutí, aplikace, pauza, konec).
- **Historie v SQLite** mimo instalaci, takže ji odinstalace nesmaže.
- **Hlídání formátu záznamů Claude Code:** když se formát změní, skóre se
  označí otazníkem místo tichých chybných čísel.
- **Instalátor pro Windows** v češtině, bez práv správce.

### Zabezpečení

- **Žádné přihlašovací údaje.** Skylimit nikdy nečte přihlašovací token Claude
  ani Codexu a nevolá API Anthropicu. Diagnostický log obsahuje jen metadata,
  nikdy text konverzací.

[Nevydáno]: https://github.com/myspulin24/skylimit/compare/v0.14.2...HEAD
[0.14.2]: https://github.com/myspulin24/skylimit/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/myspulin24/skylimit/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/myspulin24/skylimit/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/myspulin24/skylimit/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/myspulin24/skylimit/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/myspulin24/skylimit/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/myspulin24/skylimit/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/myspulin24/skylimit/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/myspulin24/skylimit/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/myspulin24/skylimit/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/myspulin24/skylimit/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/myspulin24/skylimit/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/myspulin24/skylimit/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/myspulin24/skylimit/releases/tag/v0.4.0
