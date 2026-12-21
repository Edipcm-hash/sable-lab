# Sable Lab vB-0.9 Beta (Johnny Bravo) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.9-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.9-beta`
**Durum:** **BETA / sürüm adayı — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab'ın bağımsız **dokuzuncu ve son beta** sürümü. Sable vB-0.9 Beta (Johnny Bravo)
ile eşzamanlı yayınlanır. Bu sürümde yeni özellik veya test değişikliği yoktur;
yalnızca sürüm adı, belgeler ve sürüm notları güncellenmiştir. SL-128 v0.2 tasarımı,
KAT vektörleri ve `sl128` crate sürümü (0.2.2) değişmez.

## 1. Kapsam

- Yeni özellik, API veya test değişikliği yok: sürüm adayı dondurma sürümü.
- Lab test sayısı **19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9.
- Önceki vB-0.8 testi (`key_schedule_is_deterministic_and_has_round_keys`) korunur.
- SL-128 hâlâ deneysel araştırma şifresidir; **güvenlik iddiası yoktur** ve üretimde
  kullanılmaz.

## 2. Sürüm ve bağımsızlık

- Görünen ad: `Sable Lab vB-0.9 Beta (Johnny Bravo)`; git etiketi: `vB-0.9-beta`.
- **Johnny Bravo** gerçek/popüler bir Cartoon Network karakteridir; takma ad hayran
  seçimidir, Cartoon Network/Warner Bros. Discovery ile ortaklık/onay ima etmez.
- Depo Sable ana projesinden bağımsızdır; Sable kodu/CLI'ı Lab'a bağımlı değildir.
- Depo: <https://github.com/Edipcm-hash/sable-lab>. Önceki beta sürümleri
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo, Ed, Edd) tarihseldir.

## 3. Doğrulama durumu

- `sl128`: **19 test** (7 kütüphane + 12 entegrasyon).
- Python referansı: 9 vektör doğrulanır.
- CI: fmt, clippy, `cargo test --locked --offline`, Python referansı, bağlantı kontrolü.
- Yeni özellik eklenmedi; CI ve bağımlılık yapılandırması değişmedi.

## 4. v1.0 ve sonrası

- vB-0.9 son beta/sürüm adayıdır; **v1.0 otomatik olarak yayınlanmaz**.
- v1.0 giriş kapısı ve açık maddeler Sable ana projesindeki
  `docs/ROADMAP_v1.0_STABLE_UNTESTED.md`/`.en.md` belgesinde değerlendirilir.
- SL-128 için bağımsız inceleme/denetim yoktur; araştırma durumu değişmemiştir.

## 5. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [release-notes/README.md](README.md) — sürüm notları indeksi
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable ana projesi vB-0.9 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.9-beta)
