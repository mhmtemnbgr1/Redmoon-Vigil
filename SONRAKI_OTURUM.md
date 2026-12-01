# Son güncelleme: 2026-12-01

Efekt ve dekor düzeltmeleri, 1. tur — `dis-oyun1-35` dalı. Push yapılmaz.

## Nerede kaldık

Karar: [0001 — Efekt ve dekor düzeltmeleri](docs/decisions/0001-efekt-ve-dekor-duzeltmeleri.md).

- [x] Kutsal Işık için kullanıcının seçtiği yeşil PNG/JSON kopyalandı; efekt yolu ve atlas kaydı güncellendi. Kullanılmayan altın sayfa kaldırıldı.
- [x] Işığı belirgin dekorun aynalanması kapatıldı. Ot ve kemik aynalanabilir.
- [x] İki kemik türünde kafatası ile çapraz kemik kaynak sayfadan ayrı sprite bölgeleri olarak çizilir. Bağımsız konum, sağ/sol sırası ve aynalama vardır; dönüş yoktur.
- [x] Liç'in düz mavi diski ayrı tehlike mesh'i olarak bulundu. Etkin opaklık %60 → %20, uyarı %13,75–20; sprite'ın altında kalır. Hasar yarıçapı ve yavaşlatma değişmedi. PNG/atlas uyuşmazlığı bulunmadı; 10:08 oyun karesi bu ortamda incelenemedi.
- [x] Buz kristali sabit 34×18, buz patlaması sabit 58×52 dünya pikseliyle (2×) çizilir. Kristal sekiz yön satırından seçilir, dönmez ve mermi ölçek nabzına katılmaz. Buz patlaması büyümez. Yıldırım değişmedi.
- Yeni bağımlılık eklenmedi.

## Doğrulama

- `cargo build --offline --release -j 2`: başarılı; ilk derleme 17 dk 3 sn, son kaynakla kontrol 46,01 sn. Mevcut 37 uyarı (deprecated API, kullanılmayan alan/işlev/import) sürüyor.
- `cargo test --offline -j 2`: başarılı; 6 test geçti, 0 başarısız. İlk test derlemesi 26m 14s; testlerin çalışması 0,01 sn.
- Efektlerin sekiz PNG yolu ve atlas kaydı doğrulandı; yeşil/buz PNG boyutları JSON ile uyumlu. Kemik bölme sınırları opak piksel kaybetmiyor. `git diff --check` temiz.
- Wayland ve X11 pencere soketleri sandbox tarafından reddediliyor (`Operation not permitted`). Oyun içi görüntü alınmadı; PM alacak. Kaynak sprite sayfaları görsel olarak incelendi.

## Sıradaki

1. **İş:** PM'in oyun içi görsel kontrolü. **Bitti:** Aşağıdaki anların görüntüleri onaylandı; varsa bulgular yeni düzeltme turuna aktarıldı.
2. **İş:** Yeni yıldırım sheet'i geldiğinde ayrı tur. **Bitti:** Yeni varlık ve ölçek gereksinimleri ayrıca uygulanıp kontrol edildi.

## Kullanıcıya sorulacaklar

Kod için açık soru yok. PM görsel geri bildirimi bekleniyor.

## Senin yapman gerekenler

- **Lanetli Orman:** Farklı ağaç ve kayaları aynı karede görüntüle; ışık solda kalmalı. Otun rastgele aynalanması sürebilir.
- **Sessiz Mezarlık ve Kızıl Zindan:** Birkaç kemik grubunu aynı karede görüntüle; kafatası sağda/ solda, aralıkları ve yükseklikleri değişmeli; parçalar dönmemeli.
- **Sessiz Mezarlık, Liç dövüşü (10:00 sonrası):** İlk buz nova saldırısında kristallerin sekiz yönde keskin ve sabit 2× kaldığına bak. Oyuncunun altında buz uyarısı açılınca 1,3 sn sonraki patlamayı, özellikle yaklaşık 10:07–10:10'u kaydet. Daire sprite'ın altında soluk görünmeli; sprite söndükten sonra kalan alan %20 opaklıkta olmalı. Gerçek saldırı anı Liç'in zamanlayıcısına bağlıdır.
- **Herhangi bir bölüm:** Kutsal bomba alındığı an yeşil halkayı yakala. Bu dalda `Fx::Holy` isteği `pickups::powers` içindeki kutsal bombadan geliyor; Rahip seçmek tek başına bu efekti tetiklemez.
- Hızlı Liç kontrolü için mevcut otomatik test modu kullanılabilir (proje kökünden):

```sh
VAMPIR_TEST=target/pm-goruntu-mezarlik VAMPIR_STAGE=1 VAMPIR_BOSS=1 VAMPIR_LEN=20 VAMPIR_SPEED=1 ./target/release/redmoon-vigil
```

Bu mod menüleri geçer, saati boss'tan 6 sn öncesine alır ve beş oyun görüntüsü kaydeder. Kısa patlamayı kaçırırsa video veya elle görüntü al.

## Başlangıç promptu

`SONRAKI_OTURUM.md` ve 0001 karar notunu oku. `dis-oyun1-35` dalında efekt/dekor 1. turunun PM görüntülerini değerlendir. Geri bildirim: <geri bildirim>. Yıldırıma yeni sheet gelmeden dokunma. Yalnız bu worktree'de çalış; cargo komutları --offline olsun. Push yapma, hook atlama, dal silme; commit mesajı tek satır Türkçe ve imzasız olsun.
