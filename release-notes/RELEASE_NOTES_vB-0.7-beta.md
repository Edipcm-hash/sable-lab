# Sable Lab vB-0.7 Beta (Ed) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.7-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.7-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız yedinci beta sürümü. Sable vB-0.7 Beta (Ed) ile eşzamanlı
yayınlanır. SL-128 v0.2 tasarımı, KAT vektörleri ve `sl128` crate sürümü (0.2.2)
değişmez.

## 1. Bayt kodekleri regresyonu

- `sl128/tests/sl128.rs`: `byte_codecs_roundtrip_and_use_little_endian_words` testi
  eklendi.
- 16 baytlık blok ve 32 baytlık anahtar kodlamasının küçük-endian kelime düzenini,
  `block_from_bytes`/`block_to_bytes` ve `key_from_bytes`/`key_to_bytes` gidiş-dönüşünü
  doğrular.
- Test sayısı **18** (7 kütüphane + 11 entegrasyon); Python referansı 9/9 ve KAT
  vektörleri değişmeden korunur.

## 2. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.7 Beta (Ed)`; git etiketi: `vB-0.7-beta`.
- **Ed** (Ed, Edd n Eddy) gerçek/popüler bir Cartoon Network karakteridir; takma ad
  hayran seçimidir, Cartoon Network/Warner Bros. Discovery ile ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo) tarihseldir.

## 3. Doğrulama durumu

- `sl128`: **18 test** (7 kütüphane + 11 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable ana projesi vB-0.7 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.7-beta)
