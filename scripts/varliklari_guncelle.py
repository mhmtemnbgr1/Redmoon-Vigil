#!/usr/bin/env python3
"""Mevcut Pixlender çiftlerini kopyalar ve JSON'lardan sheets.rs üretir.

Kaynak verilmezse yalnız depodaki JSON'lardan tabloyu yeniden üretir.
Yeni varlık eklemez; eksik veya yarım kaynak çiftinde hiçbir şeyi kopyalamaz.
"""
import argparse
import json
from pathlib import Path
import shutil
import struct

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets/chars"
HEAD = """//! Karakter ve efekt sprite sayfalarının bilgileri (Pixlender JSON'larından üretildi).
//!
//! Üretim: `python3 scripts/varliklari_guncelle.py [DawnLike out klasörü]`.
//! Bu dosya elle düzenlenmez: `assets/chars` altındaki JSON'lardan üretilir.
//! Görseller: `assets/chars/<anahtar>.png`. Satır = yön, sütun = kare.

/// Bir sprite sayfası
pub struct SheetInfo {
    /// `assets/chars/` altındaki uzantısız yol
    pub key: &'static str,
    /// Bir karenin boyutu (piksel)
    pub frame: [u32; 2],
    /// Karenin sol üst köşesinden yerleştirme noktası (karakterde ayak, efektte merkez)
    pub pivot: [f32; 2],
    pub frames: u32,
    /// 8: right, front_right, front, front_left, left, back_left, back, back_right; 1: tek yön
    pub dirs: u32,
    /// Her karenin süresi (sn)
    pub durations: &'static [f32],
    pub looping: bool,
    /// Karakterin çizim boyu (piksel); ekrandaki ölçek buna göre hesaplanır
    pub res: f32,
    pub effect: bool,
}

"""


def number(value):
    return repr(float(value))


def validate(path, data):
    png = path.with_suffix(".png").read_bytes()
    if png[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"PNG değil: {path}")
    fw, fh = data["frame_size"]
    frames, dirs = data["frames"], len(data["directions"])
    if struct.unpack(">II", png[16:24]) != (fw * frames, fh * dirs):
        raise ValueError(f"PNG/JSON boyutu uyuşmuyor: {path}")
    if len(data["durations"]) != frames or any(d <= 0 for d in data["durations"]):
        raise ValueError(f"Geçersiz kare süreleri: {path}")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", nargs="?", type=Path, help="DawnLike out klasörü")
    args = parser.parse_args()
    paths = sorted(ASSETS.rglob("*.json"))
    pairs = []
    for path in paths:
        rel = path.relative_to(ASSETS)
        source = path
        if args.source:
            source = (args.source / rel.parts[1] / "anim" / path.name
                      if rel.parts[0] in ("kahramanlar", "bosslar", "dusmanlar")
                      else args.source / rel)
        data = validate(source, json.loads(source.read_text()))
        pairs.append((source, path, data))
    # Tüm kaynaklar doğrulandıktan sonra kopyala.
    if args.source:
        for source, path, _ in pairs:
            for suffix in (".png", ".json"):
                shutil.copyfile(source.with_suffix(suffix), path.with_suffix(suffix))
    rows = []
    for _, path, data in pairs:
        if data.get("kind") == "tile":
            continue  # Zemin JSON'u ground.rs tarafından doğrudan okunur.
        key = path.relative_to(ASSETS).with_suffix("").as_posix()
        fw, fh = data["frame_size"]
        px, py = map(number, data["pivot"])
        durations = ", ".join(map(number, data["durations"]))
        rows.append(
            f'    SheetInfo {{ key: "{key}", frame: [{fw}, {fh}], pivot: [{px}, {py}], '
            f'frames: {data["frames"]}, dirs: {len(data["directions"])}, durations: &[{durations}], '
            f'looping: {str(data["loop"]).lower()}, res: {number(data["resolution"])}, '
            f'effect: {str(data.get("kind") == "effect").lower()} }},'
        )
    tail = '''
];

/// Anahtarla sayfa bilgisini bulur
pub fn sheet(key: &str) -> &'static SheetInfo {
    SHEETS.iter().find(|s| s.key == key).unwrap_or_else(|| panic!("sprite sayfası yok: {key}"))
}
'''
    (ROOT / "src/sheets.rs").write_text(HEAD + "pub static SHEETS: &[SheetInfo] = &[\n" + "\n".join(rows) + tail)
    print(f"{len(pairs)} çift doğrulandı; {len(rows)} sheet üretildi.")


if __name__ == "__main__":
    main()
