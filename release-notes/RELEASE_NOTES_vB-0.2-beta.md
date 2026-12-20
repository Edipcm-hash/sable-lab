# Sable Lab vB-0.2 Beta (Rigby) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.2-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.2-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız ikinci beta sürümü. Sable vB-0.2 Beta (Rigby) ile eşzamanlı yayınlanır.
SL-128 v0.2 tasarımı, KAT vektörleri ve `sl128` crate sürümü (0.2.0) değişmez.

## 1. Yeni: SL-128 blok throughput örneği

- `sl128/examples/throughput.rs`: 128 bitlik blok şifreleme/çözme hızını ölçer.
- Çalıştırma: `cd sl128` sonra `cargo run --release --offline --example throughput -- 1000000`.
- Ölçüm, her çağrıda anahtar programı genişletmesini de içerir; amaç göreli bir araştırma
  smoke'udur, kriptografik güvenlik veya üretim performansı iddiası değildir.
- `README` dosyalarında çalıştırma komutu ve dosya listesi güncellendi.

## 2. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.2 Beta (Rigby)`; git etiketi: `vB-0.2-beta`.
- Takma ad gerçek/popüler bir Cartoon Network karakteridir: **Rigby** (Regular Show);
  hayran seçimidir, Cartoon Network/Warner Bros. Discovery ile ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo adı: <https://github.com/Edipcm-hash/sable-lab>. Önceki sürüm `vB-0.1-beta`
  (Mordecai) tarihseldir.

## 3. Doğrulama durumu

- `sl128`: 14 test (7 kütüphane + 7 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [sl128/examples/throughput.rs](../sl128/examples/throughput.rs)
- [docs/ANALYSIS_v0.2.md](../docs/ANALYSIS_v0.2.md) / [docs/ANALYSIS_v0.2.en.md](../docs/ANALYSIS_v0.2.en.md)
- [Sable ana projesi vB-0.2 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.2-beta)
