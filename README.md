# compass-search

Dosyalarda paralel arama yapar (küçük ripgrep). Düzenli ifade veya düz metin arar, `.gitignore` kurallarına uyar, sonuçları `dosya:satır:metin` biçiminde yazar.

## Çalıştırma

Rust 1.88 veya üstü yeterlidir. Programı derleyip kurabilirsiniz:

```console
$ cargo install --locked --path .
$ compass-search -C1 'fn walker\(' src
src/walk.rs-94-/// `roots` must not be empty.
src/walk.rs:95:fn walker(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<Walker, Box<dyn Error>> {
src/walk.rs-96-    let mut builder = WalkBuilder::new(roots[0]);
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
```

| Seçenek | Anlamı |
|:--|:--|
| `-F`, `--fixed-strings` | İfadeyi düz metin sayar |
| `-i`, `--ignore-case` | Büyük/küçük harfi ayırmaz |
| `-e İFADE`, `--regexp` | Aranacak ifade, tekrarlanabilir. Kullanıldığında bütün düz argümanlar yol sayılır |
| `-w`, `--word-regexp` | Yalnızca tam sözcükler |
| `-v`, `--invert-match` | Eşleşmeyen satırları seçer |
| `-U`, `--multiline` | Eşleşme birden çok satıra yayılabilir |
| `-m N`, `--max-count` | Dosya başına en çok N satır seçer |
| `-o`, `--only-matching` | Yalnızca eşleşen kısımları, her birini ayrı satıra yazar |
| `-A N`, `-B N`, `-C N` | Eşleşmeden sonra, önce veya iki yanda N satır gösterir |
| `-t TÜR`, `--type` | Dosya türü (`rust`, `py`, `js`...), tekrarlanabilir. Adlar ripgrep'inkilerle aynıdır |
| `--type-list` | Geçerli türleri ve desenlerini listeler |
| `-g GLOB`, `--glob` | Dosya deseni, `!` ile başlarsa hariç tutar, tekrarlanabilir. Bulunulan dizine göredir |
| `-c`, `--count` | Eşleşen satır sayısını yazar, eşleşmesi olmayan dosyayı yazmaz |
| `-l`, `--files-with-matches` | Yalnızca dosya adını yazar |
| `--json` | Her satıra bir JSON iletisi yazar (`rg --json` biçimi) |
| `--sort path` | Dosyaları yol sırasıyla yazar, tek iş parçacığıyla arar |
| `--no-ignore`, `--hidden` | Yok sayılan veya gizli dosyaları da arar |
| `--max-columns N` | Uzun satırı ilk eşleşmenin çevresinde yaklaşık N bayta kısaltır, `0` kısaltmaz |
| `-j N`, `--threads` | İş parçacığı sayısı |
| `--color auto\|always\|never` | Renk; `auto` yalnızca terminalde açar, `NO_COLOR` değişkenine uyar |

Çıkış kodları `grep` ile aynıdır: `0` eşleşme var, `1` eşleşme yok, `2` hata oluştu (bir dosya okunamazsa kalanlar yine aranır, kod `2` olur).

### Standart girdi

Yol olarak `-` verirseniz standart girdi aranır ve sonuçta `<stdin>` adıyla görünür. Hiç yol vermezseniz `rg` gibi davranır: standart girdi bir boru, yuva (socket) veya dosyaysa o, değilse bulunulan dizin aranır.

Bu kural döngülerde ve bazı otomasyon ortamlarında yanıltıcı olabilir: `while read` döngüsünün listesini program okuyup bitirir, açık kalan bir boru ise programı bekletir. Bu yüzden yol verilmeden standart girdi aranacaksa önce stderr'e bir not yazılır. Betiklerde yolu açıkça yazmanız yeterlidir:

```sh
while read -r ad; do compass-search "$ad" .; done < liste.txt
```

## Nasıl çalışır

1. **Gezinme** (`walk.rs`): `ignore` kütüphanesi dizinleri birden çok iş parçacığıyla gezer; `.gitignore`, `.ignore`, tür ve desen kurallarını uygular.
2. **Okuma** (`source.rs`): Dosyanın önce ilk 8 KiB'ı okunur. NUL baytı içeren dosya ikili sayılır ve atlanır.
3. **İfade** (`pattern.rs`): Hız için dosya satır satır değil, tek parça aranır. Bunun doğru olması için ifade, satır sonunu hiç tüketemeyecek biçimde yeniden yazılır: `[^a]` satır sonunu kapsamaz, `\A` satır başı demektir. `-U` verildiğinde bu adım atlanır.
4. **Satırlar** (`matches.rs`, `lines.rs`, `context.rs`): Seçilen satırlar numaralanır, bağlam satırları eklenir, çakışan gruplar birleştirilir.
5. **Biçim** (`render.rs`, `json.rs`): Satırlar metin veya JSON olarak yazılır.
6. **Çıktı** (`output.rs`): Her dosyanın çıktısı önce bellekte hazırlanır, sonra kilit altında tek seferde yazılır. Dosyalar bu yüzden birbirine karışmaz. Boru kapanırsa (`| head`) arama sessizce biter.

Geçersiz UTF-8 baytları aranır ve olduğu gibi yazılır. Terminalde 1000 bayttan uzun satırlar kısaltılır, boruya veya dosyaya her zaman tam satır gider.

## Hız

