---
navTitle: "Runtime API"
---

# Runtime API DADL

`dadl-runtime` — это HTTP-рантайм поверх DADL Data Engine. Он загружает и анализирует
модель DADL, синхронизирует её схему с `StoragePort`, предоставляет CRUD-, списочные и
query-эндпоинты и прикрепляет вычисленные computed-поля к ответам с записями.

## Крейты и связывание

- Библиотечный крейт `dadl-runtime` (`Runtime`, `RuntimeOptions`, `RuntimeError`, `router`)
  работает с любым `StoragePort` (in-memory для тестов, PostgreSQL для реальных запусков).
- Бинарник `dadl-runtime` подключается к PostgreSQL через `dadl-data-postgres` с
  пулируемым менеджером соединений с настраиваемыми параметрами переподключения/повторов и
  TLS (`PostgresOptions`) и обслуживает роутер axum.
- `Runtime` владеет базовым `StoragePort` за мьютексом, который используется для открытия
  сессий на каждый запрос, когда адаптер поддерживает `open_session()` (PostgreSQL
  клонирует свой пул/метаданные приложения в независимую сессию со своей транзакцией),
  поэтому HTTP-запросы выполняются конкурентно в пределах лимитов пула; адаптеры без
  сессий (`InMemoryStorage`) откатываются к эксклюзивному заблокированному базовому
  хранилищу. Мутирующие эндпоинты работают внутри
  `begin_transaction`/`commit_transaction` (откат при ошибке). Адаптер PostgreSQL
  пулирует соединения и переподключается после разрыва соединений в рамках сессии.
- Вычисляемые выражения для каждой сущности компилируются с помощью `dadl-expressions` и
  упорядочиваются с помощью `DependencyGraph` из `dadl-dependencies` при запуске.

## Использование бинарника

```bash
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000
```

Флаги:

| Флаг | Значение |
|---|---|
| `--model <path>` | Обязательная модель DADL в формате `.yaml`, `.yml` или `.json` |
| `--database-url <url>` | Обязательный URL подключения к PostgreSQL |
| `--app-id <id>` | Идентификатор приложения в хранилище; по умолчанию `model.application.id` и должен с ним совпадать |
| `--bind <addr>` | Адрес привязки HTTP, по умолчанию `127.0.0.1:3000` |
| `--allow-destructive` | Разрешает деструктивные изменения схемы при запуске |
| `--web-dir <dir>` | Обслуживать собранные веб-ассеты (страница 404 при наличии, иначе fallback SPA) |
| `--token-secret <secret>` | Включает аутентификацию по подписанному bearer-токену (env `DADL_AUTH_SECRET`) |
| `--dev-endpoints` | Включает локальные эндпоинты `/api/dev/*` (по умолчанию отключены) |
| `--dev-token <token>` | Требует bearer-токен на `/api/dev/*` (env `DADL_DEV_TOKEN`) |
| `--cors-origin <origin>` | Разрешённый CORS-origin (можно повторять; env `DADL_CORS_ORIGINS` — список через запятую) |
| `--rate-limit-rps <n>` | Ограничение частоты запросов в секунду (`0`/не задано — отключено) |
| `--rate-limit-per-ip` | Использовать независимые token-bucket'ы на каждый IP клиента вместо одного глобального |
| `--rate-limit-shared` | Использовать общие token-bucket'ы на базе PostgreSQL между экземплярами рантайма (env `DADL_RATE_LIMIT_SHARED`; требует `--rate-limit-rps` и PostgreSQL) |
| `--tls-cert <pem>` | Необязательная цепочка сертификатов PEM для завершения HTTPS (env `DADL_TLS_CERT`; требует `--tls-key`) |
| `--tls-key <pem>` | Необязательный приватный ключ PKCS#8 в PEM для `--tls-cert` (env `DADL_TLS_KEY`) |
| `--audit-retention-days <n>` | Удалять строки аудита workflow старше `n` дней при запуске и периодически (env `DADL_AUDIT_RETENTION_DAYS`; не задано — отключено) |
| `--audit-retention-interval-seconds <n>` | Интервал периодической очистки аудита в секундах, по умолчанию `3600`; `0` отключает периодические запуски (env `DADL_AUDIT_RETENTION_INTERVAL_SECONDS`) |
| `--token-ttl-seconds <n>` | Время жизни access-токена, возвращаемого при refresh (по умолчанию `3600`; env `DADL_TOKEN_TTL_SECONDS`) |
| `--refresh-ttl-seconds <n>` | Время жизни refresh-токена (по умолчанию `86400`; env `DADL_REFRESH_TTL_SECONDS`) |
| `--revoked-token <value>` | Статический отозванный bearer-токен или `jti` (можно повторять; env `DADL_AUTH_REVOKED_TOKENS` — список через запятую) |
| `--oidc-jwks-file <path>` | Локальный JSON-файл JWKS для проверки OIDC RS256 bearer-токенов (env `DADL_OIDC_JWKS_FILE`) |
| `--oidc-jwks-url <url>` | Удалённый URL JWKS, загружаемый по HTTP(S) (env `DADL_OIDC_JWKS_URL`) |
| `--oidc-discovery-url <url>` | URL документа OIDC discovery, из которого определяются `jwks_uri` и проверяется `issuer` (env `DADL_OIDC_DISCOVERY_URL`) |
| `--oidc-jwks-cache-seconds <n>` | TTL кэша удалённого JWKS в секундах, по умолчанию `300`; `0` отключает кэширование (env `DADL_OIDC_JWKS_CACHE_SECONDS`) |
| `--oidc-issuer <iss>` | Ожидаемый claim OIDC `iss` (env `DADL_OIDC_ISSUER`) |
| `--oidc-audience <aud>` | Ожидаемый claim OIDC `aud` (env `DADL_OIDC_AUDIENCE`) |
| `--oidc-client-id <id>` | Публичный OIDC client id, включающий hosted-вход по authorization code (env `DADL_OIDC_CLIENT_ID`) |
| `--oidc-client-secret <secret>` | Необязательный секрет конфиденциального клиента, используемый только на сервере для обмена кода (env `DADL_OIDC_CLIENT_SECRET`) |
| `--oidc-redirect-uri <uri>` | Зарегистрированный OIDC redirect URI, возвращающий на callback веб-рантайма (env `DADL_OIDC_REDIRECT_URI`) |
| `--oidc-scopes <scopes>` | OIDC scopes через пробел (по умолчанию `openid profile email`; env `DADL_OIDC_SCOPES`) |
| `--oidc-authorization-endpoint <url>` | Явный OIDC authorization endpoint (иначе из discovery; env `DADL_OIDC_AUTHORIZATION_ENDPOINT`) |
| `--oidc-token-endpoint <url>` | Явный OIDC token endpoint (иначе из discovery; env `DADL_OIDC_TOKEN_ENDPOINT`) |
| `--database-pool-size <n>` | Размер пула PostgreSQL, по умолчанию `8` (`1..=64`; env `DADL_DATABASE_POOL_SIZE`) |
| `--database-connect-timeout-seconds <n>` | Таймаут подключения/создания/получения соединения в секундах, по умолчанию `10` (`1..=300`; env `DADL_DATABASE_CONNECT_TIMEOUT_SECONDS`) |
| `--database-connect-retries <n>` | Повторы подключения при запуске, по умолчанию `3` (`0..=20`; env `DADL_DATABASE_CONNECT_RETRIES`) |
| `--database-tls-mode <mode>` | `disable` (по умолчанию), `require` или `verify-full` (env `DADL_DATABASE_TLS_MODE`) |
| `--database-ca-cert <path>` | Необязательный PEM-сертификат CA только для `verify-full` (env `DADL_DATABASE_CA_CERT`) |
| `--watch-model` | Отслеживать файл `--model` и горячо перезагружать состояние схемы/computed при корректных изменениях (env `DADL_WATCH_MODEL`) |
| `--watch-model-interval-seconds <n>` | Интервал опроса наблюдателя модели в секундах, по умолчанию `1` (env `DADL_WATCH_MODEL_INTERVAL_SECONDS`) |

