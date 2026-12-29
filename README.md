# Redmoon Vigil

![Redmoon Vigil ana menüsü](docs/gorseller/ana-menu.jpg)

*Kızıl Ay Nöbeti* — Rust ve [Bevy](https://bevyengine.org) ile yapılmış, 1-3 oyunculu, survivors-like bir aksiyon oyunu.

Yüz yıl önce mühürlenen Vampir Lordu uyandı ve gökyüzüne kızıl bir ay doğdu. Avcı, Büyücü, Şövalye, Rahip ve Çağırıcı, şafağa kadar hayatta kalmak zorunda.

## Oyundan görüntüler

| Lanetli Orman | Sessiz Mezarlık |
|---|---|
| ![Lanetli Orman'da üç oyunculu dövüş](docs/gorseller/orman.jpg) | ![Sessiz Mezarlık'ta Taş Golem](docs/gorseller/mezarlik.jpg) |
| **Kızıl Zindan** | **Haritanın kenarı** |
| ![Kızıl Zindan'da ejderha dövüşü](docs/gorseller/zindan.jpg) | ![Mezarlığı çevreleyen demir çit](docs/gorseller/harita-siniri.jpg) |

## Kadro

![Kahramanlar, düşmanlar ve boss'lar](docs/gorseller/kadro.gif)

![Çağırıcı, yaratıkları ve konuk boss'lar](docs/gorseller/yeni-kadro.gif)

## Özellikler

### Dövüş

- Silahlar kendiliğinden saldırır; sen konumunu, atılmanı ve özel gücünü yönetirsin
- Her kahramanın kendi 4 silahı: 8. seviyeye kadar gelişir, 4. seviyede iki daldan biri seçilir, uygun pasif eşyayla evrimleşir
- Her kahramana özel güç: Ok Yağmuru, Zaman Büyüsü, Kalkan Hamlesi, Büyük Şifa, Ruh Kapısı
- Çağırıcı kendisi vurmaz: ruh kurtları, kemik muhafızlar, ruh fenerleri ve kuzgunlar onun yerine dövüşür
- Her düşmanın kendi yeteneği: atılan kurtlar, kaybolan hayaletler, ağ atan örümcekler, yere vuran ogreler, ölü çağıran nekromantlar...

### Koşu

- 3 bölüm: Lanetli Orman, Sessiz Mezarlık, Kızıl Zindan; her biri kenarları çevrili geniş bir harita
- Bölüm ortasında (5:30) ara boss, 10. dakikada bölüm boss'u, ardından her 5 dakikada yeni boss gelen sonsuz mod
- Her dakika bir dalga: önce baskı, sonra kısa bir nefes; sürü, halka, elit, Kızıl Ay ve bosslar üst üste binmez
- 10 konuk boss: 4. ve 8. dakika civarında (Zindan'da bölüm ortasında da) haritanın kendi havuzundan rastgele biri gelir, her birinin üç ayrı saldırısı var
- Kızıl Ay Antlaşmaları, haritada beliren sunaklar ve 5 zorluk basamağı
- Görevler tamamlandıkça açılan kahraman hatıraları
- Oyun Avcı ve Büyücü ile başlar; Şövalye 1. bölümü, Rahip 2. bölümü bitirince, Çağırıcı toplam 5 boss yenince açılır (ana menü → Kahramanlar)
- Altınla kalıcı güçlendirmeler

### Birlikte oynama

- 1-3 oyuncu yerel co-op: klavye ve her kol ayrı bir oyuncu
- Herkes kendi adını, seviyesini ve tecrübesini taşır
- Koşu sonunda oyuncu sıralama tablosu
- Xbox ve PlayStation kol desteği, titreşim, tuş atama ekranı
- Türkçe / English

| Kahraman seçimi | Güçlendirmeler | Koşu sonu |
|---|---|---|
| ![Kahraman seçimi ekranı](docs/gorseller/kahraman-secimi.jpg) | ![Güçlendirme dükkânı](docs/gorseller/guclendirmeler.jpg) | ![Sıralama tablosu](docs/gorseller/kosu-sonu.jpg) |

## Çalıştırma

[Rust](https://rustup.rs) kurulu olmalı.

```sh
cargo run --release
```

## Kontroller

| Eylem | Klavye | Kol |
|---|---|---|
| Hareket | WASD / ok tuşları | Sol çubuk / yön tuşları |
| Atılma | Shift | RT |
| Özel güç | E | LT |
| Onay | Enter / Boşluk | A / Çarpı |
| Geri | Esc | B / Daire |
| Duraklat | Esc | Start / Options |

Tuşlar oyun içinde **Ayarlar > Kontroller ve tuş atama** ekranından değiştirilebilir.