Ubuntu'nun Linux 6.8 kaynak ağacında (83.558 metin dosyası), 4 çekirdekli bir bulut sanal makinesinde (Intel Xeon 2.10 GHz), dosyalar disk önbelleğindeyken ölçüldü. Karşılaştırılanlar ripgrep 16.0.0 ve GNU grep 3.11. Değerler milisaniye, ortalama ± standart sapma:

| Arama | compass-search | rg | grep | compass-search -j1 | rg -j1 |
|:--|--:|--:|--:|--:|--:|
| Düz metin, `EXPORT_SYMBOL_GPL` | 217 ± 19 | 210 ± 9 | 1240 ± 82 | 668 ± 55 | 680 ± 103 |
| Düzenli ifade, `static\s+int\s+\w+_probe\(` | 227 ± 18 | 229 ± 11 | 1282 ± 107 | 818 ± 69 | 709 ± 45 |
| Harf ayrımsız, `todo\|fixme` | 252 ± 13 | 251 ± 11 | 2869 ± 77 | 785 ± 61 | 774 ± 138 |
| Eşleşme yok | 178 ± 6 | 184 ± 6 | 1202 ± 23 | 568 ± 16 | 626 ± 13 |

Sonuçları okurken bilinmesi gerekenler:

- **`rg` ile fark ölçüm gürültüsü düzeyindedir**, "rg'den hızlı" denemez. İki program da gezinme ve arama için aynı temel kütüphaneleri kullanır; hızın çoğu oradan gelir.
- `grep` tek iş parçacığı kullanır, bu yüzden adil karşılaştırma `-j1` sütunlarıdır. Ayrıca `.gitignore` bilmediği için 353 dosya fazla arar.
- Soğuk disk, tek dev dosya ve macOS ölçülmedi.

`rg` ve `hyperfine` kuruluysa ölçümü tekrarlayabilirsiniz:

```sh
cargo build --release --locked
scripts/benchmark.sh /kaynak/agaci
```

### Doğruluk karşılaştırması

Çekirdeğin `kernel/` dizininde 41 seçenek birleşimi denendi (`-v`, `-w`, `-o`, `-m`, `-e`, `-U`, `--json`, `--sort` ve bağlam): 31'i ripgrep 16.0.0, 10'u GNU grep 3.11 ile. Sıralanmış çıktılar ve çıkış kodları birebir aynı çıktı.

İki programın birbirinden ayrıldığı yerlerde seçilen davranış:

| Durum | Davranış |
|:--|:--|
| `-c -o` | `grep` gibi satır sayar (`rg` eşleşme sayar) |
| `-o` ile boş eşleşme | `grep` gibi yazılmaz, ama çıkış kodu `0` olur |
| `-m N -A M` | `grep` gibi: sınırdan sonraki eşleşme bağlam satırı olarak görünür |
| `-o -v` | `rg` gibi satırın tamamı yazılır (`grep` hiçbir şey yazmaz) |
| `-o` ile bağlam | `rg` gibi bağlam satırları da yazılır |

## Sınırlar

- **macOS'ta denenmedi.** macOS'a özgü kod yok, standart girdi denetimi (`stdin.rs`) iki sistemde ortak olan Unix çağrısını kullanır; `aarch64-apple-darwin` hedefi için tür denetimi (`cargo check`) Linux'ta geçti, ama program Mac'te çalıştırılmadı. Windows hedeflenmedi.
- `--sort path` verilmezse dosyaların sırası her çalıştırmada değişebilir. Bir dosyanın kendi satırları hep sıralıdır.
- Değiştirme (`rg -r`), ifadeyi dosyadan okuma (`-f`) ve sıkıştırılmış dosyalarda arama yok.
- `-U`; `-v`, `-o`, `-c`, `-m` ve `--json` ile birlikte kullanılamaz. `rg` bu birleşimlerde satır yerine eşleşme sayar, aynı davranış programı belirgin biçimde büyütürdü.
- `--json` çıktısında `rg`'nin istatistikleri (`stats` alanı ve `summary` iletisi) yok. Satır kısaltma ve renk JSON'a uygulanmaz.
- Standart girdi sonuna kadar okunduktan sonra aranır, bu yüzden `tail -f` gibi bitmeyen bir kaynakla sonuç görünmez. İkili veri gelirse not yazılır ve atlanır.
- Dosyalar belleğe bütün olarak alınır. 512 MiB'tan büyük metin dosyası aranmaz, uyarı yazılır ve çıkış kodu `2` olur.
- UTF-16 dosyalar NUL baytı içerdiği için ikili sayılır. İkili dosyalar uyarı vermeden atlanır.
- `.gitignore`, Git deposu olmasa da geçerlidir ve üst dizinlerdekiler de okunur; depo içindeki aramada deponun üstündeki kurallar uygulanmaz. Ev dizininizde her şeyi yok sayan bir `.gitignore` varsa depo dışındaki aramalarda `--no-ignore` gerekebilir.
- Sembolik bağlar yalnızca komut satırında adı verilirse izlenir. `--hidden`, `.git` dizinini de arar.
- Satırlar terminale olduğu gibi yazılır; dosyadaki terminal denetim karakterleri `grep` ve `rg`'de olduğu gibi temizlenmez.

## Geliştirme

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Birim testleri `src/<modül>/tests.rs` içinde, programı gerçekten çalıştıran testler `tests/end_to_end/` altındadır.