Сам бинарник рантайма применяет миграции при запуске; используйте
`dadl migrate <model>` (см. `docs/devtools.md`) для предварительного просмотра/применения
планов с флагами `--dry-run`, `--allow-destructive` и повторяемым
`--backfill entity.field=value`. Пользователи библиотеки могут передать
`RuntimeOptions.backfills` (`BTreeMap<String,
DataValue>`, с ключом `"<entity>.<field>"`).

### Пул базы данных и TLS

`dadl-runtime` и `dadl dev` используют одни и те же параметры PostgreSQL через флаги или
соответствующие переменные окружения; явные флаги переопределяют переменные окружения,
которые переопределяют значения по умолчанию. Некорректные числовые значения, неизвестные
TLS-режимы и параметры вне допустимого диапазона приводят к ошибке запуска с понятным
сообщением о конфигурации и ненулевым кодом возврата до привязки порта или запуска
Docker Compose/сборки UI.

- `disable` использует `NoTls` (`SslMode::Disable`); `require` принудительно включает
  TLS-шифрование без проверки сертификата; `verify-full` принудительно включает TLS с
  проверкой сертификата и имени хоста по системным корневым сертификатам плюс
  необязательный `--database-ca-cert`. Молчаливого отката на открытый текст нет.
  Сертификат CA принимается только с `verify-full`; отсутствующий, недоступный для чтения
  или некорректный PEM приводит к ошибке запуска.
- Адаптер берёт пулируемое соединение на каждую операцию, закрепляет одно соединение на
  всё время транзакции и возвращает его при commit/rollback. Повторы при запуске
  устанавливают начальное соединение с экспоненциальной задержкой 200 мс (не более 2 с);
  `dadl dev` использует проверку доступности без повторов, прежде чем решить запускать
  `docker compose`.
- Закрытые/сломанные пулируемые соединения отбрасываются при рециклинге `deadpool-postgres`
  и заменяются при следующей операции (в том числе после перезапуска PostgreSQL);
  выполняющиеся транзакции автоматически не повторяются. Выполнение запросов рантайма
  по-прежнему использует независимые сессии, когда это поддерживает адаптер хранилища.

## Запуск и синхронизация схемы

1. Загрузить и проанализировать модель (`load_model` / `load_model_str`) с помощью
   `dadl-analyzer`. Некорректные документы прерывают запуск с `RuntimeError::InvalidModel`,
   содержащей диагностику.
2. Проверить возможности плагинов: модели с функциями должны включать разрешённые
   плагины модели (`data-core`, `permissions`, `workflows`, `views`, `runtime-http`,
   `web-runtime` для views) и плагин-провайдер адаптера, соответствующий
   `StoragePort::provider_ids()` (`storage:memory`/`storage:postgres`); иначе запуск
   завершается с `RuntimeError::Config` с указанием отсутствующего плагина.
   Нормализованные модели сохраняют разрешённые `plugins`/`plugin_lock`, поэтому изменения
   плагинов участвуют в каноническом сравнении моделей.
3. Прочитать `storage.schema_state()`.
4. Сравнить разобранную модель с активной моделью после нормализации `version` к `0`
   (`canonical_without_version`). Идентичное содержимое пропускает миграцию и
   переиспользует активную модель (её сохранённая версия сохраняется).
5. Когда модель новая или отличается, рантайм устанавливает целевую `version` в
   `active.version + 1` (или сохраняет разобранную версию для начальной загрузки),
   планирует изменения с помощью
   `SchemaPlanner::plan_with_backfills(current, target, &options.backfills)` и
   применяет план с `ApplyOptions { allow_destructive }`.
