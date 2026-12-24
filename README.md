# compass-search

Dosyalarda paralel arama yapar (küçük ripgrep). Düzenli ifade veya düz metin arar, `.gitignore` kurallarına uyar, sonuçları `dosya:satır:metin` biçiminde yazar.

## Çalıştırma

Rust 1.88 veya üstü yeterlidir. Programı derleyip kurabilirsiniz:

```console
$ cargo install --locked --path .
$ compass-search -C1 'fn walker\(' src
src/walk.rs-55-/// `roots` must not be empty.
src/walk.rs:56:fn walker(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<WalkParallel, Box<dyn Error>> {
src/walk.rs-57-    let mut builder = WalkBuilder::new(roots[0]);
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
```

| Seçenek | Anlamı |
|:--|:--|
| `-F`, `--fixed-strings` | İfadeyi düz metin sayar |
| `-i`, `--ignore-case` | Büyük/küçük harfi ayırmaz |
| `-A N`, `-B N`, `-C N` | Eşleşmeden sonra, önce veya iki yanda N satır gösterir |
| `-t TÜR`, `--type` | Dosya türü (`rust`, `py`, `js`...), tekrarlanabilir. Adlar ripgrep'inkilerle aynıdır |
| `--type-list` | Geçerli türleri ve desenlerini listeler |
| `-g GLOB`, `--glob` | Dosya deseni, `!` ile başlarsa hariç tutar, tekrarlanabilir. Bulunulan dizine göredir |
| `-c`, `--count` | Eşleşen satır sayısını yazar, eşleşmesi olmayan dosyayı yazmaz |
| `-l`, `--files-with-matches` | Yalnızca dosya adını yazar |
| `--no-ignore`, `--hidden` | Yok sayılan veya gizli dosyaları da arar |
| `--max-columns N` | Uzun satırı ilk eşleşmenin çevresinde yaklaşık N bayta kısaltır, `0` kısaltmaz |
| `-j N`, `--threads` | İş parçacığı sayısı |
| `--color auto\|always\|never` | Renk; `auto` yalnızca terminalde açar, `NO_COLOR` değişkenine uyar |

Çıkış kodları `grep` ile aynıdır: `0` eşleşme var, `1` eşleşme yok, `2` hata oluştu (bir dosya okunamazsa kalanlar yine aranır, kod `2` olur).

## Nasıl çalışır

1. **Gezinme** (`walk.rs`): `ignore` kütüphanesi dizinleri birden çok iş parçacığıyla gezer; `.gitignore`, `.ignore`, tür ve desen kurallarını uygular.
2. **Okuma** (`source.rs`): Dosyanın önce ilk 8 KiB'ı okunur. NUL baytı içeren dosya ikili sayılır ve atlanır.
3. **İfade** (`pattern.rs`): Hız için dosya satır satır değil, tek parça aranır. Bunun doğru olması için ifade, satır sonunu hiç tüketemeyecek biçimde yeniden yazılır: `[^a]` satır sonunu kapsamaz, `\A` satır başı demektir.
4. **Satırlar ve biçim** (`lines.rs`, `render.rs`): Eşleşen satırlar numaralanır, bağlam satırları eklenir, çakışan gruplar birleştirilir.
5. **Çıktı** (`output.rs`): Her dosyanın çıktısı önce bellekte hazırlanır, sonra kilit altında tek seferde yazılır. Dosyalar bu yüzden birbirine karışmaz. Boru kapanırsa (`| head`) arama sessizce biter.

Geçersiz UTF-8 baytları aranır ve olduğu gibi yazılır. Terminalde 1000 bayttan uzun satırlar kısaltılır, boruya veya dosyaya her zaman tam satır gider.

## Hız

Ubuntu'nun Linux 6.8 kaynak ağacında (83.558 metin dosyası), 4 çekirdekli bir bulut sanal makinesinde (Intel Xeon 2.10 GHz), dosyalar disk önbelleğindeyken ölçüldü. Karşılaştırılanlar ripgrep 16.0.0 ve GNU grep 3.11. Değerler milisaniye, ortalama ± standart sapma:

| Arama | compass-search | rg | grep | compass-search -j1 | rg -j1 |
|:--|--:|--:|--:|--:|--:|
| Düz metin, `EXPORT_SYMBOL_GPL` | 206 ± 10 | 221 ± 7 | 1280 ± 172 | 699 ± 48 | 811 ± 128 |
| Düzenli ifade, `static\s+int\s+\w+_probe\(` | 268 ± 16 | 268 ± 17 | 1311 ± 71 | 958 ± 123 | 906 ± 194 |
| Harf ayrımsız, `todo\|fixme` | 254 ± 9 | 259 ± 11 | 3183 ± 200 | 834 ± 47 | 821 ± 54 |
| Eşleşme yok | 208 ± 13 | 231 ± 25 | 1363 ± 115 | 718 ± 88 | 769 ± 155 |

Sonuçları okurken bilinmesi gerekenler:

- **`rg` ile fark ölçüm gürültüsü düzeyindedir**, "rg'den hızlı" denemez. İki program da gezinme ve arama için aynı temel kütüphaneleri kullanır; hızın çoğu oradan gelir.
- `grep` tek iş parçacığı kullanır, bu yüzden adil karşılaştırma `-j1` sütunlarıdır. Ayrıca `.gitignore` bilmediği için 353 dosya fazla arar.
- Soğuk disk, tek dev dosya ve macOS ölçülmedi.

`rg` ve `hyperfine` kuruluysa ölçümü tekrarlayabilirsiniz:

```sh
cargo build --release --locked
scripts/benchmark.sh /kaynak/agaci
```

Aynı ağaçta sekiz farklı aramanın sıralanmış çıktısı ripgrep 14.1.0 ile birebir aynı çıktı.

## Sınırlar

- **macOS'ta denenmedi.** macOS'a özgü kod yok, standart girdi denetimi (`stdin.rs`) iki sistemde ortak olan Unix çağrısını kullanır; `aarch64-apple-darwin` hedefi için tür denetimi (`cargo check`) Linux'ta geçti, ama program Mac'te çalıştırılmadı. Windows hedeflenmedi.
- Dosyaların çıktı sırası her çalıştırmada değişebilir. Bir dosyanın kendi satırları hep sıralıdır.
- Birden çok satıra yayılan eşleşme, ters arama (`-v`), tam sözcük (`-w`), değiştirme ve standart girdiden arama yok.
- Borudan veya `< dosya` ile gelen metin okunmaz: yol verilmemişse uyarı yazılır ve bulunulan dizin aranır. Uyarı çıkış kodunu değiştirmez; yol olarak `.` verirseniz görünmez. `-` yolu hata verir.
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
