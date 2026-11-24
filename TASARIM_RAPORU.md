# "Survivors-like" Oyun Tasarım Raporu
### Vampire Survivors analizi → Kendi oyunumuz (Rust + Gemini asset'leri)

> **Not:** Bu rapor Vampire Survivors'ın (VS) *mekaniklerini ve tasarım mantığını* analiz eder. Mekanikler ve tür (survivors-like / "bullet heaven") herkese açıktır; ama **isimler, karakterler, görseller, müzik ve haritalar** VS'ye aittir. Bizim oyunumuz kendi temasını, kendi karakter/silah isimlerini ve kendi görsellerini kullanmalı. Rapor boyunca "VS'de" diye geçen kısımlar referans, "Bizde" diye geçen kısımlar önerimizdir.

---

## İçindekiler
1. Türün özü ve tasarım felsefesi
2. Çekirdek oyun döngüsü
3. Oyuncu karakteri ve istatistikler
4. Silah sistemi
5. Pasif eşyalar
6. Evrim (Evolution) sistemi
7. Hasar, çarpışma ve vuruş mantığı
8. Düşmanlar ve yapay zekâ
9. Spawn (doğurma) ve dalga sistemi
10. XP, seviye atlama ve seçim ekranı
11. Toplanabilirler, sandıklar ve ışık kaynakları
12. Harita, kamera ve zaman
13. Meta ilerleme (kalıcı gelişim)
14. HUD / UI / "juice" (oyun hissi)
15. Performans mantığı
16. Rust teknik mimarisi
17. Gemini ile asset üretim hattı
18. Geliştirme yol haritası (MVP → tam oyun)

---

## 1. Türün özü ve tasarım felsefesi

| İlke | Açıklama |
|---|---|
| **Tek girdi: hareket** | Oyuncu sadece yürür. Saldırılar otomatik. Tüm beceri pozisyon almakta. |
| **Güç fantezisi** | Başta zayıfsın, 15–20 dakika sonra ekranı dolduran yüzlerce düşmanı eritiyorsun. Eğri bilinçli olarak "üstel güç" hissi verir. |
| **Kısa koşular (run)** | Bir koşu ~30 dakika. Ölünce kazanılan altınla kalıcı gelişim alınır → tekrar oynama motivasyonu. |
| **Build çeşitliliği** | 6 silah + 6 pasif slotu, rastgele seçenekler ve evrim kombinasyonları her koşuyu farklı yapar. |
| **Okunabilir kaos** | Yüzlerce düşman + efekt olsa bile oyuncu kendini, mermileri ve tehlikeyi ayırt edebilmeli. |
| **Düşük giriş bariyeri** | Basit kontrol, ucuz fiyat, kısa seanslar. |

---

## 2. Çekirdek oyun döngüsü

```
┌──────────── RUN (≈30 dk) ────────────┐
│ Hareket et → Silahlar otomatik ateşler │
│        ↓                               │
│ Düşman ölür → XP taşı düşer            │
│        ↓                               │
│ Taşı topla → XP barı dolar             │
│        ↓                               │
│ SEVİYE ATLA → Oyun durur, 3-4 seçenek  │
│  (yeni silah / silah yükselt / pasif)  │
│        ↓                               │
│ Daha güçlü → daha çok düşman → ...     │
│ Elit düşman → Sandık → Evrim           │
└───────────────┬───────────────────────┘
                ↓  ölüm veya 30. dakika
        Altın → Kalıcı gelişim (shop)
        Kilit açma → yeni karakter/silah/harita
                ↓
           Yeni run
```

**Mikro döngü (saniyeler):** kaç, aralık bul, taş topla.
**Orta döngü (dakikalar):** level-up seçimleri, sandıklar, build kurma.
**Makro döngü (oturumlar):** altın, kilit açma, yeni karakterler/haritalar.

---

## 3. Oyuncu karakteri ve istatistikler

Her karakter = **başlangıç silahı + başlangıç stat farkları + (bazen) seviyeyle gelen bonus.**

### 3.1 Stat listesi (VS'deki karşılıklarıyla)