6. Сбои схемы или миграций прерывают запуск (`RuntimeError::Storage`); рантайм не
   обслуживает запросы, если запуск завершился неудачей.
7. Построить вычисляемые рантаймы для каждой сущности для действующей модели.

`Runtime::schema_state()` предоставляет активную модель и историю миграций для
операционных проверок и тестов.

### Горячая перезагрузка модели

`Runtime::reload_model(model)` сравнивает каноническое содержимое (игнорируя версию); если
оно изменилось, он блокирует базовое хранилище, повышает целевую версию до
`active.version + 1`, планирует/применяет изменения схемы с сохранёнными в рантайме
параметрами backfill/allow-destructive, перестраивает вычисляемые рантаймы и атомарно
заменяет снимки модели/computed. При ошибках предыдущая модель продолжает обслуживать
запросы.

С `--watch-model` (или `dadl dev --watch`) рантайм запускает фоновую задачу, опрашивающую
`--model` каждые `--watch-model-interval-seconds` (по умолчанию `1`): неизменное
содержимое игнорируется, некорректные/частично записанные файлы пропускаются до
следующего изменения, а корректные изменения вызывают `reload_model`. Задача использует
слабую ссылку на рантайм и останавливается при уничтожении состояния рантайма. Наблюдатель
использует стандартный реестр анализатора; модели, которым нужны внешние пакеты из
`--plugin-dir`, по-прежнему запускаются через plugin-aware валидацию `dadl` и требуют
перезапуска при изменениях набора плагинов, затрагивающих пользовательские секции.

## Аутентификация и разрешения

Когда активная модель объявляет корневую секцию `permissions`, каждый эндпоинт сущности
применяет ролевую политику:

- Клиент отправляет `X-DADL-Actor: <uuid>`, идентифицирующий запись в
  `permissions.user_entity`.
- Рантайм разрешает запись актора через `StoragePort`, переходит по `role_field`
  (ссылке) к сущности роли, читает `role_name_field` и сравнивает имя этой роли со
  списком ролей политики сущности/действия. `*` соответствует любому
  аутентифицированному актору с разрешимой ролью.
- Сопоставление действий: list/read/query требуют `read`; create требует `create`; patch
  требует `update`; delete требует `delete`. `/health` и `/api/model` остаются открытыми.
- Если `permissions` присутствует, действия или сущности, отсутствующие в `policies`,
  запрещены по умолчанию. Если `permissions` отсутствует, эндпоинты сущностей сохраняют
  существующее открытое поведение и игнорируют `X-DADL-Actor`.
- Отсутствующий, некорректный или неизвестный актор возвращает `401 UNAUTHENTICATED`;
  отсутствующая политика, отсутствующая роль или несовпадение роли возвращает
  `403 FORBIDDEN`. Отказанные запросы не изменяют данные.
- Записи акторов и ролей должны быть начально заполнены до обслуживания с включёнными
  permissions (например, напрямую через адаптер хранилища или SQL); рантайм не
  предоставляет неаутентифицированный bootstrap-эндпоинт.
- Изменение permissions меняет содержимое модели: запуск рантайма повышает ревизию
  активной модели и применяет план схемы без изменений сущностей/полей.

### Условия `where` на уровне записей

- Когда политика действия объявляет `where`, рантайм вычисляет его для каждой записи с
  сохранёнными полями, объектами ссылок (`id` плюс разрешённые поля целевой записи),
  `actor {id,
  role}` и `record_id`. Ошибки вычисления запрещают доступ (fail closed).
- Одиночные read/update/delete возвращают `403 FORBIDDEN`, когда условие ложно; update и
  delete вычисляют условие внутри транзакции для текущей записи после проверки версии.
- List и query передают условие и разрешённого актора в хранилище через `QueryPolicy`;
  PostgreSQL транслирует его в параметризованный SQL `WHERE`, а in-memory хранилище
  вычисляет его построчно в режиме паритета до подсчёта/пагинации. Построчные вычисления
  с null/ошибкой завершаются отказом (запись исключается); некорректные/небулевы выражения
  политики возвращают `400 INVALID_QUERY`. Рантайм больше не загружает все строки для
  фильтрации в памяти.
- Проверки ролей выполняются до условий записей; действия без `where` разрешают все
  записи.

### Белые списки полей `fields` на уровне полей

- При `read` (включая ответы list/query) `fields` маскирует как сохранённые `fields`, так
  и `computed` до перечисленных имён; `id`, `version` и `extra` остаются. Фильтры и
  сортировки по не перечисленным полям возвращают `403 FORBIDDEN`. List/query также
  передают в хранилище проекцию `Query`, содержащую разрешённые сохранённые поля плюс
  корневые сохранённые поля, на которые ссылаются computed-выражения, поэтому адаптеры
  (списки SELECT в PostgreSQL) опускают не относящиеся к делу скрытые столбцы, а
  вычисленные значения всё равно вычисляются корректно; одиночное чтение записи
  сохраняет загрузку полной записи и маскировку ответа для вычисления политики.
- При `create`/`update` поля, переданные клиентом вне `fields`, возвращают `403 FORBIDDEN`
  до мутации; назначения `set` из workflow по-прежнему применяются после этого. Ответы
  create/update маскируются по read-списку `fields` сущности для роли актора, если он
  определён.
- Устаревшие политики со списком ролей без `fields` сохраняют полный доступ к полям.

## Применение workflow

Когда активная модель объявляет конечный автомат `workflows.<entity>`:

- **Create:** если поле enum workflow опущено или равно null, рантайм сохраняет
  `initial`-состояние workflow; явная передача `initial` допускается; передача любого
  другого состояния возвращает `422 WORKFLOW_VIOLATION`.
