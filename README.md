<img src="assets/logo/logo.svg" alt="" width="120" align="right">

# compass-search

[English](README.en.md)

Dosyalarda paralel arama yapar (küçük ripgrep). Düzenli ifade veya düz metin arar, `.gitignore` kurallarına uyar, sonuçları `dosya:satır:metin` biçiminde yazar. İsterseniz yazdıkça arayan bir ekranı da vardır. Program hiçbir dosyayı değiştirmez.

## Kurulum

**macOS ve Linux**, [Homebrew](https://brew.sh) ile. Mac paketi Apple Silicon ve Intel işlemcide çalışır:

```sh
brew install 0furkancolak/tap/compass-search
```

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install compass-search
```

Kurulum dosyaları [son sürümün sayfasında](https://github.com/0furkancolak/compass-search/releases/latest): Windows için `-setup.exe`, Debian ve Ubuntu için `.deb`. Windows dosyası imzasız olduğu için ilk açılışta uyarı çıkar.

**Paketten:** [Releases](https://github.com/0furkancolak/compass-search/releases) sayfasından sisteminize uygun arşivi indirip açabilir, programı `PATH` içindeki bir dizine koyabilirsiniz:

```sh
tar -xzf compass-search-*-x86_64-unknown-linux-gnu.tar.gz    # macOS'ta: unzip compass-search-*.zip
sudo install compass-search-*/compass-search /usr/local/bin/
```

macOS'ta `/usr/local/bin` dizini yoksa önce `sudo mkdir -p /usr/local/bin` ile oluşturabilirsiniz. Mac paketi imzalı ve Apple onaylıdır. Windows paketi imzasızdır, elle indirilirse Windows ilk açılışta uyarır.

**Kaynaktan:** Rust 1.88 veya üstü gerekir:

```sh
git clone https://github.com/0furkancolak/compass-search
cd compass-search
cargo install --locked --path .
```

## Kullanım

```console
$ compass-search -C1 'fn walkers\(' src
src/walk.rs-63-/// One walker applies the same settings to all of its paths, so different settings need separate ones.
src/walk.rs:64:pub fn walkers(args: &Args, roots: &[PathBuf]) -> Result<Vec<Walker>, Box<dyn Error>> {
src/walk.rs-65-    let mut groups: Vec<(Settings, Vec<&Path>)> = Vec::new();
```

Sık kullanılan örnekler:

```sh
compass-search 'fn \w+_file' src        # düzenli ifade, yalnızca src altında
compass-search -F 'a.b(c)'              # düz metin
compass-search -i todo                  # büyük/küçük harf ayrımı yok
compass-search -t rust -g '!tests/**' x # yalnızca Rust dosyaları, tests hariç
compass-search -c unwrap                # dosya başına eşleşen satır sayısı
compass-search -l unwrap                # yalnızca dosya adları
compass-search -- --force               # tire ile başlayan ifade
compass-search -w -e kfree -e kmalloc   # iki ifadeden biri, tam sözcük olarak
compass-search -o 'https?://\S+' docs   # yalnızca eşleşen kısımlar
compass-search -v '^#' ayarlar.conf     # eşleşmeyen satırlar
compass-search -U 'unsafe \{\n\s*let'   # satır sonunu aşan eşleşme
ps aux | compass-search firefox -       # borudan gelen metin
compass-search --sort path -m1 TODO     # sabit sıra, dosya başına bir satır
compass-search --interactive            # yazdıkça arayan ekran
compass-search --heading-context todo   # eşleşmeyi içeren işlev ve başlık satırlarıyla
compass-search -r '$2.$1' '(\w+)_(\w+)' # eşleşmeyi çıktıda başka metinle gösterir
compass-search --files --changed-within 2d # son iki günde değişen dosyaların adları
compass-search -z hata /var/log         # gzip ve zstd dosyalarının içinde de
tail -f sunucu.log | compass-search hata - # satırlar geldikçe
```

**Ne aranacak**

| Seçenek | Anlamı |
|:--|:--|
| `-e İFADE`, `--regexp` | Aranacak ifade, tekrarlanabilir. Kullanıldığında bütün düz argümanlar yol sayılır |
| `-f DOSYA`, `--file` | İfadeleri dosyadan okur, her satır bir ifadedir. `-` standart girdidir |
| `-F`, `--fixed-strings` | İfadeyi düz metin sayar |
| `-i`, `--ignore-case` | Büyük/küçük harfi ayırmaz |
| `-S`, `--smart-case` | İfadede büyük harf yoksa `-i` gibi davranır |
| `-s`, `--case-sensitive` | Büyük/küçük harfi ayırır (varsayılan) |
| `-w`, `--word-regexp` | Yalnızca tam sözcükler |
| `-v`, `--invert-match` | Eşleşmeyen satırları seçer |
| `-U`, `--multiline` | Eşleşme birden çok satıra yayılabilir |
| `-m N`, `--max-count` | Dosya başına en çok N satır seçer |

**Nerede aranacak**

| Seçenek | Anlamı |
|:--|:--|
| `-t TÜR`, `--type` | Dosya türü (`rust`, `py`, `js`...), tekrarlanabilir. Adlar ripgrep'inkilerle aynıdır |
| `-T TÜR`, `--type-not` | Bu türdeki dosyaları atlar |
| `--type-add AD:GLOB` | Yeni tür tanımlar veya olanı genişletir, örneğin `'web:*.{html,css}'` |
| `--type-list` | Geçerli türleri ve desenlerini listeler |
| `-g GLOB`, `--glob` | Dosya deseni, `!` ile başlarsa hariç tutar, tekrarlanabilir. Bulunulan dizine göredir |
| `--max-depth N` | En çok N dizin derine iner |
| `--max-filesize BOYUT` | Daha büyük dosyaları atlar (`500K`, `10M`). Adını yazdığınız dosyaya uygulanmaz |
| `--changed-within SÜRE`, `--changed-before SÜRE` | Son değişiklik zamanına göre süzer (`30m`, `2h`, `3d`, `1w`) |
| `-z`, `--search-zip` | gzip ve Zstandard ile sıkıştırılmış dosyaların içinde de arar |
| `--no-ignore`, `--hidden` | Yok sayılan veya gizli dosyaları da arar |

**Ne yazılacak**

| Seçenek | Anlamı |
|:--|:--|
| `-A N`, `-B N`, `-C N` | Eşleşmeden sonra, önce veya iki yanda N satır gösterir |
| `--heading-context` | Eşleşmeyi içeren işlev, sınıf veya başlık satırlarını `dosya=satır=metin` olarak ekler |
| `-o`, `--only-matching` | Yalnızca eşleşen kısımları, her birini ayrı satıra yazar |
| `-r METİN`, `--replace` | Eşleşmenin yerinde bu metni gösterir. `$1` ve `${ad}` yakalanan gruplardır. Dosya değişmez |
| `-n`, `--line-number` | Satır numarasını yazar (varsayılan) |
| `-N`, `--no-line-number` | Satır numarasını yazmaz. İkisi birlikte verilirse sonuncusu geçerlidir, `--json` numarayı hep içerir |
| `--column` | İlk eşleşmenin sütununu da yazar (1'den başlar, bayt sayar) |
| `--vimgrep` | Her eşleşme için `dosya:satır:sütun:metin` yazar, düzenleyiciler içindir |
| `-c`, `--count` | Eşleşen satır sayısını yazar, eşleşmesi olmayan dosyayı yazmaz |
| `-l`, `--files-with-matches` | Yalnızca eşleşen dosyaların adını yazar |
| `--files-without-match` | Yalnızca eşleşmesi olmayan dosyaların adını yazar |
| `--files` | Arama yapmaz, aranacak dosyaları listeler |
| `--json` | Her satıra bir JSON iletisi yazar (`rg --json` biçimi) |
| `--stats` | Sonda toplamları yazar: eşleşme, satır, dosya, bayt, süre |
| `--sort ANAHTAR`, `--sortr ANAHTAR` | `path` veya `modified` sırası, `--sortr` tersidir. Tek iş parçacığıyla arar |
| `--hyperlink` | Renk açıkken dosya adlarını terminalde tıklanabilir yapar |
| `--max-columns N` | Uzun satırı ilk eşleşmenin çevresinde yaklaşık N bayta kısaltır, `0` kısaltmaz |
| `--color auto\|always\|never` | Renk; `auto` yalnızca terminalde açar, `NO_COLOR` değişkenine uyar |

**Diğer**

| Seçenek | Anlamı |
|:--|:--|
| `--interactive` | Yazdıkça arayan ekranı açar |
| `--no-config` | Ayar dosyasını okumaz |
| `--completions KABUK` | Kabuk tamamlama betiğini yazar (`bash`, `zsh`, `fish`, `elvish`, `powershell`) |
| `-j N`, `--threads` | İş parçacığı sayısı |

Çıkış kodları `grep` ile aynıdır: `0` eşleşme var, `1` eşleşme yok, `2` hata oluştu (bir dosya okunamazsa kalanlar yine aranır, kod `2` olur).

### Canlı arama ekranı

`compass-search --interactive [İFADE] [YOL...]` yazdıkça arar. Solda sonuçlar, sağda (dar pencerede altta) dosyanın o kısmı görünür.

| Tuş | İşi |
|:--|:--|
| `↑` `↓`, `Ctrl-P` `Ctrl-N`, `PgUp` `PgDn` | Sonuç seçer |
| `Enter` | Satırı `$VISUAL`, yoksa `$EDITOR`, o da yoksa `vi` ile açar. Kapatınca ekrana dönersiniz |
| `←` `→` `Home` `End`, `Ctrl-W`, `Ctrl-U` | İfadede gezinir, sözcük veya baştan imlece kadar siler |
| `Ctrl-R` | Yeniden arar |
| `Esc`, `Ctrl-C` | Çıkar |

`-i`, `-S`, `-F`, `-t`, `-g`, `-z` gibi arama ve seçim seçenekleri burada da geçerlidir. VS Code türevleri, Helix, Sublime Text ve Zed'e satır kendi yazımlarıyla, diğer düzenleyicilere `+SATIR dosya` olarak verilir.

### Ayar dosyası

Her aramada istediğiniz seçenekleri `~/.config/compass-search/config` dosyasına yazabilirsiniz (`XDG_CONFIG_HOME` tanımlıysa onun altına; `COMPASS_SEARCH_CONFIG` başka bir dosya gösterebilir). Her satır bir seçenektir, `#` ile başlayan satır açıklamadır:

```
# Değer aynı satırda, = ile yazılır
--smart-case
--glob=!*.min.js
```

Komut satırı ayar dosyasından üstündür. `--no-config` dosyayı yok sayar; betiklerde kullanmanız yerinde olur. Aranan dizindeki bir ayar dosyası bilerek okunmaz: indirilen bir proje, kendi dosyalarını aramanızdan gizleyebilirdi.

### Kabuk tamamlama

```sh
compass-search --completions zsh > ~/.zfunc/_compass-search   # fpath içindeki bir dizin
compass-search --completions bash > ~/.local/share/bash-completion/completions/compass-search
```

### Standart girdi

Yol olarak `-` verirseniz standart girdi aranır ve sonuçta `<stdin>` adıyla görünür. Tek kaynak buysa sonuçlar satırlar geldikçe yazılır, `-m N` ve `-l` yeterli eşleşmede girdinin bitmesini beklemeden çıkar. Hiç yol vermezseniz `rg` gibi davranır: standart girdi bir boru, yuva (socket) veya dosyaysa o, değilse bulunulan dizin aranır.

Bu kural döngülerde ve bazı otomasyon ortamlarında yanıltıcı olabilir: `while read` döngüsünün listesini program okuyup bitirir, açık kalan bir boru veya yuva ise programı bekletir. Bu yüzden yol verilmeden standart girdi aranacaksa önce stderr'e bir not yazılır. Betiklerde yolu açıkça yazmanız yeterlidir:

```sh
while read -r ad; do compass-search "$ad" .; done < liste.txt
```

## Nasıl çalışır

1. **Gezinme** (`walk.rs`): `ignore` kütüphanesi dizinleri birden çok iş parçacığıyla gezer; `.gitignore`, `.ignore`, tür ve desen kurallarını uygular.
2. **Okuma** (`source.rs`): Dosyanın önce ilk 8 KiB'ı okunur. NUL baytı içeren dosya ikili sayılır ve atlanır. BOM ile başlayan UTF-16 metin UTF-8'e çevrilir, `-z` verildiyse sıkıştırılmış veri ilk baytlarından tanınıp açılır. Standart girdi ise tam satırlardan oluşan parçalar hâlinde aranır (`stream.rs`).
3. **İfade** (`pattern.rs`): Hız için dosya satır satır değil, tek parça aranır. Bunun doğru olması için ifade, satır sonunu hiç tüketemeyecek biçimde yeniden yazılır: `[^a]` satır sonunu kapsamaz, `\A` satır başı demektir. `-U` verildiğinde bu adım atlanır.
4. **Satırlar** (`matches.rs`, `lines.rs`, `context.rs`, `headings.rs`): Seçilen satırlar numaralanır, bağlam ve başlık satırları eklenir, çakışan gruplar birleştirilir.
5. **Biçim** (`render.rs`, `json.rs`): Satırlar metin veya JSON olarak yazılır.
6. **Çıktı** (`output.rs`): Her dosyanın çıktısı önce bellekte hazırlanır, sonra kilit altında tek seferde yazılır. Dosyalar bu yüzden birbirine karışmaz. Boru kapanırsa (`| head`) arama sessizce biter.
7. **Canlı ekran** (`interactive/`): Aynı gezinme ve eşleştirmeyi arka planda çalıştırır. Yazmaya ara verince arama başlar, ifade değişince eskisi bırakılır.

Geçersiz UTF-8 baytları aranır ve olduğu gibi yazılır. Terminalde 1000 bayttan uzun satırlar kısaltılır, boruya veya dosyaya her zaman tam satır gider.

## Hız

Ubuntu'nun Linux 6.8 kaynak ağacında (83.558 metin dosyası), 4 çekirdekli bir bulut sanal makinesinde (Intel Xeon 2.10 GHz), dosyalar disk önbelleğindeyken ölçüldü. Karşılaştırılanlar ripgrep 16.0.0 ve GNU grep 3.11. Değerler milisaniye, ortalama ± standart sapma:

| Arama | compass-search | rg | grep | compass-search -j1 | rg -j1 |
|:--|--:|--:|--:|--:|--:|
| Düz metin, `EXPORT_SYMBOL_GPL` | 188 ± 7 | 193 ± 7 | 1143 ± 88 | 631 ± 11 | 618 ± 13 |
| Düzenli ifade, `static\s+int\s+\w+_probe\(` | 229 ± 16 | 221 ± 6 | 1209 ± 30 | 751 ± 4 | 657 ± 32 |
| Harf ayrımsız, `todo\|fixme` | 236 ± 7 | 231 ± 7 | 2787 ± 144 | 781 ± 14 | 718 ± 53 |
| Eşleşme yok | 182 ± 6 | 187 ± 12 | 1185 ± 38 | 599 ± 22 | 596 ± 36 |

Sonuçları okurken bilinmesi gerekenler:

- **Bütün çekirdeklerle `rg` ile fark ölçüm gürültüsü düzeyindedir**, "rg'den hızlı" denemez. Tek iş parçacığında düzenli ifade araması `rg`'den yaklaşık %14 yavaş çıktı. İki program da gezinme ve arama için aynı temel kütüphaneleri kullanır; hızın çoğu oradan gelir.
- `grep` tek iş parçacığı kullanır, bu yüzden adil karşılaştırma `-j1` sütunlarıdır. Ayrıca `.gitignore` bilmediği için 353 dosya fazla arar.
- Soğuk disk, tek dev dosya ve macOS ölçülmedi.

`rg` ve `hyperfine` kuruluysa ölçümü tekrarlayabilirsiniz:

```sh
cargo build --release --locked
scripts/benchmark.sh /kaynak/agaci
```

### Doğruluk karşılaştırması

Çekirdeğin `kernel/` dizininde 78 seçenek birleşimi denendi: 68'i ripgrep 16.0.0, 10'u GNU grep 3.11 ile. 77'sinde sıralanmış çıktı ve çıkış kodu birebir aynı çıktı. Tek fark, aşağıdaki tabloda bilerek `grep` gibi seçilen `-m N -A M` davranışıdır.

İki programın birbirinden ayrıldığı yerlerde seçilen davranış:

| Durum | Davranış |
|:--|:--|
| `-c -o` | `grep` gibi satır sayar (`rg` eşleşme sayar) |
| `-o` ile boş eşleşme | `grep` gibi yazılmaz, ama çıkış kodu `0` olur |
| `-m N -A M` | `grep` gibi: sınırdan sonraki eşleşme bağlam satırı olarak görünür |
| `-o -v` | `rg` gibi satırın tamamı yazılır (`grep` hiçbir şey yazmaz) |
| `-o` ile bağlam | `rg` gibi bağlam satırları da yazılır |
| Birden çok `-e` ile `-r` | `$1`, eşleşen ifadenin kendi ilk grubudur (`rg` bütün ifadelerin gruplarını baştan sona numaralar) |
| `--stats` | `rg` gibi stdout'a yazılır; yazdırılan bayt sayısı ve ayrı arama süresi yoktur |

## Sınırlar

- macOS 27.3, Apple M4 üzerinde testler geçti; arama, okunamayan dosyalar, sembolik bağlar, boru ve yuva girdisi, ayar dosyası ve canlı ekran elle de denendi. Orada seçilen 18 seçenek birleşiminde sıralanmış çıktı ve çıkış kodu ripgrep 15.2.0 ile aynı çıktı. Hız ölçümü macOS'ta yapılmadı. Windows'ta testler GitHub'ın Windows Server 2022 makinesinde koşar, elle kullanılmadı. Orada `dosya` yolları `\` ile yazılır, ayar dosyası `%USERPROFILE%\.config\compass-search\config` yolundadır.
- macOS'ta dosya sistemi büyük/küçük harfi ve Unicode yazılışını (tek parça `Ö` ile `O` + iki nokta) ayırmadan dosya açar, ama `-g` desenleri ve `.gitignore` kuralları adları bayt bayt karşılaştırır; `rg` de varsayılan olarak böyledir. `*.log` kuralı `CASE.LOG` dosyasını, tek parça yazılmış `Ö*` deseni de adı ayrık biçimde kayıtlı bir dosyayı kapsamaz. Git ise macOS'taki varsayılan ayarlarıyla ikisini de yok sayar.
- `--sort path` verilmezse dosyaların sırası her çalıştırmada değişebilir. Bir dosyanın kendi satırları hep sıralıdır.
- `--heading-context` dili bilmez, yalnızca girintiye bakar. Girintisiz metinde (örneğin Markdown) başlık bulamaz, C'de sütun başındaki etiketi başlık sanır. `--json` ile birlikte kullanılamaz.
- `-U`; `-v`, `-o`, `-c`, `-m`, `-r`, `--vimgrep`, `--stats` ve `--json` ile birlikte kullanılamaz. `rg` bu birleşimlerde satır yerine eşleşme sayar, aynı davranış programı belirgin biçimde büyütürdü.
- `-r`, `--json` ile birlikte kullanılamaz. `--stats` de `--json` ve `--files` ile birlikte kullanılamaz.
- `--json` çıktısında `rg`'nin istatistikleri (`stats` alanı ve `summary` iletisi) yok. Satır kısaltma ve renk JSON'a uygulanmaz.
- Standart girdi `-U`, `-z`, `--heading-context`, UTF-16 metin veya başka yollarla birlikte verildiğinde sonuna kadar okunduktan sonra aranır. İkili veri gelirse not yazılır ve arama orada biter.
- Dosyalar belleğe bütün olarak alınır. 512 MiB'tan büyük metin dosyası veya açılınca bu sınırı aşan sıkıştırılmış dosya aranmaz, uyarı yazılır ve çıkış kodu `2` olur.
- UTF-16 yalnızca BOM ile başlıyorsa tanınır, yoksa NUL baytları yüzünden ikili sayılır. İkili dosyalar uyarı vermeden atlanır.
- `$` satır sonunu `\n` sayar. Windows satır sonlu (`\r\n`) dosyalarda `metin$` eşleşmez, `metin\r?$` yazabilirsiniz; `rg` de varsayılan olarak böyledir.
- `-z` yalnızca gzip ve Zstandard tanır; bzip2, xz ve zip açılmaz, tar arşivi tek bir ikili dosya sayılır.
- Değişiklik zamanı ve boyut süzgeçleri dosya sisteminin bildirdiği değerlere güvenir; zamanı okunamayan dosya aranır.
- Canlı ekran en çok 10.000 sonuç gösterir; sınır aşılırsa bunların hangileri olacağı değişebilir. Önizleme 150 satır öncesini ve sonrasını kapsar. `-e`, `-f`, `-U`, `-o`, `-r` ve çıktı biçimi seçenekleriyle birlikte kullanılamaz.
- Canlı ekran Linux'ta `tmux` içinde `vim` ile, macOS'ta sahte terminalde (pty) `vi` ve sahte bir düzenleyiciyle denendi; Terminal.app veya iTerm2 penceresinde denenmedi. Diğer düzenleyicilerin komut satırları yalnızca birim testiyle denetlendi, düzenleyiciler çalıştırılmadı. `$VISUAL` ve `$EDITOR` boşluklardan bölünür, tırnak tanınmaz; yolunda boşluk olan bir düzenleyici (örneğin `Sublime Text.app` içindeki `subl`) için `PATH` içinde boşluksuz bir ad kullanabilirsiniz.
- `--hyperlink` çıktısı baytları üzerinden test edildi, gerçek bir terminalde tıklanarak denenmedi. Tamamlama betiklerinden bash'inki ve macOS'ta zsh'inki çalıştırıldı, diğerleri denenmedi.
- `.gitignore`, Git deposu olmasa da geçerlidir ve üst dizinlerdekiler de okunur; depo içindeki aramada deponun üstündeki kurallar uygulanmaz. Ev dizininizde her şeyi yok sayan bir `.gitignore` varsa depo dışındaki aramalarda `--no-ignore` gerekebilir.
- Sembolik bağlar yalnızca komut satırında adı verilirse izlenir. `--hidden`, `.git` dizinini de arar.
- Satırlar terminale olduğu gibi yazılır; dosyadaki terminal denetim karakterleri `grep` ve `rg`'de olduğu gibi temizlenmez. Canlı ekranda temizlenir.

## Geliştirme

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Birim testleri `src/<modül>/tests.rs` içinde, programı gerçekten çalıştıran testler `tests/end_to_end/` altındadır.

Paket hazırlama ve yayın adımları [docs/YAYIN.md](docs/YAYIN.md) dosyasındadır.

## Lisans

[Apache-2.0](LICENSE). Paketler, [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasında listelenen kütüphaneleri de içerir. Güvenlik sorunlarını nasıl bildireceğiniz [SECURITY.md](SECURITY.md) dosyasındadır. Sürümlerdeki değişiklikler [CHANGELOG.md](CHANGELOG.md) dosyasına yazılır.