| Stat | Ne yapar | Tipik formül |
|---|---|---|
| **Max HP** | Can | düz sayı (ör. 100) |
| **Recovery** | Saniyede can yenileme | +X HP/sn |
| **Armor** | Gelen her vuruştan düz düşüş | `hasar = max(1, hasar - armor)` |
| **Move Speed** | Yürüme hızı | `hız = taban × (1 + bonus)` |
| **Might** | Tüm hasar çarpanı | `hasar × (1 + might)` |
| **Area** | Saldırı boyutu | `boyut × (1 + area)` |
| **Speed** | Mermi hızı | `mermi_hızı × (1 + speed)` |
| **Duration** | Efekt süresi (aura, yörünge vs.) | `süre × (1 + duration)` |
| **Amount** | Ek mermi sayısı | `adet = taban + amount` (tam sayı) |
| **Cooldown** | Bekleme süresi azaltma | `cd × (1 - cooldown)` (alt sınır ~%10 civarı) |
| **Luck** | Şans: 4. seçenek, sandıkta çok eşya, nadir drop | olasılık çarpanı |
| **Growth** | Kazanılan XP çarpanı | `xp × (1 + growth)` |
| **Greed** | Kazanılan altın çarpanı | `altın × (1 + greed)` |
| **Curse** | Düşman hızı/HP/sayısı artar (risk-ödül) | düşman statlarına çarpan |
| **Magnet** | Toplama yarıçapı | piksel/birim |
| **Revival** | Ölünce dirilme hakkı | tam sayı |
| **Reroll / Skip / Banish** | Seçim ekranı manipülasyonu | kullanım hakkı |

### 3.2 Hasar alma
- Düşmanla **temas** = sürekli hasar (her düşmanın kendi hasar değeri).
- Hasar aldıktan sonra kısa bir **i-frame (dokunulmazlık)** penceresi (~0.1–0.5 sn) önerilir; VS'de çok kısa, oyuncu sürüye girince hızla erir.
- HP 0 → Revival varsa dirilir (yarı can + çevreye itme), yoksa Game Over.

### 3.3 Bizde öneri
Başlangıçta 4 karakter yeter. Örnek arketipler:
- **Savaşçı** – yakın alan silahı, yüksek HP
- **Büyücü** – yönlü mermi, düşük HP, +Cooldown
- **Avcı** – hızlı mermi, +Move Speed
- **Rahip** – aura, +Recovery

---

## 4. Silah sistemi

### 4.1 Kurallar
- **Maksimum 6 silah slotu** (VS'de). Slot dolunca yeni silah teklif edilmez.
- Her silahın **seviye 1–8** aralığı var. Her seviye önceden tanımlı bir bonus verir (ör. Lv2: +1 adet, Lv3: +%10 hasar...).
- Silahlar **tamamen otomatik** – kendi zamanlayıcısı (cooldown) dolunca ateşler.

### 4.2 Silah veri modeli (her silahta bulunan alanlar)

| Alan | Açıklama |
|---|---|
| `base_damage` | Vuruş başı hasar |
| `cooldown` | İki atış dalgası arası süre |
| `amount` | Bir dalgada kaç mermi |
| `projectile_interval` | Aynı dalgadaki mermiler arası gecikme (art arda ateş hissi) |
| `pierce` | Bir mermi kaç düşmandan geçer (sonra yok olur) |
| `speed` | Mermi hızı |
| `duration` | Merminin/efektin yaşam süresi |
| `area` | Boyut/yarıçap |
| `knockback` | Geri itme kuvveti |
| `hit_cooldown` | Aynı düşmana tekrar vurmadan önce bekleme (aura/yörünge için kritik) |
| `crit_chance / crit_mult` | Kritik vuruş |
| `max_level`, `level_table[]` | Seviye başına bonuslar |
| `rarity / weight` | Level-up havuzunda çıkma ağırlığı |

### 4.3 Silah arketipleri (davranış tipleri)
VS'deki silahların neredeyse tamamı aşağıdaki davranış kalıplarından birine oturur. **Kendi silahlarımızı bu kalıplarla tasarlarız:**

| # | Arketip | Davranış | Bizde örnek fikir |
|---|---|---|---|
| 1 | **Yönlü vuruş** | Baktığın yöne yatay bir darbe | Kılıç savurma |
| 2 | **En yakına güdümsüz mermi** | En yakın düşmana doğru düz mermi | Sihirli ok |
| 3 | **Bakış yönüne mermi** | Hareket yönünde hızlı mermiler | Fırlatma bıçağı |
| 4 | **Aura** | Oyuncunun etrafında sürekli hasar alanı | Kutsal hale |
| 5 | **Yörünge** | Oyuncunun etrafında dönen nesneler | Dönen kalkanlar/runeler |
| 6 | **Bumerang** | Gider, yavaşlar, geri döner (iki kez vurur) | Fırlatma baltası |
| 7 | **Yay/parabol** | Yukarı atılır, yerçekimiyle düşer | Yanan şişe |
| 8 | **Rastgele yıldırım** | Rastgele düşman(lar)a anlık vuruş | Gök gürültüsü |
| 9 | **Yerde alan (zone)** | Yere bırakılır, süre boyunca hasar | Asit havuzu |
| 10 | **Sekme** | Ekran kenarlarından seker | Seken orb |
| 11 | **Zincir** | Düşmandan düşmana atlar | Zincir şimşek |
| 12 | **Lazer/ışın** | Bir yöne sürekli ışın | Güneş ışını |
| 13 | **Ekran temizleyici** | Uzun cooldown, tüm ekrana hasar | Göktaşı yağmuru |

> İlk sürüm için 6–8 arketip fazlasıyla yeterli. Her arketip **bir kod davranışı**, her silah ise **bir veri dosyası** olmalı (bkz. Bölüm 16).

---

## 5. Pasif eşyalar

- **Maksimum 6 pasif slotu**, her biri genelde **seviye 1–5**.
- Her pasif tek bir stat'ı artırır (Bölüm 3.1'deki listeden).
- Pasiflerin asıl tasarım görevi: **evrim anahtarı** olmak + build yönü vermek.

