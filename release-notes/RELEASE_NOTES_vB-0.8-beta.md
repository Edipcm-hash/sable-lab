# Sable Lab vB-0.8 Beta (Edd) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.8-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.8-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız sekizinci beta sürümü. Sable vB-0.8 Beta (Edd) ile eşzamanlı
yayınlanır. SL-128 v0.2 tasarımı, KAT vektörleri ve `sl128` crate sürümü (0.2.2)
değişmez.

## 1. Anahtar programı determinizm regresyonu

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` testi
  eklendi.
- Aynı anahtar için `expand_key` iki çağrıda aynı `KeySchedule` sonucunu verir ve
  `round_keys` uzunluğu `ROUNDS` (32) olur.
- Test sayısı **19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9 ve KAT
  vektörleri değişmeden korunur.

## 2. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.8 Beta (Edd)`; git etiketi: `vB-0.8-beta`.
- **Edd** ("Double D", Ed, Edd n Eddy) gerçek/popüler bir Cartoon Network karakteridir;
  takma ad hayran seçimidir, Cartoon Network/Warner Bros. Discovery ile ortaklık/onay
  ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo, Ed) tarihseldir.

## 3. Doğrulama durumu

- `sl128`: **19 test** (7 kütüphane + 12 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable ana projesi vB-0.8 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.8-beta)
