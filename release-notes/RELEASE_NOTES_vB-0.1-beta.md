# Sable Lab vB-0.1 Beta (Mordecai) — beta sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.1-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.1-beta`
**Durum:** **BETA — deneysel araştırma, üretim dışı; güvenlik iddiası yok.**

Sable Lab, Sable ana projesinden ayrılan bağımsız araştırma deposunun ilk beta
sürümüdür. Bu depo Sable üretim kodu değildir; Sable kütüphanesi ve CLI'ı buradaki
hiçbir kodu veya sonucu kullanmaz.

## 1. Bağımsız depo

- Depo: <https://github.com/Edipcm-hash/sable-lab>
- `lab/` alt ağacı, geçmişi korunarak bu deponun köküne taşındı.
- Yeni düzen: `sl128/`, `docs/`, `analysis/`, `reference/`, `vectors/`.
- Belgelerdeki `lab/` önekli yollar bu depoya göre güncellendi; Sable ana deposuna
  giden bağlantılar açık GitHub adresleri oldu.
- Sable ana deposunda `lab/` artık yoktur; ana depo CI'ı bu crate'i çalıştırmaz.

## 2. Bağımsız CI ve ilk sürüm

- `.github/workflows/ci.yml`: Rust format, clippy (`-D warnings`), `sl128` testleri
  (`cargo test --locked --offline`), Python referans doğrulaması ve bağlantı kontrolü.
- `scripts/check_links.py`: tüm Markdown dosyalarındaki göreli bağlantıları doğrular.
- `sl128` Rust crate sürümü **0.2.0** ve SL-128 **v0.2** tasarımı değişmedi; bu depo
  sürümü `vB-0.1-beta` paketleme/CI/sürüm etiketidir.
- KAT dosyaları ve referans uygulama aynı içerikle korunur.

## 3. Sınırlar

- **SL-128 deneysel bir araştırma şifresidir; güvenlik iddiası yoktur.**
- Bu depo bağımsız denetimden geçmemiştir; kriptanaliz başlangıç aşamasındadır.
- Araştırma sonuçları üretim Sable'a terfi etmez, gerçek sırları korumak için
  kullanılmaz.
- Sürüm etiketi Sable beta treniyle eşzamanlıdır (`vB-0.1-beta`), ancak depo kodu ve
  CI'ı Sable'dan bağımsızdır.

## 4. Kaynaklar

- [README.md](../README.md) / [README.en.md](../README.en.md)
- [sl128/](../sl128/) — SL-128 v0.2 Rust referansı
- [docs/ANALYSIS_v0.2.md](../docs/ANALYSIS_v0.2.md) / [docs/ANALYSIS_v0.2.en.md](../docs/ANALYSIS_v0.2.en.md)
- [Sable ana projesi](https://github.com/Edipcm-hash/sable)