| Pasif (bizde örnek isim) | Stat | Seviye başı |
|---|---|---|
| Güç Yüzüğü | Might | +%10 |
| Büyüteç Kristali | Area | +%10 |
| Kum Saati | Cooldown | -%8 |
| Kanatlı Çizme | Move Speed | +%10 |
| Mıknatıs Taşı | Magnet | +%25 |
| Kalkan Tılsımı | Armor | +1 |
| Yonca | Luck | +%10 |
| Kalp Kristali | Max HP | +%20 |
| İkiz Ayna | Amount | +1 (max 1-2 seviye) |
| Bilgelik Kitabı | Growth | +%8 |

---

## 6. Evrim (Evolution) sistemi

VS'nin en önemli "aha!" mekaniği.

**Kural:**
```
Silah X  maksimum seviyede (Lv8)
  +  Pasif Y  envanterde (çoğu durumda seviye fark etmez)
  +  Oyun 10. dakikayı geçmiş (VS'de sandıkta evrim için minimum süre)
  →  Elit düşmandan düşen SANDIK açıldığında
  →  Silah X, "Süper X"e dönüşür
```

- Evrilmiş silah genelde **mekanik olarak da farklıdır** (sadece sayısal değil): ör. can çalma ekler, sınırsız delme, boyut katlanır.
- **Union** varyasyonu: iki silah birleşip tek slota iner (slot açar).
- Sandık açılırken **öncelik:** önce evrilebilir silah → sonra mevcut eşyaların yükseltmesi → (az olasılıkla) yeni eşya.

**Bizde:** Her silah için bir evrim tarifi tanımla (veri dosyasında `evolves_with: "pasif_id"`, `evolves_into: "silah_id"`). Oyuncuya "tarif kitabı" (koleksiyon ekranı) göster; keşfedildikçe açılsın.

---

## 7. Hasar, çarpışma ve vuruş mantığı

### 7.1 Hasar hesaplama hattı
```
ham = silah.base_damage × seviye_çarpanı
ham = ham × (1 + oyuncu.might)
kritik_mi = rand() < silah.crit_chance  → ham × crit_mult
düşmana_vur(ham)
  düşman.hp -= ham
  knockback uygula (düşmanın knockback direnci ile)
  hit_flash (beyaz yanıp sönme) başlat
  hasar sayısı göster
  hp <= 0 → ölüm: XP taşı + (şansla) item drop
```

### 7.2 Vuruş kuralları
- **Mermi tabanlı silahlar:** Her mermi bir `pierce` sayacı taşır. Her yeni düşmana çarpınca azalır, 0 olunca yok olur. Aynı mermi **aynı düşmana iki kez vurmaz** (mermi başına "vurulanlar" listesi).
- **Sürekli alanlar (aura, yörünge, zone):** Düşman başına `hit_cooldown` zamanlayıcısı tutulur. Ör. aura her düşmana 0.5 sn'de bir vurur.
- **Knockback:** Düşmanı vuruş yönünde kısa süre iter; büyük düşman ve boss'lar dirençli/bağışık.
- **Freeze/Slow:** Düşmanın hareket hızına geçici çarpan.

### 7.3 Çarpışma şekilleri
Basit tut: **daire–daire** çarpışma (her şey yarıçapla). Lazer/darbe gibi silahlar için **dikdörtgen (OBB) veya kapsül**. Piksel-mükemmel çarpışmaya gerek yok.

---

## 8. Düşmanlar ve yapay zekâ

### 8.1 Düşman veri modeli
| Alan | Açıklama |
|---|---|
| `hp`, `damage`, `speed` | Temel statlar |
| `xp_value` | Ölünce düşen taş değeri |
| `knockback_resist` | 0–1 arası |
| `behavior` | AI tipi (aşağıda) |
| `radius` | Çarpışma yarıçapı |
| `drop_table` | Altın, tavuk (can), sandık vb. olasılıkları |
| `is_elite / is_boss` | Elitler sandık düşürür |

