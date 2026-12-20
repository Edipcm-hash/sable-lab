# Sable Lab vB-0.5 Beta (Courage) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.5-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.5-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız beşinci beta sürümü. Sable vB-0.5 Beta (Courage) ile eşzamanlı
yayınlanır. SL-128 v0.2 tasarımı ve KAT vektörleri değişmez; `sl128` crate sürümü
**0.2.2**'ye yükselir (uyumlu API eklemesi).

## 1. Yeni analiz API'si: indirgenmiş turlar için planlı çözme

- `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` eklendi.
- `decrypt_block_reduced` artık bu fonksiyonu çağırır; tek-atışlık davranış ve
  `rounds <= ROUNDS` kontrolü korunur.
- Aynı anahtarla birden çok indirgenmiş tur çözümünde `expand_key` sonucu yeniden
  kullanılarak anahtar programı genişletmesi önlenebilir; entegral/diferansiyel
  analiz araçları için kullanışlıdır.
- `sl128/tests/sl128.rs`: `reduced_decrypt_with_schedule_matches_one_shot` eklendi.
  64 rastgele blokta 0,1,2,3,4,7,8,16,31,32 tur için planlı ve tek-atışlık çözme
  sonuçları orijinal düz metinle karşılaştırılır.

## 2. Doğrulama durumu

- `sl128`: **16 test** (7 kütüphane + 9 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 3. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.5 Beta (Courage)`; git etiketi: `vB-0.5-beta`.
- **Courage** (Courage the Cowardly Dog) gerçek/popüler bir Cartoon Network
  karakteridir; takma ad hayran seçimidir, Cartoon Network/Warner Bros. Discovery ile
  ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  (Mordecai, Rigby, Darwin Watterson, Benson) tarihseldir.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable ana projesi vB-0.5 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.5-beta)
