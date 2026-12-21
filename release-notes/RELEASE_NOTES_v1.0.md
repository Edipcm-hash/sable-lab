# Sable Lab v1.0 Stable Untested — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.0.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `v1.0.0`
**Durum:** **Stable Untested — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın v1.0 sürümü. Sable v1.0 Stable Untested ile aynı gün ve aynı `v1.0.0`
etiketiyle yayınlanır. Bu sürümde yeni özellik, API veya test değişikliği yoktur;
yalnızca sürüm adı, belgeler ve sürüm notları güncellenmiştir. SL-128 v0.2 tasarımı,
KAT vektörleri ve `sl128` crate sürümü (0.2.2) değişmez.

## 1. Kapsam

- Yeni özellik, API veya test değişikliği yoktur.
- Lab test sayısı **19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9.
- Önceki vB-0.8 regresyonu (`key_schedule_is_deterministic_and_has_round_keys`) korunur.
- "Stable" bu araştırma crate'inin olgunluk/süreklilik hedefi değildir; **dış bağımsız
  güvenlik denetimi yoktur** ve üretimde kullanılamaz.

## 2. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab v1.0 Stable Untested`; git etiketi: `v1.0.0`.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo, Ed, Edd, Johnny Bravo)
  tarihseldir.

## 3. Doğrulama durumu

- `sl128`: **19 test** (7 kütüphane + 12 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; güvenlik iddiası ve üretim kullanımı yoktur.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable ana projesi v1.0 Stable Untested](https://github.com/Edipcm-hash/sable/releases/tag/v1.0.0)