- **Update:** патчи, не затрагивающие поле workflow, применяются обычно; установка
  того же состояния является no-op; переход в допустимое состояние enum требует
  объявленного перехода `(from, to)` из сохранённого состояния, иначе API возвращает
  `409 INVALID_TRANSITION`. Неизвестные строки enum по-прежнему дают `422 CHECK_VIOLATION`.
- **Роли переходов:** когда переход объявляет `roles`, разрешённая роль актора из
  `permissions` (`X-DADL-Actor`) должна совпадать с перечисленной ролью или `*`, иначе
  возвращается `403 FORBIDDEN` (отсутствующий актор — `401 UNAUTHENTICATED`).
- **Guard-условия переходов:** когда переход объявляет `guard`, рантайм вычисляет его
  после поиска перехода и проверок ролей для предлагаемой записи (текущие сохранённые
  поля, объединённые с патчем и значениями `set` перехода), разрешённых объектов ссылок,
  `actor {id, role}` и `record_id`. Ложный, небулев или завершившийся ошибкой guard
  возвращает `422 WORKFLOW_VIOLATION` и откатывает транзакцию без мутации. Поля ссылок
  используют null-образные объекты, когда равны null, поэтому guard'ы обычно проверяют
  `assignee.id != null`.
- **Действия переходов:** литеральные назначения `set` атомарно применяются к патчу,
  переопределяя переданные значения для этих целевых полей. Затем записи вида
  `{ expression: "<expr>" }` вычисляются в порядке имён целевых полей для предлагаемой
  записи (включая литералы и более ранние выражения), объектов ссылок, `actor {id, role}`
  и `record_id`; результаты преобразуются к типу целевого поля (string/enum, integer,
  decimal, boolean, date, datetime; null допускается) и вставляются в патч/предлагаемую
  запись до вычисления guard. Ошибки выражений или несоответствия типов возвращают
  `422 WORKFLOW_VIOLATION` и откатывают транзакцию без мутации.
- **История аудита:** каждый успешный переход, меняющий состояние, добавляет запись
  аудита в той же транзакции, что и обновление; неудачные/откатившиеся попытки и патчи,
  не являющиеся переходом, записей не создают. Записи хранят `id`, сущность, id записи,
  состояния `from`/`to`, необязательные id/роль актора и `occurred_at`.
- Валидация workflow/проверки версии происходят внутри транзакции обновления после
  проверки версии с оптимистической конкурентностью. Изменение содержимого workflow
  повышает ревизию активной модели без структурных изменений схемы.

Эндпоинт модели также является источником декларативных UI-страниц (`views`: навигация,
страницы таблиц/форм/карточек, фильтры, действия и условия `visible_when`) для
веб-рантайма; React-рантайм в `apps/web-runtime` использует `/api/model` и эндпоинты
сущностей, описанные ниже. О запуске UI и статическом хостинге см. `docs/web-runtime.md`.

Когда передан `--web-dir <dir>`, рантайм обслуживает собранные веб-ассеты из этого
каталога, при этом API-маршруты сохраняют приоритет. Если `<dir>/404.html` существует,
неизвестные не-API пути возвращают этот файл с `404 Not Found` (используется
декларативными статическими сайтами); иначе неизвестные пути откатываются на `index.html`
для SPA-клиентов. Запуск завершается ошибкой, если каталог не существует. Вызывающие
могут использовать `Runtime::router_with_web_dir`.

## Безопасность в продакшене

### Аутентификация по bearer-токену

Когда настроен `--token-secret` (или env `DADL_AUTH_SECRET`), эндпоинты сущностей
требуют `Authorization: Bearer <token>` вместо `X-DADL-Actor` (заголовок актора не может
обойти аутентификацию по токену). Токены — это компактные HMAC-SHA256-токены
`dadl1.<base64url(payload)>.<base64url(signature)>` с payload `sub` (UUID пользователя-актора)
и необязательным `exp` в Unix-секундах; недействительные, подделанные, с неизвестным
актором или истёкшие токены возвращают `401 UNAUTHENTICATED`. `/health`, `/api/model` и
`/metrics` остаются открытыми. Когда секрет не настроен, существующее поведение с
`X-DADL-Actor`/открытой моделью не меняется.

Выпустите токен через CLI:

```bash
cargo run -p dadl-cli -- token --actor 33333333-3333-3333-3333-333333333333 \
  --secret "$DADL_AUTH_SECRET" --ttl-seconds 3600
# or: DADL_AUTH_SECRET=... dadl token --actor <uuid>
```

Используйте его в запросах к сущностям: `Authorization: Bearer <token>`. TTL `0` выдаёт
немедленно истёкший токен (полезно в тестах); вызывающие из библиотеки могут использовать
`dadl_runtime::issue_actor_token(secret, actor_uuid, ttl_seconds)`. Токены теперь содержат
`jti` и `typ` (`access`/`refresh`); старые токены без `typ` трактуются как access-токены.
`dadl token --refresh ...` / `issue_refresh_token` выпускает refresh-токен.

- `POST /api/auth/refresh` с `{"refresh_token":"..."}` проверяет не отозванный
  refresh-токен, отзывает его (одноразовая ротация) и возвращает
  `{token_type:"Bearer", access_token, refresh_token, expires_in, actor_id}` с
  настроенными TTL. Refresh-токены отклоняются на эндпоинтах сущностей;
  недействительные/истёкшие/отозванные токены возвращают `401 UNAUTHENTICATED`; без
  `--token-secret` возвращается `501 UNSUPPORTED_CAPABILITY`.
- `POST /api/auth/revoke` с действительным access-заголовком
  `Authorization: Bearer <token>` отзывает токен и его `jti` (локальный набор + durable
  хранилище), сохраняя записи `h:<sha256(token)>` / `j:<jti>` через
  `StoragePort::revoke_token` (транзакционное состояние `InMemoryStorage` и таблица
  PostgreSQL `_dadl.revoked_tokens`) и возвращает `204`. Ротация refresh также надёжно
  отзывает использованный refresh-токен. Аутентификация проверяет статический
  `--revoked-token`/`DADL_AUTH_REVOKED_TOKENS`, локальный набор и `is_token_revoked` в
  хранилище, поэтому отзывы сохраняются после перезапуска рантайма и разделяются между
  репликами, использующими одну и ту же схему приложения PostgreSQL.
