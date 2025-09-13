VNA - это микросервис для авторизации.
Реализован на Rust. Работает как middleware для проверками авторизации перед запросами к основному сервису.

## Эндпоинты

- Авторизация
- Регистрация
- Смена пароля
- Проверка сессии/токена

### Доверие к микросервису

Как обеспечить доверия основного сервиса к микросервису?

### Стек

- Ядро с библиотеками: Rust
	- Движок: [tokio](https://docs.rs/tokio/latest/tokio)
	- Http-сервер: [axum](https://docs.rs/axum/latest/axum)(основа), [axum-server](https://docs.rs/axum-server/latest/axum_server)(TLS)
	- Криптография: [argon2](https://docs.rs/argon2/latest/argon2), [uuid](https://docs.rs/uuid/latest/uuid)
	- Типы данных: [serde_json](https://docs.rs/serde_json/latest/serde_json)
	- Логирование: [tracing](https://docs.rs/tracing/latest/tracing) *Возможно реализовать самостоятельно?*
	- Настройки: [rust-ini](https://docs.rs/rust-ini/latest/ini)
- БД
	- Кэширование: [memcached](https://github.com/memcached/memcached)
	- Хранение: [mongodb](https://github.com/mongodb/mongo) 

### Стек тестов

- Библиотеки для ядра
	- Http-клиент: [ureq](https://docs.rs/ureq/latest/ureq)