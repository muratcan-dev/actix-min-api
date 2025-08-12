# Rust + Actix Web — Minimal REST API

Bu projede **Actix Web** kullanarak tek rota ve tek fonksiyon içeren **çok minimal** bir REST API oluşturuyoruz.  
Amaç, Rust’ta Actix Web ile rota tanımlama, handler fonksiyonu yazma ve `.env` dosyasından ayar okuma gibi **temel** kavramları öğrenmek.

## Amaç
- Actix Web ile REST API’nin temel iskeletini kurmak
- Tek bir GET rotası oluşturmak
- `.env` dosyasından `HOST` ve `PORT` bilgilerini almak
- Kodun en sade ve anlaşılır halini görmek

## Önkoşullar
- Rust (güncel stable toolchain)
- Cargo
- `.env` desteği için `dotenvy` kütüphanesi
- İnternet tarayıcısı veya `curl` gibi HTTP istemcisi

## Kurulum

### 1) Bağımlılıkları yükle
`Cargo.toml` içinde:
```toml
[dependencies]
actix-web = "4.9.0"
tokio = { version = "1.40", features = ["macros", "rt-multi-thread"] }
dotenvy = "0.15"
```

### 2) `.env` dosyası oluştur
Proje kökünde `.env.example` dosyasını `.env` olarak kopyala ve gerekirse düzenle:
```env
HOST=127.0.0.1
PORT=8080
```

## Çalıştırma
```bash
cargo run
```
Tarayıcıdan veya terminalden:
```bash
curl http://127.0.0.1:8080
```
çıktı:
```
Merhaba Actix!
```

## Yapı
```
.
├─ .env                 # Ortam değişkenleri
├─ Cargo.toml           # Bağımlılıklar
└─ src/
   └─ main.rs           # API kodu
```

## Sık Kullanılan Actix Web Kavramları
- **App** → Uygulamanın iç yapısı, rotalar ve middleware’ler burada tanımlanır.
- **HttpServer** → Uygulamayı çalıştıran sunucu, socket açar ve App’i kullanır.
- **service()** → Handler fonksiyonlarını uygulamaya ekler.
- **Responder** → Handler fonksiyonlarının dönebileceği tipler.
- **dotenvy** → `.env` dosyasından ortam değişkenlerini okur.

## Lisans
MIT
