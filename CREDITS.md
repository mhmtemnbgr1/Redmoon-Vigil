# Redmoon Vigil — Krediler / Credits

Oyunun krediler ekranında (ana menü veya ölüm ekranında **C**) bu liste gösterilir.

## Görsel

- **DawnLike – 16x16 Universal Rogue-like tileset v1.81**
  by **DragonDePlatino**, palette by **DawnBringer** — licensed **CC-BY 4.0**
  https://opengameart.org/content/dawnlike-16x16-universal-rogue-like-tileset-v181
  - **Lisans koşulu: isim vermek zorunlu** (krediler ekranında yapılıyor).
  - Yazarın ricası: `Characters/Reptile*.png` içindeki "Platino" sprite'ı oyunda gizli bir sürpriz olarak bulunmalı.
    ✅ Yapıldı: bkz. `src/secret.rs`. (Nasıl çıktığını oyuncuya söylemiyoruz.)
- **Free VFX Asset Pack** — CC0
  https://opengameart.org/content/free-vfx-asset-pack
- **Karakter ve efekt sprite'ları** (`assets/chars`): kahramanlar, düşmanlar, bosslar, ok / ateş topu /
  karanlık mermi / ateş patlaması. Bu oyun için Pixlender ile üretildi; DawnLike tarzında, ondan görsel kopyalanmadı.
  - Palet: **DawnBringer 16** (DawnBringer)
  - Animasyonlar: **Quaternius – Universal Animation Library** — CC0

- **Movix efektleri ve Vampir Kontu** (patlama, şimşek, buz oku, şifa; `assets/chars`): bu oyun için
  Movix ile üretildi. Palet: DawnBringer 16.
- **Çevre nesneleri** (`assets/props`; orman, mezarlık, zindan): bu oyun için Movix ile üretildi.
  Zemin dokuları oyun açılırken kodla çizilir (`src/ground.rs`).
- **Kızıl Ejderha, Örümcek Ana, Taş Golem** (`assets/chars/bosslar`): Movix ile 2 boyutlu piksel çizim
  olarak üretildi (tek yön; sola yürürken aynalanır).

## Font

- **Pixelify Sans** — The Pixelify Sans Project Authors — **SIL Open Font License 1.1**
  https://github.com/eifetx/Pixelify-Sans
  Ücretsiz, ticari kullanım serbest. Tek koşul: lisans metni (`assets/fonts/PixelifySans-OFL.txt`) oyunla birlikte dağıtılmalı.
  Neden gerekli: Bevy'nin varsayılan fontunda Türkçe karakterler (ş, ğ, ı, İ, ç, ö, ü) yok; CC0 piksel fontların hiçbirinde de yoktu.

## Ses

- **Redmoon efektleri, boss müziği, zafer ve yenilgi cıngılları** (`assets/audio/sfx/redmoon`,
  `assets/audio/music/redmoon`): bu oyun için Movix ile sentezlendi.

- **8-bit Sound Effect Pack** (Game SFX by Owlish Media) — CC0
  https://opengameart.org/content/8-bit-sound-effect-pack

## Müzik

- **Chiptune Battle Music** — CC0 — https://opengameart.org/content/chiptune-battle-music
- **Chipped Urgency** — CC0 — https://opengameart.org/content/chipped-urgency
- **8 bit battle loop** — CC0 — https://opengameart.org/content/8-bit-battle-loop
- **Level & Battle Theme Loops** (muBossFight) — CC0 — https://opengameart.org/content/level-battle-theme-loops
- **Dark Forest Theme** (cynicmusic, pixelsphere.org) — CC0 — https://opengameart.org/content/dark-forest-theme — hikaye müziği

CC0 olanlar için isim vermek zorunlu değil; teşekkür olarak listeleniyor.