- OIDC/JWKS: передайте `--oidc-jwks-file`, `--oidc-jwks-url` или `--oidc-discovery-url`
  (плюс необязательные `--oidc-issuer`/`--oidc-audience`/`--oidc-jwks-cache-seconds`).
  Discovery загружает `/.well-known/openid-configuration`, проверяет `issuer` из
  discovery, если он настроен, и определяет `jwks_uri`. Запросы к сущностям принимают
  RS256 JWT, подписанные соответствующим RSA JWK `kid` (проверяются `exp`, необязательный
  `nbf`, настроенные `iss`/`aud`, UUID `sub`), выбираемые, когда токен не является
  `dadl1` HMAC-токеном. Удалённый JWKS кэшируется на настроенный TTL (по умолчанию 300 с;
  `0` отключает), а сбой проверки вызывает одну принудительную попытку обновления для
  ротированных ключей. Запуск завершается ошибкой при некорректных файлах или
  недействительных/не-http(s) OIDC URL; сбои загрузки/разбора отклоняют аутентификацию с
  `503 OIDC_PROVIDER_ERROR` или `401 UNAUTHENTICATED`.
- Подсказки идентичности: `GET /api/auth/me` возвращает `{authenticated, actor_id, role,
  permissions_enabled, actions}`. Для моделей с включёнными permissions `actions`
  сопоставляет каждое объявленное действие политики сущности (`create`/`read`/`update`/`delete`)
  со статическими подсказками роли `{allowed,
  fields}` (без построчного вычисления `where`). Отсутствующие/неизвестные учётные данные
  актора возвращают HTTP 200 с `authenticated:false` (и запрещёнными подсказками/полями),
  а модели без permissions возвращают `permissions_enabled:false` и пустые actions.
- Вход по OIDC authorization code: настройте `--oidc-client-id` и
  `--oidc-redirect-uri` плюс либо явные `--oidc-authorization-endpoint` и
  `--oidc-token-endpoint`, либо `--oidc-discovery-url` (источник JWKS всё равно необходим
  для проверки возвращённых access-токенов). Необязательный `--oidc-client-secret` остаётся
  на сервере. `GET /api/auth/oidc/config` возвращает публичные `{enabled, issuer,
  authorization_endpoint, client_id, redirect_uri, scopes, response_type,
  code_challenge_method}` или `{enabled:false}`. `POST /api/auth/oidc/exchange` принимает
  `{code, code_verifier, redirect_uri}` (redirect должен совпадать с настроенным) и
  выполняет на сервере form POST обмена на токен, возвращая `access_token` плюс
  необязательные `refresh_token`/`id_token`/`token_type`/`expires_in`/`scope`; некорректные
  запросы возвращают `400 INVALID_BODY`, сбои конфигурации/discovery — `502 OIDC_CONFIG_ERROR`,
  а сбои token endpoint — `502 OIDC_EXCHANGE_FAILED`.

### Dev-эндпоинты, отключённые по умолчанию

Эндпоинты `/api/dev/*` регистрируются только при переданном `--dev-endpoints` (или
`SecurityOptions.dev_endpoints = true` в коде библиотеки / `dadl dev`, который включает их
для Studio). В противном случае все запросы `/api/dev/*` возвращают `404 NOT_FOUND`.

### Эндпоинт метрик

`GET /metrics` возвращает текст Prometheus (`text/plain; version=0.0.4`)
с попроцессными счётчиками HTTP-наблюдаемости:

- `dadl_http_requests_total` — обработанные запросы (включая ошибки/429);
- `dadl_http_errors_total` — ответы со статусом >= 400;
- `dadl_http_request_duration_seconds_sum` / `_count`;
- `dadl_rate_limited_requests_total` — запросы, отклонённые rate limiter'ом;
- `dadl_entity_operations_total{operation="create|read|update|delete|list|query",result="ok|error"}`
  — исходы операций хранилища;
- `dadl_storage_pool_connections{state="available|in_use|max"}` и
  `dadl_storage_pool_waiting_requests` — датчики `StoragePort::pool_stats()`
  (статус deadpool PostgreSQL; нули для адаптеров без пула);
- `dadl_policy_decisions_total{entity,action,result="allowed|denied"}` — решения
  авторизации permissions для моделей с включёнными permissions (построчная фильтрация
  query в хранилище не учитывается по строкам);
- `dadl_build_info{runtime_version="..."} 1`.

Метрики хранятся в памяти и сбрасываются при перезапуске; `/metrics` открыт (как
`/health` и `/api/model`) и освобождён от ограничения частоты, чтобы скрейпы оставались
доступны под нагрузкой.

### CORS-allowlist

Передайте повторяемые флаги `--cors-origin http://localhost:5174` (или
`DADL_CORS_ORIGINS=http://localhost:5174,https://app.example`). Перечисленные origins
получают `Access-Control-Allow-Origin`, а preflight `OPTIONS` успешно выполняется для
API-методов (GET/POST/PATCH/DELETE/OPTIONS) и заголовков; не перечисленные origins не
получают CORS-заголовок. `*` разрешает любой origin (учётные данные не включаются).
Некорректные origins приводят к ошибке запуска рантайма с сообщением о конфигурации.

### Ограничение частоты запросов

