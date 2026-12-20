# Sable Lab vB-0.4 Beta (Benson) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.4-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.4-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız dördüncü beta sürümü. Sable vB-0.4 Beta (Benson) ile eşzamanlı
yayınlanır. SL-128 v0.2 tasarımı, KAT vektörleri ve `sl128` crate sürümü (0.2.1)
değişmez.

## 1. Sürüm notları tek klasörde

- Tüm Lab sürüm notları artık [`release-notes/`](README.md) klasöründedir.
- Depo kökü sadeleşti; README ve sürüm notu bağlantıları yeni yola göre güncellendi.

## 2. Planlı çözme regresyon testi

- `sl128/tests/sl128.rs`: `scheduled_api_matches_one_shot_across_random_blocks` eklendi.
- Deterministik SplitMix64 akışıyla 256 rastgele blokta taban çizgisi ve hata:

  - `encrypt_block_with_schedule` → `encrypt_block` ile aynı ciphertext,
  - `decrypt_block_with_schedule` → `decrypt_block` ile aynı düz metin ve orijinal blok.

- Test sayısı **15** (7 kütüphane + 8 entegrasyon); KAT vektörleri 9/9 ve Python
  referansı 9/9 değişmeden korunur.
- Yeni API `decrypt_block_with_schedule` vB-0.3'te eklenmişti; bu sürüm davranışını
  rastgele bloklarla regresyon altına alır.

## 3. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.4 Beta (Benson)`; git etiketi: `vB-0.4-beta`.
- **Benson** (Regular Show) gerçek/popüler bir Cartoon Network karakteridir; takma ad
  hayran seçimidir, Cartoon Network/Warner Bros. Discovery ile ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki sürümler
  `vB-0.1-beta` (Mordecai), `vB-0.2-beta` (Rigby), `vB-0.3-beta` (Darwin Watterson)
  tarihseldir.

## 4. Doğrulama durumu

- `sl128`: 15 test (7 kütüphane + 8 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 5. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [sl128/examples/throughput.rs](../sl128/examples/throughput.rs)
- [Sable ana projesi vB-0.4 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.4-beta)
