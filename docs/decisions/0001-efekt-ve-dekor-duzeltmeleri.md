# 0001: Efekt ve dekor düzeltmeleri, 1. tur

- **Tarih:** 2026-12-01
- **Durum:** Kabul edildi; sanatçı bulguları ve kullanıcının yeşil Kutsal Işık seçimi (B).

## Bağlam

Rastgele aynalama soldan aydınlatılan dekorun ışığını ters çeviriyordu. Kemik ve kafatasının aynı sayfada sabit durması tekrar eden damga görünümü oluşturuyordu. Liç'in buz alanı dokusuz mavi disk olarak algılanıyordu.

## Kararlar

1. `Fx::Holy` yeşil sayfayı kullanır; PNG, JSON ve `sheets.rs` atlas kaydı birlikte değiştirilir. Kullanılmayan altın sayfa kaldırılır.
2. `Piece::insert` yalnızca ot, uzun ot ve kemik için aynalamaya izin verir. Büyük DawnLike dekor da aynalanmaz. Kayalar küçük dekor listesinde olsa bile ışık yönünü korur.
3. Kemik sayfaları şeffaf sütunlardan iki ayrı sprite bölgesine ayrılır. Kafatası ve çapraz kemik bağımsız aynalanır; sağ/sol sırası ve konumu piksel ızgarasında rastgele değişir. Dönüş uygulanmaz. İkisi aynı dekor kökünün çocuğudur; dünya sarılırken birlikte taşınır.
4. Buz kristali ve buz patlaması sheet pikseli başına tam 2 dünya pikseliyle çizilir (`ground::SCALE`). Patlama hasar alanı çapına göre büyütülmez ve ömrü boyunca ölçeği değişmez. Kristalde en yakın 45° yön satırı seçilir; sprite döndürülmez. `enemy::move_bolts` içindeki ±%12 ölçek nabzı buz kristalinde kapatılır. Yıldırımın çizim yolu korunur.
5. Buz tehlike göstergesinin uyarı opaklığı %13,75–20; etkin opaklığı %20 olur. Gösterge z=2, patlama sprite'ı z=9,5 katmanındadır. Hasar yarıçapı ve yavaşlatma değişmez.

## Bulgular ve ölçümler

- Liç'in üçüncü saldırısı 90 dünya pikseli yarıçapında, 1,3 sn hazırlanan ve 1,2 sn etkin kalan bir `Circle` mesh oluşturuyor. Önceden etkin opaklık %60 idi; sprite 0,45 sn sonra kaybolunca daire tek başına kalıyordu. Kayıt/görsel incelenmediği için 10:08 karesinin kesin teşhisi değil, kod yolunda bulunan neden budur.
- Buz patlamasının PNG yolu ve atlası geçerli: 203×26 PNG, 29×26 kare, 7 kare, tek yön. Eksik dosya veya atlas uyuşmazlığı bulunmadı.
- Önce patlama en fazla 4× sheet ölçeğine yuvarlanıyor, ayrıca `Transform` ile 0,7–1,2× büyüyordu; şimdi 58×52 dünya pikselinde sabit kalır.
- Kristal 17×9 kareden 34×18 dünya pikselinde çizilir. PNG 102×72, 6 kare ve 8 yönle uyumludur.
- İki kemik sayfasının bölünmesi opak piksel kaybetmez; kaynak PNG'ler değişmez.

## Testler

- Regresyonlar: sekiz yönde dönüşsüz kristal ve uçuş boyunca sabit ölçek; farklı hasar alanı boylarında ve zamanlarda sabit patlama; Liç alanından patlama mesajı, etkin hasar alanı ve %20 opaklık; ışıklı dekorun aynalanmaması; iki kemik türünde bağımsız konum, sıra ve aynalama.
- `cargo build --offline --release -j 2` başarılı (ilk 17 dk 3 sn; son kaynakla kontrol 46,01 sn). `cargo test --offline -j 2` başarılı: 6 test, 0 başarısız; ilk test derlemesi 26m 14s, çalışma 0,01 sn.

## Açık kalan

PM oyun içinde renk, ışık yönü, kemik çeşitliliği ve Liç saldırısının okunabilirliğini ekran görüntüsüyle onaylayacak. Yıldırım yeni sheet geldikten sonra ayrı turda ele alınacak.
