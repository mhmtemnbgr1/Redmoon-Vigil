# Asset Planı

Karakterler, düşmanlar ve bazı mermiler **Tiny RPG Character Asset Pack**'ten geliyor. Paketin içermediği her şeyi (efektler, ikonlar, XP taşları, zemin, dekor) **Gemini** ile üretiyoruz.

## 1. Hazır paket: Tiny RPG Character Asset Pack (Zerie)

- Adres: https://zerie.itch.io/tiny-rpg-character-asset-pack
- **Fiyat:** İstediğin kadar öde. 22 karakterlik tam paket için en az **$2.50**. Ücretsiz sürümde sadece Soldier ve Orc var.
- **İndirilecek dosya:** `v2.0 Full 22 Characters` (yaklaşık 2 MB)
- **Çıkartılacak yer:** `assets/vendor/tiny_rpg/` (zip'i olduğu gibi aç, dosya adlarını değiştirme)
- **İçerik:** 22 karakter, yandan görünüş. Animasyonlar: Idle, Walk, Attack, Hurt, Death (bazılarında Block ve Summon). Her kare **100×100 px**. Ayrıca 3 ok ve 6 büyü mermisi var.
- Paketteki karakterler tek yöne bakıyor. Sola dönüşü oyun kodu aynalayarak yapıyor; bu türde zaten böyle olur.

### Lisans (önemli)
- ✅ Ticari oyunda kullanılabilir, düzenlenebilir. İsim vermek zorunlu değil ama iyi olur.
- ❌ **Tekrar dağıtılamaz:** Proje ileride GitHub'a açık (public) yüklenirse `assets/vendor/` klasörü yüklenmemeli.
- ❌ **Yapay zekâ eğitiminde kullanılamaz.** Bu yüzden **paketteki görselleri Gemini'ye yükleme** (referans olarak bile). Gemini asset'lerinin stil uyumunu prompt'taki tarifle sağlıyoruz.

### Rol dağılımı (paketteki karakter → oyundaki rol)

| Oyundaki rol | Paketteki karakter | Not |
|---|---|---|
| **Oyuncu: Savaşçı** | Swordsman | Başlangıç karakteri |
| Oyuncu: Avcı | Archer | Sonradan açılır |
| Oyuncu: Büyücü | Wizard | Sonradan açılır |
| Oyuncu: Rahip | Priest | Sonradan açılır |
| Düşman: Yarasa (hızlı, zayıf) | Bat | |
| Düşman: Balçık (yavaş) | Slime | Koddaki "Zombi" bunun yerine geçer |
| Düşman: İskelet | Skeleton | |
| Düşman: Ork | Orc | Yeni orta seviye düşman |
| Düşman: Dev (tank) | Armored Orc / Werebear | Koddaki "Brute" |
| Düşman: Okçu İskelet | Skeleton Archer | İleride menzilli düşman |
| **Elit / Boss** | Elite Orc, Werewolf, Necromancer | Necromancer'ın çağırma animasyonu boss için çok uygun |
| Mermi: Sihirli Ok | Paketteki büyü mermilerinden biri | |
| Mermi: Fırlatma Bıçağı → **Ok** | Paketteki ok sprite'ı | Silahın adı "Ok Yağmuru" olacak |

Böylece **4 oynanabilir karakter** ve **10'a yakın düşman tipi** hazır olur. Hepsinin yürüme ve ölüm animasyonu da var.

---

> **GÜNCEL DURUM:** Asset'ler OpenGameArt'tan indirildi ve `assets/vendor/` ile `assets/audio/` altına yerleştirildi. Kullanılan paketlerin listesi için [CREDITS.md](CREDITS.md) dosyasına bak. Aşağıdaki itch.io ve Kenney listesi, otomatik indirmeye izin vermedikleri için kullanılmadı; sadece başvuru için duruyor.

## 1b. Ücretsiz kaynaklar (lisansları sayfalarından kontrol edildi, 20 Kasım 2026)

Hepsi **ticari kullanıma açık**. Hiçbirinde isim vermek zorunlu değil. Klasör sütunu, zip'in açılacağı yer.

### Görsel

| Kaynak | Lisans | Ne veriyor | Yerine geçtiği Gemini parçası | Klasör |
|---|---|---|---|---|
| [PVFX Foundry](https://nerijs.itch.io/pvfx-foundry) (nerijs) | **CC0** | 253 piksel efekt animasyonu: vuruş, ateş, buz, büyü, mermi, durum efektleri, döngüler. Saydam sprite sheet + JSON | **G5, G6** (hale, rune) + vuruş/ölüm efektleri | `assets/vendor/pvfx/` |
| [Coins & Gems & Chests & More](https://greatdocbrown.itch.io/coins-gems-etc) (greatdocbrown) | **CC0** | 16×16 taşlar, altın, sandık, kalp, iksir, yiyecek, küre | **G17–G21** (XP taşları, ekmek, sandık) | `assets/vendor/coins_gems/` |
| [16-Bit RPG Icons](https://jshetler.itch.io/16-bit-rpg-icons) | **CC0** | 16×16 RPG ikonları (2×, 3×, 4× büyütülmüş halleri de var) | **G1–G4, G7–G16** (silah ve pasif ikonları, içinde uygun olanlar) | `assets/vendor/rpg_icons/` |
| [Graveyard Set](https://0-mem0ry.itch.io/graveyard-set-free) (0-mem0ry) | Ücretsiz, ticari serbest. ❌ Tekrar dağıtılamaz, ❌ yapay zekâda kullanılamaz | 32×32 üstten görünüş: mezar taşları, heykeller, fenerler, mumlar, çit | **G25, G27** (kemik, şamdan) + mezarlık haritası dekoru | `assets/vendor/graveyard/` |
| [Kenney Tiny Town](https://kenney.nl/assets/tiny-town) | **CC0** | 16×16 dış mekân: çimen, toprak, ağaç | **G22–G24, G26** (zemin, çimen, kaya, ağaç). Renkleri kodda koyulaştırılabilir | `assets/vendor/kenney_tiny_town/` |
| [Kenney Tiny Dungeon](https://kenney.nl/assets/tiny-dungeon) | **CC0** | 16×16 zindan karoları (ileride zindan haritası için) | — | `assets/vendor/kenney_tiny_dungeon/` |

### Ses ve müzik

| Kaynak | Lisans | Ne veriyor | Klasör |
|---|---|---|---|
| [High Quality 8-bit Musics](https://hydrogene.itch.io/high-quality-8-bit-musics) (HydroGene) | **CC0** | 18 döngülü chiptune aksiyon müziği (68 MB) | `assets/audio/music/` |
| [Kenney Impact Sounds](https://kenney.nl/assets/impact-sounds) | **CC0** | 130 vuruş/çarpma sesi: düşmana isabet, ölüm | `assets/audio/sfx/kenney_impact/` |
| [Kenney RPG Audio](https://kenney.nl/assets/rpg-audio) | **CC0** | 50 silah, adım, eşya sesi | `assets/audio/sfx/kenney_rpg/` |
| [THRESHOLD](https://dohsk.itch.io/threshold) (dohsk) | Ücretsiz, ticari serbest, isim gerekmez | 43 karanlık atmosfer sesi: ambiyans, vuruş, "sting" (boss gelişi, ölüm ekranı için) | `assets/audio/sfx/threshold/` |

### Bilerek dışarıda bıraktıklarım
- **1000 Retro Sound Effects** (Subspace Audio): Arama sonuçlarında "ücretsiz" geçiyor ama aslında **$29.90**.
- **Lumenlore Graveyard**: Lisansı ticari kullanımı ve değiştirmeyi yasaklıyor (CC BY-NC-ND).
- **Pixelscape Fantasy Items**: Sayfa artık yok (404).

### Karakterler için ücretsiz seçenek var mı?
- **Tiny RPG paketinin ücretsiz sürümünde** sadece Soldier ve Orc var. Bu ikisiyle oyuncu ve tek bir düşman tipi olur, test için yeter.
- Tam paket ($2.50) **22 animasyonlu karakter** veriyor. Bulduğum ücretsiz alternatiflerde ya animasyon yok ya da stil uyumsuz. Bence bu paraya değer.

### Gemini'ye ne kaldı?
Yukarıdaki kaynaklar indirilirse Gemini listesinin çoğu gereksiz kalıyor. Gemini'yi sadece **ikon paketinde bulamadığımız ikonlar** (ör. İkiz Ayna, Kutsal Hale) ve **koyu orman zemini** (Kenney'in zemini fazla açık renkli gelirse, G22) için kullanırız. Aşağıdaki liste yedek olarak duruyor.

---

## 2. Gemini ile üretilecekler (yedek)

Her kutudaki metni **olduğu gibi** Gemini'ye yapıştır. Stil kartı (paketin stiline yakın: chibi, kalın siyah çizgi) zaten içinde.

**Kurallar:**
- **İlk asset'i (G1, Sihirli Ok ikonu)** beğenene kadar üret. Bu görsel Gemini tarafının **stil referansı** olacak.
- Sonraki her prompt'la birlikte o referans görseli Gemini'ye **ekle**. **Paketteki görselleri asla ekleme** (lisans).
- Çıkan görseli başlıktaki **dosya adıyla** `assets/raw/` klasörüne kaydet. Arka plan temizleme ve küçültme işini ben yapacağım.
- Arka plan damalı (sahte şeffaf) çıkarsa: `The background must be solid flat pure magenta #FF00FF, not a checkerboard.` yazıp tekrar iste.

## Silah ikonları

### G1. Sihirli Ok (stil referansı) → `icon_magic_bolt.png`
```
Square inventory item icon, a magic wand with a blue crystal tip shooting sparks. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G2. Ok Yağmuru → `icon_arrow.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, three wooden arrows with silver tips fanned out. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G3. Kutsal Hale → `icon_aura.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a glowing golden halo. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G4. Dönen Runeler → `icon_orbit.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, three cyan rune stones orbiting in a circle. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

## Efektler (pakette yok)

### G5. Kutsal Hale efekti → `fx_aura.png`
```
Same art style, palette and outline as the attached reference image. A soft circular holy golden glow ring, radial gradient, faint rune symbols around the edge, top-down, perfectly round, centered. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G6. Dönen Rune → `proj_orbit_rune.png`
```
Same art style, palette and outline as the attached reference image. A floating glowing cyan rune stone, small hexagonal shape with a carved symbol, magical. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

## Pasif ikonları

### G7. Güç Yüzüğü → `icon_might.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a red ruby ring glowing with power. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G8. Büyüteç Kristali → `icon_area.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a purple crystal magnifying lens. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G9. Kum Saati → `icon_cooldown.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, an ornate golden hourglass with blue sand. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G10. Kanatlı Çizme → `icon_movespeed.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a leather boot with small white wings. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G11. Mıknatıs Taşı → `icon_magnet.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a dark horseshoe magnet stone with blue sparks. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G12. Kalp Kristali → `icon_maxhp.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a red heart-shaped crystal. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G13. Kalkan Tılsımı → `icon_armor.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a small silver shield amulet on a chain. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G14. Yaşam Otu → `icon_recovery.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, a glowing green healing herb with leaves. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G15. İkiz Ayna → `icon_amount.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, two small mirrors facing each other with a reflection. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G16. Bilgelik Kitabı → `icon_growth.png`
```
Same art style, palette and outline as the attached reference image. Square inventory item icon, an old open spellbook with glowing pages. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

## Toplanabilirler

### G17. Mavi XP taşı → `gem_blue.png`
```
Same art style, palette and outline as the attached reference image. A tiny blue diamond-shaped experience gem, faceted, shiny. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G18. Yeşil XP taşı → `gem_green.png`
```
Same art style, palette and outline as the attached reference image. A small green diamond-shaped experience gem, faceted, shiny. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G19. Kırmızı XP taşı → `gem_red.png`
```
Same art style, palette and outline as the attached reference image. A red diamond-shaped experience gem, faceted, glowing. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G20. Şifalı Ekmek → `pickup_bread.png`
```
Same art style, palette and outline as the attached reference image. A small loaf of healing bread with a tiny green sparkle. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G21. Sandık → `pickup_chest.png`
```
Same art style, palette and outline as the attached reference image. A small wooden treasure chest with gold trim, closed. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

## Çevre: zemin ve dekor (pakette yok)

Zemin için stil kartı **kullanılmıyor**. Bunun yerine kenarları birbirine uyan, döşenebilir bir doku isteniyor.

### G22. Orman zemini → `tile_ground.png`
```
Same art style, palette and outline as the attached reference image. Seamless tileable top-down dark forest floor texture, mossy dirt and short grass, 16-bit pixel art, muted low-contrast dark greens and browns, no objects, no characters, must tile perfectly on all four edges, square image, fills the entire image edge to edge, no border.
```

### G23. Çimen → `decor_grass.png`
```
Same art style, palette and outline as the attached reference image. A small tuft of dark grass, top-down. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G24. Kaya → `decor_rock.png`
```
Same art style, palette and outline as the attached reference image. A small mossy grey rock, top-down. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G25. Kemik yığını → `decor_bones.png`
```
Same art style, palette and outline as the attached reference image. A small pile of old bones and a skull on the ground, top-down. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G26. Ölü ağaç → `decor_tree.png`
```
Same art style, palette and outline as the attached reference image. A twisted dead tree with dark bare branches, side view, standing. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

### G27. Şamdan (kırılabilir) → `decor_candle.png`
```
Same art style, palette and outline as the attached reference image. A gothic iron candelabra with three lit candles, side view, standing. 16-bit pixel art game sprite, tiny chibi fantasy RPG style, bold pure black 1px outline, limited 32-color palette, no anti-aliasing, no blur, single centered subject filling most of the image, solid flat pure magenta (#FF00FF) background, no shadow on the background, no text, no border.
```

---

## Öncelik sırası

1. **Paketi indir** ve `assets/vendor/tiny_rpg/` klasörüne çıkart. Oyun en çok bununla değişir.
2. **G17–G19** (XP taşları) ve **G22–G24** (zemin)
3. **G5–G6** (efektler)
4. **G1–G4, G7–G16** (ikonlar): seviye atlama ekranını güzelleştirir
5. Geri kalanlar

## Kontrol listesi (her Gemini görseli için)
- [ ] Arka plan düz magenta mı? (damalı değil)
- [ ] Tek nesne var ve ortada mı?
- [ ] Görselde yazı ya da imza yok mu?
- [ ] Paketteki karakterlerin yanında uyumsuz durmuyor mu? (kalın siyah çizgi, chibi oranlar)
