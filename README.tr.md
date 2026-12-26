<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="">

<h1>Compass Search</h1>

Dosyalarınızda paralel arama yapar, eşleşmenin hangi fonksiyonda olduğunu gösterir. Siz yazarken arayan bir ekranı da vardır.

[Web sitesi](https://compass-search.nafru.com/) | [İndirme](https://github.com/0furkancolak/compass-search/releases/latest) | [Destek](https://github.com/sponsors/nafrucom)

[English](README.md) | Türkçe | [Deutsch](README.de.md)

[![Sürüm](https://img.shields.io/github/v/release/0furkancolak/compass-search)](https://github.com/0furkancolak/compass-search/releases/latest)
[![CI](https://github.com/0furkancolak/compass-search/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/compass-search/actions/workflows/ci.yml)
[![Lisans](https://img.shields.io/badge/Lisans-Apache--2.0-blue)](LICENSE)

</div>

![Compass Search'ün canlı arama ekranı: solda "gitignore" için eşleşmeler, sağda seçili eşleşmenin çevresindeki dosya](docs/ekran.png)

## Neden

Büyük bir projede tek bir satırı arıyorsunuz. `grep` bütün `node_modules` klasörünü tarıyor, ekranı derleme çıktılarıyla dolduruyor. Satırı bulduğunda da hangi fonksiyona ait olduğunu öğrenmek için dosyayı açmanız gerekiyor.

Compass Search dosyaları paralel okur, `.gitignore` içindekileri atlar ve isterseniz eşleşmenin içinde durduğu fonksiyonu da yazar. Hiçbir dosyayı değiştirmez.

## Özellikler

- **Siz yazarken arar.** `--interactive` bir yanda sonuçları, öbür yanda dosyayı gösterir. Enter satırı düzenleyicinizde açar.
- **Eşleşmenin fonksiyonunu yazar.** `--heading-context`, eşleşmeyi içeren satırları, örneğin fonksiyonun ya da sınıfın başlangıcını ekler.
- **Hızı ripgrep ile aynıdır, fark ölçüm gürültüsü düzeyindedir.** Linux 6.8 kaynaklarında dört çekirdekle ölçüldü. Tek iş parçacığında düzenli ifade araması `rg` ile yapılandan yaklaşık %14 uzun sürdü. [Ölçümler](docs/usage.tr.md#hız) kılavuzdadır.
- **Sıkıştırılmış dosyalara ve akışlara bakar.** `-z` gzip ve Zstandard dosyalarını okur. `tail -f` çıktısı satırlar geldikçe aranır.
- **Dosyaları ayrıntılı seçer.** Tür, desen, derinlik, boyut veya son değişiklik zamanı verilebilir, örneğin `--changed-within 2d`.
- **Değişikliği yapmadan gösterir.** `-r`, eşleşmenin yerinde başka bir metin yazar. Dosyalar olduğu gibi kalır.
- **Betiklere ve düzenleyicilere uyar.** Çıkış kodları `grep` ile aynıdır, `--json` çıktısı `rg --json` biçimindedir, `--vimgrep` her eşleşme için bir satır yazar.

ripgrep daha olgundur ve daha çok seçeneği vardır. Compass Search daha küçük bir araçtır. Farkı, eşleşmenin fonksiyonunu göstermesi ve canlı arama ekranıdır.

## Kurulum

**macOS ve Linux**, [Homebrew](https://brew.sh) ile:

```sh
brew install 0furkancolak/tap/compass-search
```

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install compass-search
```

**Kurulum dosyaları ve arşivler** [son sürümün sayfasındadır](https://github.com/0furkancolak/compass-search/releases/latest):

| Sistem | Dosya |
| --- | --- |
| Windows (x86_64) | `-setup.exe`, yalnızca sizin kullanıcınız için kurar ve programı `PATH` değerine ekler, ya da `.zip` |
| Debian ve Ubuntu (x86_64) | `.deb` |
| Diğer Linux sistemleri (x86_64) | `.tar.gz` |
| macOS (Apple Silicon ve Intel) | `.zip` |

Mac paketi imzalı ve Apple onaylıdır. Windows dosyaları imzasızdır, elle indirdiğiniz dosyayı ilk açışınızda Windows uyarır. İndirdiğiniz dosyanın bozulmadığını aynı sayfadaki `SHA256SUMS` ile denetleyebilirsiniz.

**Kaynaktan** kurmak için Rust 1.88 veya yenisi gerekir:

```sh
git clone https://github.com/0furkancolak/compass-search
cd compass-search
cargo install --locked --path .
```

## Hızlı başlangıç

```sh
compass-search 'fn \w+_file' src             # düzenli ifade, yalnızca src altında
compass-search -F 'a.b(c)'                   # düz metin
compass-search -i -t rust todo               # büyük/küçük harf ayrımı yok, yalnızca Rust dosyaları
compass-search -C2 --heading-context todo    # eşleşmenin iki yanında ikişer satır ve fonksiyonu
compass-search --files --changed-within 2d   # son iki günde değişen dosyaların adları
compass-search --interactive                 # yazdıkça arama
```

Her sonuç `dosya:satır:metin` biçimindedir. Eşleşmenin çevresindeki satırlarda `:` yerine `-`, onu içeren fonksiyonun satırlarında `=` bulunur:

```console
$ compass-search --heading-context 'follow_links|hidden' src/walk.rs
src/walk.rs=120=fn walk_builder(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<WalkBuilder, Box<dyn Error>> {
src/walk.rs=125=    builder
src/walk.rs:127:        .hidden(!args.hidden)
```

Her aramada istediğiniz seçenekleri `~/.config/compass-search/config` dosyasına, her satıra bir tane olacak biçimde yazabilirsiniz. `compass-search --help` bütün seçenekleri açıklar.

## Sınırlar

- **Windows'ta henüz elle kullanılmadı.** Testler orada GitHub'ın Windows Server 2022 makinesinde koşar.
- **Satırlar olduğu gibi yazılır.** Dosyadaki terminal denetim karakterleri `grep` ve `rg`'de olduğu gibi terminalinize ulaşır. Canlı ekranda temizlenir.
- Dosyalar belleğe alınır. 512 MiB'tan büyük metin, açılınca bu sınırı aşan sıkıştırılmış dosya da dahil, uyarıyla atlanır ve çıkış kodu 2 olur.
- `-z` gzip ve Zstandard tanır, xz, bzip2 ve zip tanımaz. UTF-16 yalnızca bayt sırası işaretinden (BOM) anlaşılır.
- `--heading-context` yalnızca girintiye bakar. Markdown gibi girintisiz metinde başlık bulamaz.
- Desenler ve `.gitignore` kuralları adları bayt bayt karşılaştırır. macOS'ta `*.log`, `CASE.LOG` dosyasını kapsamaz.
- Canlı ekran en çok 10.000 sonuç gösterir. macOS'ta sözde terminalde denendi, Terminal.app veya iTerm2 penceresinde denenmedi.
- Hız macOS'ta ölçülmedi.

Birlikte kullanılamayan seçenekler de [tam listededir](docs/usage.tr.md#sınırlar).

## Belgeler

- [Kullanım kılavuzu](docs/usage.tr.md): bütün seçenekler, canlı arama ekranı, ayar dosyası, nasıl çalıştığı, hız ölçümü ve sınırların tamamı.
- [Değişiklikler](CHANGELOG.md)
- [Güvenlik](SECURITY.md) (İngilizce)

## Katkı

Hataları ve önerilerinizi [issue](https://github.com/0furkancolak/compass-search/issues) olarak yazabilirsiniz. Değişiklik göndermeden önce `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` ve `cargo test --locked` komutlarının temiz geçmesi beklenir. Güvenlik sorunları herkese açık bir issue olarak yazılmamalıdır, nasıl özel olarak bildirileceği [SECURITY.md](SECURITY.md) dosyasındadır.

## Destek

Compass Search ücretsizdir. İşinize yarıyorsa [GitHub Sponsors](https://github.com/sponsors/nafrucom) üzerinden destek olabilirsiniz, olmasanız da bütün özellikler ücretsiz kalır.

## Lisans

[Apache-2.0](LICENSE). Programın içindeki kütüphanelerin lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır.

Geliştiren: [Nafru](https://nafru.com). Diğer konular için [iletişim sayfasını](https://nafru.com/tr/iletisim) kullanabilirsiniz.