Установите `--rate-limit-rps <n>`, чтобы включить in-memory token-bucket лимитер
(ёмкость = `n`, пополнение `n`/секунду). Избыточные запросы возвращают HTTP `429` с JSON
`{"error":{"code":"RATE_LIMITED","message":"rate limit exceeded"}}`. Не задано или `0`
отключает ограничение. По умолчанию используется один глобальный bucket; добавьте
`--rate-limit-per-ip`, чтобы вести независимые bucket'ы с ключом по первому хопу
`X-Forwarded-For`, затем `X-Real-IP`, затем адресу TCP-пира
(`ConnectInfo<SocketAddr>`), с откатом к `global`, когда ничего недоступно. Устаревшие
bucket'ы по IP очищаются, а карта ограничена по размеру. Ключевание по IP доверяет
заголовкам прокси, поэтому включайте `--rate-limit-per-ip` только за доверенным обратным
прокси.

С хранилищем PostgreSQL добавьте `--rate-limit-shared` (`DADL_RATE_LIMIT_SHARED`), чтобы
использовать общие token-bucket'ы `_dadl.rate_limits` атомарно через
`StoragePort::take_rate_limit` вместо локальной памяти процесса: ёмкость/пополнение
следуют `rate_limit_rps`, отклонённые запросы не расходуют токены, а несколько
экземпляров рантайма с одной схемой приложения разделяют лимиты. Запуск отклоняет общий
режим без положительного `--rate-limit-rps` или с не-PostgreSQL адаптером; пользовательские
адаптеры, возвращающие `None`, откатываются к локальному bucket'у.

### Завершение HTTP TLS

