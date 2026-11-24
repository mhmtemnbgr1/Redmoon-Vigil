# Redmoon Vigil

*Kızıl Ay Nöbeti* — Rust ve [Bevy](https://bevyengine.org) ile yapılmış, 1-3 oyunculu, survivors-like bir aksiyon oyunu.

Yüz yıl önce mühürlenen Vampir Lordu uyandı ve gökyüzüne kızıl bir ay doğdu. Avcı, Büyücü, Şövalye ve Rahip, şafağa kadar hayatta kalmak zorunda.

## Özellikler

- 3 bölüm (Lanetli Orman, Sessiz Mezarlık, Kızıl Zindan) ve her birinin sonunda bir boss
- Otomatik saldıran 4 silah, silah evrimleri ve birbirini güçlendiren ya da zayıflatan pasif eşyalar
- Her düşmanın kendine ait yeteneği (atılan kurtlar, kaybolan hayaletler, ağ atan örümcekler, yere vuran ogreler, ölü çağıran nekromantlar...) ve sırayla değişen saldırılarla dövüşen bosslar
- Ortak oyunda herkesin kendi seviyesi ve tecrübesi
- Kalıcı güçlendirme dükkânı (altınla)
- 1-3 oyuncu yerel co-op: klavye ve her kol ayrı bir oyuncu
- Xbox ve PlayStation kol desteği, kol titreşimi, tuş atama ekranı
- Türkçe / English dil desteği
- Oyun sonu oyuncu sıralama tablosu

## Çalıştırma

[Rust](https://rustup.rs) kurulu olmalı.

```sh
cargo run --release
```

## Kontroller

| Eylem | Klavye | Kol |
|---|---|---|
| Hareket | WASD / ok tuşları | Sol çubuk / yön tuşları |
| Onay | Enter / Boşluk | A / Çarpı |
| Geri | Esc | B / Daire |
| Duraklat | Esc | Start / Options |

Tuşlar oyun içinde **Ayarlar > Kontroller ve tuş atama** ekranından değiştirilebilir.

## Krediler

Görseller, sesler, müzik ve font için bkz. [CREDITS.md](CREDITS.md). DawnLike tileset CC-BY 4.0 lisanslıdır; geri kalan asset'ler CC0 ve OFL lisanslıdır.
