<div align="center">
  <img src="assets/logo.png" alt="yViewer logosu" width="96" height="96">
  <h1>yViewer</h1>
  <p>Windows için Rust ile yazılmış, tarayıcıdan kullanılan özel ağ uzak masaüstü uygulaması.</p>
  <p><a href="README.md">English</a> · <a href="#hızlı-başlangıç">Hızlı başlangıç</a> · <a href="#nasıl-çalışır">Nasıl çalışır</a></p>
</div>

## Özellikler

| Özellik | Açıklama |
| --- | --- |
| Ekran ve kontrol | Canlı görüntü, fare, klavye, monitör seçimi, yakınlaştırma ve gezdirme |
| Ses | Görüntüleyicide ayrıca açılan sistem sesi aktarımı |
| Dosyalar | 100 MB'a kadar yükleme ve hostun aktarım klasöründen indirme |
| Pano | İstek üzerine metin okuma ve gönderme |
| Wake-on-LAN | Sürekli açık ikinci Windows cihazı üzerinden uyandırma paketi |
| Diller | Masaüstü uygulamasında ve tarayıcı sayfalarında Türkçe/İngilizce |
| Erişim | Rastgele 128 bit bağlantı anahtarı; hesap veya bulut servisi yok |

## Hızlı başlangıç

1. Releases bölümünden `yViewer-Setup-windows-x64.exe` dosyasını indirip kontrol edeceğin Windows 10/11 bilgisayarda çalıştır. Kurulum masaüstü ve Başlat menüsü kısayollarını oluşturur. Taşınabilir `yViewer.exe` de sunulur.
2. İlk açılıştaki üç adımlık tanıtımı geç ve **Paylaşımı başlat** düğmesine bas.
3. Bağlantıyı kopyala; aynı özel ağdaki başka bir cihazın tarayıcısında aç. Windows sorarsa güvenlik duvarında yalnızca **Özel ağlar** için izin ver.
4. Klavye ve fareyi kullanmak için uzak ekrana tıkla. Araç çubuğundan ses, dosya, pano, monitör, kalite ve yakınlaştırma ayarlarına eriş.

Paylaşımı durdurmak veya hostu kapatmak erişimi sonlandırır. Adres yanlış kişiye gittiyse **Ayarlar** bölümünde anahtarı yenile. Anahtar URL'nin parçasıdır; bağlantının tamamını gizli tut.

Uygulamayı **masaüstündeki yViewer kısayolundan** veya **Başlat menüsünden** aç. Kaldırmak için Windows **Ayarlar → Uygulamalar → Yüklü uygulamalar → yViewer → Kaldır** yolunu kullan. Kullanıcı ayarları ve alınan dosyalar ayrıca `%LOCALAPPDATA%\yViewer` konumundadır.

### Farklı ağlardan bağlantı

İki cihaza Tailscale kurup aynı tailnet'e katıl. Hostta yViewer çalışırken Tailscale Serve ile özel HTTPS adresi oluşturabilirsin:

```powershell
tailscale serve --bg --https=443 http://127.0.0.1:7443
```