Передайте `--tls-cert <pem>` и `--tls-key <pem>` (цепочка сертификатов PEM + приватный
ключ PKCS#8; env `DADL_TLS_CERT`/`DADL_TLS_KEY`), чтобы обслуживать HTTPS напрямую из
слушателя рантайма через native-tls/`tokio-native-tls`; оба параметра должны
присутствовать и разбираться при запуске, иначе запуск завершается ошибкой конфигурации.
Сбои handshake изолируются по соединению. Если любой из флагов не задан, рантайм
обслуживает обычный HTTP, как раньше; изменения сертификата/ключа требуют перезапуска
(наблюдатель модели не перезагружает TLS-материалы).

## Эндпоинты разработчика (локальный Studio)

Когда они включены через `--dev-endpoints` (или автоматически через `dadl dev`), рантайм
предоставляет локальные dev-эндпоинты, используемые DADL Studio (`docs/studio.md`). Они
независимы от permissions активной модели и `X-DADL-Actor`. По умолчанию они не
аутентифицированы для локальных сценариев; задайте `--dev-token <token>` (или env
`DADL_DEV_TOKEN`, или `DADL_DEV_TOKEN` для `dadl dev`), чтобы требовать
`Authorization: Bearer <token>` на всех запросах `/api/dev/*` (`401 UNAUTHENTICATED`
при отсутствующем/неверном токене; пустой токен приводит к ошибке конфигурации запуска).
Не выставляйте dev-эндпоинты публично без границы доступа.

| Метод | Путь | Запрос / ответ |
|---|---|---|
| `GET` | `/api/dev/templates` | `{templates: [{name, description, source}]}` |
| `POST` | `/api/dev/check` | `{source, format?}` -> `{valid, diagnostics, model, inspect}` |
| `POST` | `/api/dev/graph` | `{source, format?}` -> `{valid, diagnostics, graph, error?}` |
| `POST` | `/api/dev/eval` | `{source, format?, entity, expression, context?}` -> `{valid, diagnostics, result, error}` |
| `POST` | `/api/dev/complete` | `{source, format?, line, column}` -> `{valid, diagnostics, completions}` |
| `POST` | `/api/dev/trace` | `{source, format?, entity, context?}` -> `{valid, diagnostics, trace, error}` |
| `POST` | `/api/dev/migrate/preview` | `{source, format?, backfills?}` -> `{valid, diagnostics, up_to_date, active_version, migrations, plan}` |
| `POST` | `/api/dev/migrate/apply` | `{source, format?, backfills?, allow_destructive?}` -> поля preview + `{applied, migration}` |

`format` принимает `yaml`/`yml` (по умолчанию) или `json`. Некорректные модели возвращают
HTTP 200 с `valid:false` и диагностикой; некорректные запросы возвращают HTTP 400 с
`{error:{code,message}}` (`INVALID_JSON`, `INVALID_BODY`, `INVALID_FORMAT`). Подробности
ответов см. в `docs/studio.md`.

## HTTP-эндпоинты

| Метод | Путь | Назначение | Успех |
|---|---|---|---|
| `GET` | `/health` | Liveness-проверка | `200 {"status":"ok"}` |
| `GET` | `/api/auth/oidc/config` | Публичная конфигурация входа OIDC или `{"enabled":false}` | `200` JSON |
| `POST` | `/api/auth/oidc/exchange` | Серверный обмен authorization code + PKCE на токены | `200` токены / `400`/`502` |
| `GET` | `/api/auth/me` | Текущая идентичность актора и статические подсказки разрешений сущностей/действий | `200` JSON |
| `GET` | `/api/model` | Действующая активная `ApplicationModel` (включая `views`) | `200` JSON модели |
| `GET` | `/api/entities/{entity}` | Список с `?limit=&offset=` (по умолчанию 50/0) | `200` страница |
| `POST` | `/api/entities/{entity}` | Вставка записи | `201` запись |
| `POST` | `/api/entities/{entity}/query` | Типизированная отфильтрованная/отсортированная страница | `200` страница |
| `GET` | `/api/entities/{entity}/{id}` | Чтение записи | `200` запись |
| `GET` | `/api/entities/{entity}/{id}/history` | Постраничная история переходов workflow (`?limit=&offset=`, от старых к новым; экспорт `?format=csv`) | `200` страница/CSV |
| `PATCH` | `/api/entities/{entity}/{id}` | Оптимистичное обновление | `200` запись |
| `DELETE` | `/api/entities/{entity}/{id}?version=n` | Оптимистичное удаление | `204` |

### JSON записи

Ответы используют:

```json
{
  "id": "uuid",
  "version": 1,
  "extra": {"tag": "vip"},
  "fields": {"title": "Fix bug", "status": "open"},
  "computed": {"display": "Fix bug [open]", "assignee_label": "Unassigned"}
}
```

- Тело create: `{ "fields": { ... }, "extra": { ... } }` (`extra` по умолчанию `{}`).
- Тело patch: `{ "version": n, "fields": { ... }, "extra": { ... } }` (`fields`
  необязательно; `extra` при наличии заменяет сохранённый JSON extra).
- Delete требует query-параметр `version`.
- List возвращает `{ "items": [...], "total": n, "limit": l, "offset": o }` с
  computed-полями у каждого элемента.
- `GET /api/entities/{entity}/{id}/history?limit=&offset=` возвращает ту же форму
  страницы с элементами `{ "id", "entity", "record_id", "from", "to", "actor_id", "actor_role",
  "occurred_at" }`, упорядоченными от старых к новым. Неизвестная сущность/запись
  возвращает `404 NOT_FOUND`; при включённых permissions применяются проверка
  авторизации на чтение и условия `where` записи (401/403).
- `GET /api/entities/{entity}/{id}/history?format=csv&limit=&offset=` экспортирует те же
  постраничные строки от старых к новым как вложение CSV по RFC-4180
  (`text/csv; charset=utf-8`, `Content-Disposition: attachment`) с заголовком
  `id,entity,record_id,from,to,actor_id,actor_role,occurred_at`. `format` принимает
  `json` (по умолчанию) или `csv`; другие значения возвращают `400 INVALID_QUERY`.
- Хранение аудита: когда задан `--audit-retention-days` / `DADL_AUDIT_RETENTION_DAYS`,
  запуск рантайма открывает транзакцию, захватывает блокировку обслуживания
  `workflow-audit-prune` (`StoragePort::try_acquire_maintenance_lock`; PostgreSQL
  использует транзакционные advisory locks с ключом из id приложения + имени блокировки),
  и вызывает `StoragePort::prune_workflow_audit(days)` для удаления старых строк
  `_dadl.workflow_audit` (его реализуют in-memory и PostgreSQL адаптеры) до начала
  обслуживания; когда блокировку держит другая реплика, транзакция откатывается и
  очистка аккуратно пропускается, а ошибки очистки откатывают транзакцию и роняют запуск.
  Когда `--audit-retention-interval-seconds` ненулевой (по умолчанию `3600`; `0`
  отключает), рантайм также запускает фоновую задачу tokio, которая выполняет ту же
  транзакционно согласованную очистку на каждом интервале, игнорирует ошибки отдельного
  тика и повторяет попытку на следующем тике, и останавливается при уничтожении
  состояния рантайма. Не заданные дни хранения оставляют строки аудита нетронутыми.

### Тело типизированного query

`POST /api/entities/{entity}/query` принимает:

```json
{
  "filters": [
    {"field": "status", "op": "eq", "value": "in_progress"},
    {"field": "assignee", "op": "isnull", "value": true}
  ],
  "sort": [{"field": "title", "direction": "asc"}],
  "limit": 50,
  "offset": 0
}
```

- Фильтры принимают как сохранённые, так и объявленные computed-поля (с проверкой типа по
  объявленному типу поля), объединяются по AND и поддерживают `eq`, `ne`, `lt`, `lte`,
  `gt`, `gte`, `in` (значение-массив) и `isnull` (булево, по умолчанию `true`).
- Элементы `sort` принимают `asc` (по умолчанию) или `desc` для сохранённых или
  computed-полей; порядок null соответствует семантике памяти (ASC — null первыми, DESC —
  null последними).
- `limit`/`offset` должны быть неотрицательными целыми в диапазоне `u32`.
- Неизвестные поля, неизвестные операторы, неверные литеральные типы или некорректная
  пагинация возвращают `400 INVALID_QUERY`; computed-поля остаются недоступными для
  записи (`400 SCHEMA_CONFLICT`).

## Сопоставление JSON-типов

| Тип DADL | JSON ответа | JSON запроса |
|---|---|---|
| `string`, `email`, `text`, `enum` | string | string |
| `integer` | number | number |
| `decimal` | string (точность сохраняется) | string или number |
| `boolean` | boolean | boolean |
| `date` | string | string |
| `datetime` | string | string |
| `reference` | UUID string | UUID string |
| null | `null` | `null` |

`extra` — это непрозрачный JSON, возвращаемый как сохранён (по умолчанию `{}`).
Неизвестные поля и computed-поля отклоняются при записи с `400 SCHEMA_CONFLICT`.
Отсутствующие обязательные поля и нарушения ограничений сопоставляются со
структурированными ошибками 422.

## Вычисление computed-полей

- Вычисляемые выражения компилируются для каждой сущности при запуске; цепочки
  зависимостей между computed-полями вычисляются в топологическом порядке.
- Сохранённые поля становятся значениями контекста вычисления. Поля ссылок разрешаются
  рекурсивным чтением целевой записи из хранилища (глубина ограничена 8).
- Null-, отсутствующие или циклические ссылки вычисляются в null-образный объект для
  целевой сущности, поэтому вложенные пути вроде `assignee.name` дают `null`, а `coalesce`
  может применять fallback-значения. Циклы защищены по пути `(entity, id)`.
- Результаты прикрепляются под `computed` в ответах create/read/update/list/query; они
  никогда не сохраняются и не материализуются.
- Фильтры/сортировки query по computed-полям вычисляются до пагинации/total: PostgreSQL
  проталкивает выражения (включая пути ссылок и зависимости) в параметризованный SQL;
  in-memory хранилище вычисляет тот же граф зависимостей построчно.
- Записи, содержащие computed-поля, отклоняются (`400 SCHEMA_CONFLICT`).

## Ответы с ошибками

Все ошибки используют:

```json
{"error": {"code": "INVALID_QUERY", "message": "unknown query field `nope`"}}
```

| Статус | Коды |
|---|---|
| `400` | `INVALID_QUERY`, `SCHEMA_CONFLICT`, `INVALID_BODY`, `INVALID_JSON`, `INVALID_ID` |
| `401` | `UNAUTHENTICATED` |
| `403` | `FORBIDDEN` |
| `404` | `NOT_FOUND` |
| `409` | `UNIQUE_VIOLATION`, `FOREIGN_KEY_VIOLATION`, `CONCURRENCY_CONFLICT`, `MIGRATION_REQUIRED`, `INVALID_TRANSITION` |
| `422` | `NOT_NULL_VIOLATION`, `CHECK_VIOLATION`, `WORKFLOW_VIOLATION` |
| `429` | `RATE_LIMITED` |
| `501` | `UNSUPPORTED_CAPABILITY` |
| `500` | `ADAPTER_FAILURE`, `COMPUTED_EVALUATION_ERROR`, `RUNTIME_ERROR` |

## Вертикальный срез Issue Tracker

`examples/issue-tracker/dadl.yaml` и `.json` объявляют пять сущностей (`role`, `user`,
`project`, `issue`, `comment`) с computed-полями:

```yaml
# issue
display:
  type: string
  computed: 'concat(title, " [", coalesce(status, "open"), "]")'
assignee_label:
  type: string
  computed: 'coalesce(assignee.name, "Unassigned")'
project_label:
  type: string
  computed: 'coalesce(project.name, "No project")'
# project
owner_label:
  type: string
  computed: 'coalesce(owner.name, "Unassigned")'
# comment
author_label:
  type: string
  computed: 'coalesce(author.name, "Anonymous")'
summary:
  type: string
  computed: 'concat(coalesce(author.name, "Anonymous"), ": ", body)'
```

`issue` ссылается на `assignee` (user) и `project` и имеет необязательный `priority`
(`low`/`medium`/`high`, по умолчанию `medium`); `project` ссылается на `owner` (user);
`comment` ссылается на `issue` и `author` (user). Они объявляют ролевые `permissions`
(политики `admin`/`member` для всех пяти сущностей) и workflow `issue.status`: новые
issue начинаются в `open`, переходы `open -> in_progress` и `in_progress -> done`
разрешены для `admin`/`member`, а `open -> done` только для admin; переходы в done
устанавливают `resolution: done`. Views определяют 13 страниц для Issues, Projects,
Comments, Users и Roles. Перед вызовом эндпоинтов сущностей создайте начальные записи роли
`admin`/`member` и пользователя, назначенного на роль, затем отправьте его UUID в
`X-DADL-Actor`. Чтение health и model остаётся открытым:

```bash
curl -s localhost:3000/health
curl -s localhost:3000/api/model
curl -s -X POST localhost:3000/api/entities/issue \
  -H 'content-type: application/json' \
  -H 'X-DADL-Actor: 00000000-0000-0000-0000-000000000000' \
  -d '{"fields":{"title":"Fix bug"}}'
```

Интеграционные тесты (`crates/dadl-runtime/tests/runtime_api.rs` и
`postgres_runtime.rs`) создают начальные записи актора/роли и покрывают создание
role/user/issue, вычисленные значения, инициализацию/переходы/действия workflow и отказы,
обновление с проверками версии, отфильтрованные/отсортированные запросы, удаление,
применение permissions 401/403 с неизменными данными, пропуск миграции при идентичном
перезапуске, повышение ревизии при обновлении модели и откат при ошибке запуска
PostgreSQL. Расширенные сущности покрыты тестами анализатора, паритета/инспекции CLI и
валидации схемы PostgreSQL.

## Известные ограничения и дальнейшие шаги

- Аутентификация поддерживает HMAC access/refresh-токены, статический/локальный/durable
  отзыв на базе хранилища, локальную проверку OIDC/JWKS, удалённые OIDC discovery/JWKS
  fetch+кэширование и hosted-IdP OIDC authorization-code вход с перенаправлением и
  серверным обменом. Рантайм поддерживает необязательное завершение HTTPS и общее
  ограничение частоты на базе PostgreSQL; визуального редактора Studio нет. По-IP
  in-memory ограничение частоты доступно через `--rate-limit-per-ip`; permissions
  используют `Authorization: Bearer`, когда настроен секрет токена или OIDC JWKS, иначе
  `X-DADL-Actor`. React-веб-рантайм находится в `apps/web-runtime`
  (`docs/web-runtime.md`). Условия `where` записей проталкиваются в запросы хранилища
  (Postgres SQL/in-memory); проекции белых списков `fields` для list/query проталкиваются
  в SELECT хранилища, а ответы всегда маскируются.
- Workflows поддерживают статические переходы, ограничения по ролям, литеральные и
  нелитеральные действия `set`, булевы guard-условия переходов, durable историю аудита
  переходов, хранение/очистку с транзакционной advisory-координацией PostgreSQL между
  репликами, экспорт CSV и UI History/Export CSV в карточках.
- Pushdown фильтрации/сортировки query по computed-полям и материализованное хранение
  computed-полей реализованы для обоих адаптеров (виртуальные поля остаются значением по
  умолчанию).
- Запросы PostgreSQL используют независимые сессии хранилища на каждый запрос поверх пула
  соединений (размер пула ограничивает конкурентность); `InMemoryStorage` остаётся
  сериализованным мьютексом рантайма. Доступны необязательное внутрипроцессное завершение
  TLS (`--tls-cert`/`--tls-key`) и общее ограничение частоты на базе PostgreSQL.
- Значения backfill и включение деструктивных изменений доступны через CLI предпросмотра/
  применения `dadl migrate` (`--dry-run`, `--allow-destructive`, `--backfill`), панель
  Schema migrations в Studio и runtime dev-эндпоинты миграций.
