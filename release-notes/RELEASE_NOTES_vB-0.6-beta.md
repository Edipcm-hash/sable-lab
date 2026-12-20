# Sable Lab vB-0.6 Beta (Bloo) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.6-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.6-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız altıncı beta sürümü. Sable vB-0.6 Beta (Bloo) ile eşzamanlı
yayınlanır. SL-128 v0.2 tasarımı, KAT vektörleri ve `sl128` crate sürümü (0.2.2)
değişmez.

## 1. Analiz API'si sınır regresyonu

- `sl128/tests/sl128.rs`: `reduced_decrypt_rejects_more_than_rounds` testi eklendi.
- `decrypt_block_reduced_with_schedule` çağrısı `rounds = ROUNDS + 1` ile
  reddedilir; `assert!(rounds <= ROUNDS)` ön koşulu `#[should_panic]` ile
  belgelenir ve regresyon altına alınır.
- Test sayısı **17** (7 kütüphane + 10 entegrasyon); Python referansı 9/9 ve KAT
  vektörleri değişmeden korunur.

## 2. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.6 Beta (Bloo)`; git etiketi: `vB-0.6-beta`.
- **Bloo** (Foster's Home for Imaginary Friends) gerçek/popüler bir Cartoon Network
  karakteridir; takma ad hayran seçimidir, Cartoon Network/Warner Bros. Discovery ile
  ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage) tarihseldir.

## 3. Doğrulama durumu

- `sl128`: **17 test** (7 kütüphane + 10 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable ana projesi vB-0.6 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.6-beta)