Tailscale'in verdiği `https://...ts.net` adresinin sonuna yViewer'daki `/?key=...` bölümünü ekle. Ayrıntılar için [Tailscale Serve belgesi](https://tailscale.com/docs/reference/tailscale-cli/serve). Yerel HTTP portunu doğrudan internete açma.

### Kapalı bilgisayarı uyandırma

Hedef PC kapalıyken yViewer çalışamaz. Aynı ağda **sürekli açık ikinci bir Windows cihazı** gerekir. Bu cihazda `yViewer.exe --relay` çalıştır, hedef MAC ve yayın adresini gir, sonra aracıyı başlat. Aracının bağlantısı yalnızca uyandırma sayfasını açar; kendi ekranını veya dosyalarını paylaşmaz.

Hedef bilgisayarın BIOS/UEFI ve ağ kartında Wake-on-LAN açık olmalıdır. Paketin gönderilmesi bilgisayarın açıldığını garanti etmez.

## Nasıl çalışır

Yerel uygulama **Rust + egui/eframe** ile yazıldı. **Axum**, gömülü HTML/CSS/JavaScript arayüzünü ve WebSocket bağlantılarını sunar. Host ekranı Windows Graphics Capture ile yakalar, değişen kareleri `jpeg-encoder` ile JPEG'e çevirir ve en yeni kareyi WebSocket üzerinden gönderir. GPU yakalama açılamazsa `screenshots` ve `libjpeg-turbo-rs` ile GDI yedeğine geçer. Tarayıcı fare ve klavye olaylarını geri iletir; **Enigo** bunları Windows'a uygular. İsteğe bağlı ses **WASAPI loopback** ile yakalanıp 32 kHz mono PCM16 olarak tarayıcının Web Audio API'sinde çalınır. Dosya ve pano işlemleri ayrı, anahtar korumalı HTTP uçları kullanır. Ayarlar `%LOCALAPPDATA%\yViewer\settings-rust.json` dosyasındadır.

Windows Graphics Capture kullanılabildiğinde yakalama değişime bağlıdır: sabit ekranda az kare üretilir, değişiklik olduğunda yeni kare gönderilir. JPEG/WebSocket yolu **H.264/WebRTC değildir**; hız çözünürlük, ağ, işlemci ve hareket miktarına bağlıdır. GDI yedeğinin geliştirme bilgisayarındaki yerel ölçümü dengeli modda yaklaşık 20 FPS'tir; bu garanti veya sıfır gecikme iddiası değildir.

## Derleme ve test

[Rust araç zinciri](https://rustup.rs/) ve Windows C++ derleme araçlarıyla:

```powershell
cargo build --release
```

Taşınabilir ZIP ve Windows kurulum dosyasını üretmek için [Inno Setup 6](https://jrsoftware.org/isinfo.php) kurup `scripts\package.ps1` çalıştır. `installer.iss` kullanıcı hesabına yönetici yetkisi gerektirmeden kurulum yapar.

EXE `target\release\yviewer.exe` konumuna çıkar. Yerel bağlantı testleri için uygulamayı `--headless` ile başlatıp şu komutları kullan:

```powershell
node tests/smoke.mjs
node tests/audio.mjs
node tests/perf.mjs 1
```

Uyandırma modu için `--relay --headless` ile `tests/relay.mjs` kullanılabilir. `--autostart`, uygulama açılınca paylaşımı başlatır. Masaüstü ayarları, Windows oturumu açılınca çalışmayı kaydedebilir.

## Güvenlik ve sınırlar

- Sunucu yalnızca loopback ve bulunan özel IPv4 adreslerine bağlanır. Rastgele 128 bit anahtar her HTTP/WebSocket isteğinde kontrol edilir. Tarayıcı anahtarı sekme oturumunda saklayıp adres çubuğundan kaldırır.
- Doğrudan LAN bağlantısı **şifrelenmemiş HTTP** kullanır. Güvenilir ağ veya Tailscale Serve gibi özel HTTPS tüneli kullan. 7443 portunu doğrudan internete yönlendirme.
- Yerel ayar dosyasında anahtar düz metin olarak bulunur; aynı Windows hesabına erişen biri onu okuyabilir.
- Windows kilit ekranı, UAC güvenli masaüstü, Ctrl+Alt+Del ve oturum açılmadan önce erişim desteklenmez.
- Ses varsayılan çıkış aygıtının tamamını aktarır. Wake-on-LAN uygun donanım ve sürekli açık aracı gerektirir.
- Kare hızı ve gecikme bilgisayara, ağa, tarayıcıya ve kalite ayarına bağlıdır; gerçek anlamda sıfır gecikme mümkün değildir.
