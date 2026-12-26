# Bench

KDE Plasma 6 için proje masası. Projeni seç, Enter'a bas; editör, terminal, geliştirme sunucusu ve tarayıcı yerlerine oturur.

[English](README.md)

- Proje klasöründeki projeleri kendisi bulur, en son çalıştığını üste koyar.
- Türünü, dalını, commit bekleyen değişiklik sayısını gösterir. Depoya hiçbir şey yazmaz.
- Çalışan sunucuları hangi projeye ait olduğuyla birlikte gösterir; Bench'in açmadıkları da görünür.
- Tarayıcı, sunucu gerçekten cevap verince açılır. Sunucu düşerse günlüğü pencerede durur.
- **Bu yerleşimi hatırla:** pencereleri istediğin gibi diz, o proje hep öyle açılsın.
- İstersen her proje kendi sanal masaüstünde açılır.
- **Hepsini kapat** yalnız Bench'in açtığı pencereleri ve sunucuyu kapatır.

Terminalde açılınca çalışacak bir komut da yazabilirsin.

## Kurulum

```bash
./kur.sh
```

Wayland üzerinde Plasma 6 ve derlemek için Rust ister. Tanıdığı editörler: VS Code, VSCodium, Cursor, Antigravity, Zed, Kate. `./kaldir.sh` kaldırır.

## Testler

`cargo test -p bench-cekirdek` çekirdeği dener. `testler/oturum.sh` pencereleri görünmez bir KWin oturumunda gerçekten dizer; [Stash](https://github.com/oktayyavuz/stash)'teki `dene` yardımcısını ister.

## Lisans

[GPL-3.0](LICENSE)
