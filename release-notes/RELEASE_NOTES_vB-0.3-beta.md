# Sable Lab vB-0.3 Beta (Darwin Watterson) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.3-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.3-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız üçüncü beta sürümü. Sable vB-0.3 Beta ile eşzamanlı yayınlanır.
SL-128 v0.2 tasarımı ve KAT vektörleri değişmez; `sl128` crate sürümü **0.2.1**'e
yükselir (yeni API, uyumlu ekleme).

## 1. Yeni API: önceden hesaplanan anahtar programıyla çözme

- `decrypt_block_with_schedule(cipher, &schedule)` eklendi.
- `decrypt_block` artık bu fonksiyonu çağırır; tek-atışlık API davranışı değişmez.
- Aynı anahtarla çok blok çözerken `expand_key` sonucu yeniden kullanılarak anahtar
  programı genişletmesi her blokta tekrarlanmaz.
- Mevcut 9 KAT vektörü hem tek-atışlık hem planlı çözme yoluyla doğrulanır; test
  sayısı 14'te kalır.

## 2. Throughput örneği güncellendi

- `sl128/examples/throughput.rs` artık iki ölçümü birlikte raporlar:
  - one-shot (`encrypt_block`/`decrypt_block`, her çağrıda anahtar programı genişletir),
  - önceden hesaplanmış anahtar programı (`*_with_schedule`).
- Çalıştırma: `cd sl128` sonra
  `cargo run --release --offline --example throughput -- 1000000`.
- Amaç göreli araştırma smoke'udur; güvenlik veya üretim performansı iddiası değildir.

## 3. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.3 Beta (Darwin Watterson)`; git etiketi: `vB-0.3-beta`.
- Takma ad gerçek/popüler bir Cartoon Network karakteridir: **Darwin Watterson**
  (The Amazing World of Gumball); hayran seçimidir, Cartoon Network/Warner Bros.
  Discovery ile ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo adı: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  `vB-0.1-beta` (Mordecai) ve `vB-0.2-beta` (Rigby) tarihseldir.

## 4. Doğrulama durumu

- `sl128`: 14 test (7 kütüphane + 7 entegrasyon); Cargo sürümü 0.2.1.
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 5. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [sl128/examples/throughput.rs](../sl128/examples/throughput.rs)
- [docs/ANALYSIS_v0.2.md](../docs/ANALYSIS_v0.2.md) / [docs/ANALYSIS_v0.2.en.md](../docs/ANALYSIS_v0.2.en.md)
- [Sable ana projesi vB-0.3 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.3-beta)