### 8.2 Davranış tipleri
| Tip | Mantık |
|---|---|
| **Takipçi (Chaser)** | Her karede oyuncuya doğru yürür. Düşmanların %90'ı bu. |
| **Sürü/akın (Swarm)** | Ekranın bir kenarından toplu olarak düz bir çizgide geçer, oyuncuyu kovalamaz. |
| **Çember (Encircle)** | Oyuncunun etrafında daralan halka şeklinde doğar → kaçış yolu kapanır. |
| **Duvar** | Hareketsiz veya yavaş ilerleyen sıra; yol kapatır. |
| **Menzilli** | Belirli mesafede durup mermi atar (VS'de az, bizde çeşitlilik için eklenebilir). |
| **Elit** | Normal düşmanın büyük, çok canlı versiyonu; sandık taşır. |
| **Boss / Ölüm Meleği** | Final: 30. dakikada gelen, neredeyse yenilmez düşman (koşuyu bitirir). |

### 8.3 Düşmanlar arası itme (separation)
Düşmanların üst üste tek noktada birikmemesi için birbirlerini hafifçe itmeleri gerekir (basit "soft collision"). Bu, sürünün dolgun ve canlı görünmesini sağlar. Spatial grid ile ucuza yapılır (Bölüm 15).

### 8.4 Uzak düşmanlar
Oyuncudan çok uzaklaşan düşmanlar silinmez; **oyuncunun ilerisine (ekran dışına) yeniden konumlandırılır**. Böylece oyuncu "kaçarak" baskıdan kurtulamaz ve düşman sayısı korunur.

---

## 9. Spawn (doğurma) ve dalga sistemi

VS'de her harita **dakika bazlı bir tablo** ile yönetilir:

```ron
// Bizde örnek: data/waves/orman.ron
[
  (minute: 0,  min_alive: 15,  interval: 1.0, enemies: ["yarasa_kucuk"]),
  (minute: 1,  min_alive: 30,  interval: 1.0, enemies: ["yarasa_kucuk", "zombi"]),
  (minute: 2,  min_alive: 40,  interval: 0.8, enemies: ["zombi"],
     events: [Swarm("yarasa_kucuk", 40)]),
  (minute: 5,  min_alive: 60,  interval: 0.5, enemies: ["iskelet"],
     elite: Some("iskelet_elit")),
  (minute: 10, min_alive: 100, interval: 0.3, enemies: ["kurt", "iskelet"],
     events: [Encircle("bitki_canavari", 60)]),
  // ...
  (minute: 30, reaper: true),
]
```

**Mantık:**
1. Her `interval` saniyede bir: canlı düşman sayısı `min_alive`'ın altındaysa → eksik kadar doğur, değilse küçük bir miktar doğur.
2. Doğurma konumu: **kamera görüş alanının hemen dışında**, oyuncu etrafında bir halka üzerinde rastgele açı.
3. Dakika başında tabloda tanımlı **olaylar** (sürü, çember, elit) tetiklenir.
4. **Global düşman tavanı** (VS'de ~300 ekranda). Tavan dolunca yeni spawn olmaz → performans güvencesi.
5. **Zorluk ölçekleme:** Düşman HP'si oyuncu seviyesine / dakikaya göre çarpanla artar. `Curse` stat'ı tüm bunları yükseltir.
6. **30. dakika:** Tüm düşmanlar silinir, Ölüm Meleği (bizde kendi final boss'umuz) gelir.

---

## 10. XP, seviye atlama ve seçim ekranı

### 10.1 XP taşları
- Düşman ölünce yerine **XP taşı** düşer; değeri düşmanın `xp_value`'sü.
- Değere göre renk (görsel kodlama): mavi (küçük) → yeşil (orta) → kırmızı (büyük).
- **Taş birleştirme:** Haritada çok fazla taş varsa (ör. 400+), yenileri en uzaktaki taşla birleşir veya özel "büyük taş"a eklenir → performans + okunabilirlik.
- **Magnet:** Oyuncunun toplama yarıçapına giren taş hızlanarak oyuncuya uçar.

### 10.2 XP eğrisi (VS'ye yakın değerler)
```
Lv1 → Lv2 : 5 XP
Lv2 – Lv20: her seviye +10 XP artar
Lv20 – Lv40: her seviye +13 XP artar
Lv40+     : her seviye +16 XP artar
(Lv20 ve Lv40'ta tek seferlik büyük ek gereksinim → orta oyunda yavaşlama)
```
**Bizde:** Formülü veri dosyasından okut, test ederek ayarla. Hedef: ilk 5 dakikada ~15 seviye, 30 dakikada ~80–100 seviye.

### 10.3 Seviye atlama ekranı
1. Oyun **durur**.
2. **3 seçenek** gösterilir (Luck ile 4. seçenek şansı).
3. Havuz: sahip olunan ve max olmayan silah/pasiflerin yükseltmesi + slot boşsa yeni silah/pasif.
4. Ağırlıklı rastgele seçim (her eşyanın `weight` değeri). Sahip olunan eşyaların gelme ihtimali biraz daha yüksek tutulabilir (build tamamlanabilsin diye).
5. **Reroll** (seçenekleri yenile), **Skip** (atla, küçük XP al), **Banish** (bu eşyayı koşu boyunca havuzdan çıkar).
6. Her şey maksimumsa: seçenek olarak **altın** veya **can** verilir.
7. Aynı anda birden çok seviye atlandıysa ekran art arda açılır.

---

## 11. Toplanabilirler, sandıklar ve ışık kaynakları

| Toplanabilir | Etki |
|---|---|
| XP taşı | XP |
| Altın / altın kesesi | Koşu sonu meta para |
| Tavuk (bizde: ekmek/iksir) | Can yeniler |
| Vakum (bizde: büyük mıknatıs) | Haritadaki tüm XP taşlarını çeker |
| Tespih (bizde: kutsal patlama) | Ekrandaki tüm düşmanları öldürür |
| Saat (bizde: zaman kumu) | Tüm düşmanları birkaç sn dondurur |
| Sandık | 1 / 3 / 5 eşya yükseltme (Luck ile şans artar) + evrim |

**Işık kaynakları (VS'de mangal/şamdan):** Haritaya serpiştirilmiş kırılabilir objeler. Silahla vurulunca rastgele toplanabilir düşürür. Oyuncuyu haritada gezinmeye teşvik eder.

**Sandık açılış animasyonu:** Ödülü dramatize eden kısa bir animasyon (dönen ışıklar, para fışkırması). VS'nin bağımlılık yapıcı anlarından biri — bizde de olmalı.

---

## 12. Harita, kamera ve zaman

- **Kamera:** Oyuncu her zaman ekranın ortasında, harita kayar.
- **Harita tipleri:**
  - *Sonsuz:* Tile/desen tekrar eder; oyuncu her yöne sonsuza dek gidebilir. (En basit, ilk harita bu olmalı.)
  - *Koridor:* Yatay veya dikey sonsuz şerit.
  - *Sınırlı:* Duvarlı, özel tasarımlı harita.
- **Engeller:** Oyuncuyu ve düşmanları durduran objeler (ağaç, kaya). Düşmanların bir kısmı engel üzerinden geçebilir (uçanlar).
- **Zamanlayıcı:** Ekranın üstünde koşu süresi. 30:00 hedefi.
- **Arka plan:** Sade, düşük kontrastlı → karakterler ve mermiler öne çıkar.

---

## 13. Meta ilerleme (kalıcı gelişim)

| Sistem | Açıklama |
|---|---|
| **Altın dükkânı (Power-ups)** | Altınla kalıcı stat al: +%5 Might, +10 HP, +1 Revival... Fiyat her alımda ve toplam alımla artar. İade (refund) seçeneği. |
| **Karakter kilitleri** | Belirli başarımlarla veya altınla açılır. |
| **Silah/eşya kilitleri** | Başarımlar yeni eşyaları havuza ekler (ör. "Bir silahı Lv8 yap" → yeni silah). |
| **Harita kilitleri** | "X haritasında 20 dk hayatta kal" → yeni harita. |
| **Koleksiyon/Bestiary** | Görülen eşyalar, evrimler ve düşmanlar ansiklopedisi. |
| **Koşu modifikatörleri** | Hızlı mod (her şey hızlı), Lanetli mod (+Curse), arkana-benzeri kartlar (bizde: kendi kural değiştirici kartlarımız). |

**Kayıt dosyası:** Altın, açılan kilitler, satın alımlar, istatistikler → JSON/RON olarak diske.

---

## 14. HUD / UI / "juice" (oyun hissi)

**HUD:**
- Üstte tam genişlikte XP barı + seviye numarası
- Üst ortada süre
- Sol üstte silah ve pasif ikonları (seviye göstergesiyle)
- Sağ üstte altın ve öldürme sayısı
- Oyuncunun altında küçük can barı

**Ekranlar:** Ana menü → Karakter seçimi → Harita seçimi → Oyun → Level-up → Duraklat → Sonuç ekranı (silah başına toplam hasar tablosu!) → Dükkân.

**Juice (his) teknikleri — ucuz ama çok etkili:**
- Vurulan düşmanda **beyaz flash** (shader veya renk tint)
- **Hasar sayıları** (opsiyonel, kapatılabilir)
- Düşman ölümünde küçük **parçacık patlaması**
- XP taşı toplanma sesi (ardışık toplamada **pitch yükselmesi** → çok tatmin edici)
- Level-up'ta ekran parlaması
- Sandıkta para yağmuru
- Karakterlerde **"squash & stretch" / zıplama** animasyonu: az kareli sprite'ları kodla canlandırır (Gemini için büyük kolaylık, bkz. Bölüm 17)

---

## 15. Performans mantığı

Survivors-like oyunlar binlerce nesne yönetir: 300 düşman + 500 mermi + 1000 XP taşı + parçacıklar. Kritik teknikler:

| Teknik | Neden |
|---|---|
| **Spatial hash grid** | "Bu merminin yakınında hangi düşmanlar var?" sorusunu O(n²) yerine ~O(n) yapar. Her kare düşmanlar hücrelere yerleştirilir; mermi sadece kendi ve komşu hücrelere bakar. |
| **Sprite batching / instancing** | Aynı texture'ı kullanan binlerce sprite tek draw call'da çizilir. **Texture atlas** şart. |
| **Nesne havuzu (pooling)** veya ECS | Sürekli oluşturup silmek yerine yeniden kullan. (Bevy ECS bunu zaten verimli yapar.) |
| **Sabit zaman adımı (fixed timestep)** | Fizik/oyun mantığı 60 Hz sabit; render serbest. Deterministik ve kararlı. |
| **Düşman/taş tavanı** | Üst sınır koy, birleştir. |
| **Ekran dışı basitleştirme** | Ekran dışındaki düşmanların animasyonunu/çarpışmasını basitleştir. |

---

## 16. Rust teknik mimarisi

### 16.1 Motor seçimi

| Seçenek | Artı | Eksi | Karar |
|---|---|---|---|
| **Bevy** | ECS (binlerce entity için ideal), aktif topluluk, sprite batching dahili, asset hot-reload, WASM desteği | Öğrenme eğrisi, sürümler arası API değişiklikleri | ✅ **Önerilen** |
| Macroquad | Çok basit, hızlı başlangıç | ECS yok, büyüdükçe kod dağılır | Prototip için alternatif |
| ggez / Fyrox | — | Bu tür için Bevy kadar uygun değil | ❌ |

**Bevy'nin bu tür için uygunluğu:** Survivors-like = "çok sayıda benzer nesne + basit kurallar". Bu tam olarak ECS'nin güçlü olduğu alan. Rust'ın bellek güvenliği + performansı da binlerce entity'de garbage-collector takılması yaşamamamızı sağlar.

### 16.2 Önerilen crate'ler
| Crate | Kullanım |
|---|---|
| `bevy` | Motor |
| `serde` + `ron` | Silah/düşman/dalga verileri için okunabilir veri dosyaları |
| `rand` | Rastgelelik (seed'li RNG ile tekrar edilebilir testler) |
| `bevy_asset_loader` | Yükleme ekranı, asset koleksiyonları |
| `bevy_kira_audio` (opsiyonel) | Gelişmiş ses (pitch, katmanlar) |
| `bevy-inspector-egui` (debug) | Çalışırken entity/değer düzenleme — denge ayarı için altın değerinde |

> Çarpışma için tam bir fizik motoruna (Rapier) **gerek yok**; kendi spatial grid'imiz + daire çarpışması daha hızlı ve daha kontrollü.

### 16.3 Klasör yapısı
```
vampir/
├─ Cargo.toml
├─ assets/
│  ├─ sprites/ (characters/, enemies/, weapons/, pickups/, fx/, ui/)
│  ├─ tiles/
│  ├─ audio/  (sfx/, music/)
│  ├─ fonts/
│  └─ data/
│     ├─ characters.ron
│     ├─ weapons.ron
│     ├─ passives.ron
│     ├─ enemies.ron
│     ├─ evolutions.ron
│     └─ waves/orman.ron
└─ src/
   ├─ main.rs
   ├─ states.rs          // Menu, CharacterSelect, InGame, LevelUp, Paused, GameOver, Shop
   ├─ data/              // RON → Rust struct tanımları, yükleme
   ├─ player/            // hareket, statlar, hasar alma
   ├─ weapons/           // her arketip için bir modül: projectile, aura, orbit, ...
   ├─ enemies/           // AI, separation, spawn
   ├─ combat/            // hasar uygulama, knockback, hit_flash, damage numbers
   ├─ spatial.rs         // spatial hash grid
   ├─ pickups/           // XP, mıknatıs, sandık
   ├─ progression/       // XP eğrisi, level-up seçenek havuzu, evrim
   ├─ meta/              // kayıt dosyası, dükkân, kilitler
   ├─ ui/                // HUD, menüler
   └─ fx/                // parçacıklar, ekran efektleri
```

### 16.4 ECS taslağı (Component'ler)
```rust
// Ortak
#[derive(Component)] struct Velocity(Vec2);
#[derive(Component)] struct Radius(f32);
#[derive(Component)] struct Health { current: f32, max: f32 }

// Oyuncu
#[derive(Component)] struct Player;
#[derive(Component)] struct Stats { might: f32, area: f32, cooldown: f32, amount: u32,
                                   speed: f32, duration: f32, move_speed: f32,
                                   armor: f32, recovery: f32, magnet: f32, luck: f32,
                                   growth: f32, greed: f32, curse: f32 }
#[derive(Component)] struct Inventory { weapons: Vec<WeaponSlot>, passives: Vec<PassiveSlot> }

// Silah örneği (oyuncunun çocuğu olarak)
#[derive(Component)] struct WeaponSlot { id: WeaponId, level: u8, timer: Timer }

// Mermi
#[derive(Component)] struct Projectile { damage: f32, pierce: i32, lifetime: Timer,
                                         hit_list: SmallVec<[Entity; 8]> }

// Düşman
#[derive(Component)] struct Enemy { damage: f32, xp: u32, knockback_resist: f32 }
#[derive(Component)] enum EnemyAi { Chase, Swarm { dir: Vec2 }, Static }
#[derive(Component)] struct Knockback { vel: Vec2, timer: Timer }
#[derive(Component)] struct HitFlash(Timer);

// Toplanabilir
#[derive(Component)] struct XpGem(u32);
#[derive(Component)] struct Magnetized;
```

### 16.5 Sistem sırası (her sabit kare)
```
1. input            → oyuncu hız vektörü
2. move_player
3. enemy_ai         → hedef yönü
4. enemy_separation → spatial grid ile birbirini itme
5. move_enemies     (+ knockback)
6. rebuild_spatial_grid
7. weapon_timers    → süresi dolan silah ateşler (arketipe göre spawn)
8. move_projectiles / orbit / aura update
9. projectile_hits  → grid sorgusu, hasar event'leri
10. apply_damage    → HP düşür, flash, sayı, ölüm event'i
11. enemy_death     → XP taşı/drop spawn
12. player_contact_damage
13. pickup_magnet / pickup_collect
14. xp_check        → seviye atladıysa State::LevelUp
15. spawner         → dalga tablosu
16. despawn/reposition far entities
```
Olaylar `Event` (Bevy event sistemi) ile ayrık tutulur: `DamageEvent`, `EnemyDiedEvent`, `LevelUpEvent`, `ChestOpenedEvent`.

### 16.6 Veri odaklı silah tanımı (örnek)
```ron
// assets/data/weapons.ron
{
  "sihirli_ok": (
    name: "Sihirli Ok",
    archetype: NearestProjectile,
    sprite: "sprites/weapons/sihirli_ok.png",
    icon: "sprites/ui/icons/sihirli_ok.png",
    base: (damage: 10, cooldown: 1.2, amount: 1, pierce: 1, speed: 400,
           duration: 2.0, area: 1.0, knockback: 1.0, interval: 0.1),
    levels: [
      [Amount(1)],
      [Cooldown(-0.2)],
      [Amount(1)],
      [Damage(10)],
      [Amount(1)],
      [Pierce(1)],
      [Damage(10)],
    ],
    evolves_with: "bilgelik_kitabi",
    evolves_into: "arkan_firtina",
    weight: 100,
  ),
}
```
Böylece yeni silah eklemek = **yeni sprite + RON girdisi**. Kod yalnızca yeni *arketip* gerektiğinde değişir.

### 16.7 Rust kurulumu (bu bilgisayarda şu an yok)
```powershell
winget install Rustlang.Rustup
```
Ardından yeni bir terminalde:
```powershell
rustup default stable
```
Windows'ta ayrıca **Visual Studio Build Tools (C++ masaüstü geliştirme)** gerekir; rustup kurulumu bunu isteyecektir.

---

## 17. Gemini ile asset üretim hattı

### 17.1 Önce stil kararı (en kritik adım)
Yapay zekâ ile asset üretmenin en büyük sorunu **tutarsızlık**. Çözüm: tek bir "stil kartı" yaz ve **her** prompt'a aynen ekle.

**Önerilen stil:** Pikselli sanat (pixel art) — VS'nin de tercih ettiği, binlerce küçük sprite'ta okunur kalan, yapay zekâ hatalarını gizleyen stil.

```
STİL KARTI (her prompt'un sonuna ekle):
"16-bit pixel art, top-down 3/4 view, limited 32-color palette,
dark gothic fantasy theme, 1px dark outline, no anti-aliasing,
centered single subject, plain solid magenta (#FF00FF) background,
no text, no shadow on background, game sprite"
```
- **Düz magenta (#FF00FF) arka plan** iste: Gemini çoğu zaman gerçek şeffaflık üretmez; magenta'yı sonradan tek tıkla silmek kolay.
- Bir **referans görsel** (beğendiğin ilk karakter) oluştuktan sonra sonraki prompt'lara onu ekleyerek "bu stilde" de.

### 17.2 Boyut standartları
| Asset | Oyun içi boyut | Not |
|---|---|---|
| Oyuncu karakteri | 32×32 veya 48×48 | |
| Normal düşman | 24×24 – 32×32 | |
| Elit/boss | 64×64 – 128×128 | |
| Mermi | 8×8 – 16×16 | |
| XP taşı / item | 12×12 – 16×16 | |
| Silah/pasif ikonu (UI) | 32×32 | |
| Zemin tile'ı | 32×32 veya 64×64 (kenarları eşleşen) | |

Gemini büyük görsel üretir → **küçültme (nearest-neighbor)** ile hedef boyuta indir. Aseprite / LibreSprite / Piskel ile temizlik yap.

### 17.3 Animasyon stratejisi (yapay zekâya uygun)
Yapay zekâ **tutarlı animasyon kareleri** üretmekte zorlanır. Bu yüzden:
1. **Karakter/düşman:** Tek kare (veya 2 kare) sprite + **kodla animasyon**: yürürken hafif zıplama (bob), yön değişince yatay çevirme (flip), squash & stretch. VS'de de animasyonlar çok minimaldir.
2. **Gerekirse 2–4 kare:** "sprite sheet, 4 frames walking animation, same character, side by side, evenly spaced" diye iste, sonra elle düzelt.
3. **Efektler (VFX):** Patlama, ışık, kıvılcım → **kodla parçacık sistemi** + birkaç basit doku (daire, yıldız, kıvılcım). Yapay zekâdan sadece bu temel dokuları iste.

### 17.4 Örnek prompt'lar
**Karakter:**
```
A hooded female ranger with a glowing green bow, full body,
facing right, idle pose. [STİL KARTI]
```
**Düşman:**
```
A small purple bat with red glowing eyes, wings spread, facing right. [STİL KARTI]
```
**Silah ikonu:**
```
Item icon: a spinning golden throwing axe, inventory icon,
square composition. [STİL KARTI]
```
**Mermi:**
```
A small blue magic energy bolt projectile with a short glowing trail,
pointing right, tiny game projectile. [STİL KARTI]
```
**Zemin tile:**
```
Seamless tileable dark forest ground texture with grass and dirt,
top-down, 64x64 pixel art tile, must tile perfectly on all edges,
muted low-contrast colors.
```
> Zemin **düşük kontrastlı** olmalı ki düşmanlar ve mermiler okunabilsin.

### 17.5 Asset kontrol listesi (MVP için)
- [ ] 1 oyuncu karakteri (+ 3 sonra)
- [ ] 5 düşman tipi (küçük hızlı, orta, tank, sürü, elit)
- [ ] 1 final boss
- [ ] 6 silah: ikon + mermi/efekt sprite'ı
- [ ] 6 pasif ikonu
- [ ] 3 XP taşı (renkler), altın, can itemi, sandık (kapalı/açık)
- [ ] 1 zemin tile seti + 3–4 dekor objesi + kırılabilir ışık kaynağı
- [ ] VFX dokuları: daire, yıldız, kıvılcım, duman
- [ ] UI: panel çerçevesi, buton, XP barı, font (açık lisanslı pikselli font)
- [ ] Ses: vuruş, ölüm, taş toplama, level-up, sandık + 1–2 müzik (ses için Gemini dışında açık lisanslı kaynaklar veya ses üretim araçları)

### 17.6 Dosya adlandırma
`kategori_isim_varyant.png` → `enemy_bat_small.png`, `weapon_axe_icon.png`, `fx_spark_01.png`. Küçük harf, Türkçe karakter yok, boşluk yok.

---

## 18. Geliştirme yol haritası

| Aşama | İçerik | Bitti sayılır |
|---|---|---|
| **M0 – Kurulum** | Rust + Bevy projesi, pencere, kamera, placeholder kare sprite | Ekranda yürüyen bir kare |
| **M1 – Çekirdek** | Hareket, takipçi düşman, spawn halkası, 1 silah (en yakına mermi), hasar, ölüm, XP taşı, magnet | 2 dk oynanabilir döngü |
| **M2 – İlerleme** | XP eğrisi, level-up ekranı (3 seçenek), 4 silah arketipi, 4 pasif, stat sistemi, RON veri dosyaları | Build kurulabiliyor |
| **M3 – İçerik** | Dalga tablosu, 5 düşman, elit + sandık, evrim (2 tarif), toplanabilirler, separation, spatial grid | 15 dk dengeli koşu |
| **M4 – Görsel** | Gemini asset'leri, hit flash, parçacıklar, hasar sayıları, sesler, HUD | "Oyun gibi" hissettiriyor |
| **M5 – Meta** | Ana menü, karakter seçimi, kayıt, altın dükkânı, kilitler, final boss, 30 dk | Tam döngü |
| **M6 – Cila** | Denge, ayarlar menüsü, gamepad desteği, performans testi (500 düşman), paketleme | Yayınlanabilir demo |

---

### Özet
Survivors-like bir oyunun kalbi **5 sistemdir**: *otomatik silahlar*, *dakika tablolu spawn*, *XP → seçim ekranı*, *evrim kombinasyonları* ve *kalıcı meta ilerleme*. Bunlar veri odaklı (RON dosyaları) kurulup Bevy ECS üzerinde çalıştırılırsa, yeni içerik eklemek kod yazmadan, sadece **Gemini'den gelen sprite + bir veri satırı** ile mümkün olur.
