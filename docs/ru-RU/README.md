---
navTitle: "Обзор"
---

# DADL

DADL (Declarative Application Definition Language) — это декларативный язык и платформа
для описания, валидации и выполнения приложений на основе одной модели.

Сейчас в репозитории реализованы: языковой инструментарий (разбор ограниченного
YAML/JSON, типизированная нормализованная модель приложения Application Model,
статическая семантическая валидация, вычисляемые поля и CLI-команда `dadl check`),
Data Engine с адаптерами in-memory и PostgreSQL, HTTP Runtime API (`dadl-runtime`) с
декларативными правами на основе ролей (ролевые права и условия `where` для записей,
проталкиваемые в запросы к хранилищу, а также списки разрешённых полей), рабочие
процессы на основе конечных автоматов (роли переходов, guard-условия, действия `set`
и сохраняемая история аудита), фильтрацию и сортировку запросов по вычисляемым полям,
проталкиваемые в хранилище, а также определения UI-представлений, и React-рантайм
(web-runtime, `apps/web-runtime`), отрисовывающий таблицы, формы, карточки, навигацию,
фильтры, действия и условные элементы на вертикальном срезе Issue Tracker (роль,
пользователь, проект, задача, комментарий). Веб-сайт DADL (`apps/website`) предоставляет
интерактивную целевую страницу с частичным словесным логотипом и браузер для этого
README и файлов `docs/*.md`.

## Как работает DADL

```mermaid
flowchart TD
    MODEL(["<code>dadl.yaml</code> / <code>dadl.json</code><br/>Declarative application model"])

    subgraph LANG["Language toolchain"]
        direction LR
        PARSER["parser<br/><code>dadl-parser</code>"]
        ANALYZER["analyzer<br/><code>dadl-analyzer</code>"]
        EXPR["expressions<br/><code>dadl-expressions</code>"]
        DEPS["dependencies<br/><code>dadl-dependencies</code>"]
        APPMODEL[("Normalized<br/><code>ApplicationModel</code><br/>entities + permissions + workflows + views")]
        CLI["<code>dadl check</code> CLI"]
        PARSER --> ANALYZER
        EXPR --> ANALYZER
        DEPS --> ANALYZER
        ANALYZER --> APPMODEL
        ANALYZER --> CLI
    end

    MODEL --> PARSER

    subgraph RUNTIME["Runtime startup - <code>dadl-runtime</code>"]
        direction TB
        LOAD["Load and analyze model"]
        COMPARE{"Same content as<br/>active model?"}
        PLAN["SchemaPlanner<br/>classify changes + backfills"]
        APPLY["Apply schema plan<br/>transaction + migration history"]
        SKIP["Reuse active model"]
        COMPUTED["Compile computed fields<br/>+ dependency graph"]
        LOAD --> COMPARE
        COMPARE -->|"no / new"| PLAN
        PLAN --> APPLY
        COMPARE -->|"yes"| SKIP
        APPLY --> COMPUTED
        SKIP --> COMPUTED
    end

    APPMODEL --> LOAD

    subgraph DATA["Data Engine - <code>StoragePort</code>"]
        direction LR
        PORT["Logical CRUD / queries<br/>transactions / schema plans"]
        MEMORY["In-memory adapter<br/><code>InMemoryStorage</code>"]
        POSTGRES["PostgreSQL adapter<br/><code>PostgresStorage</code>"]
        PORT --> MEMORY
        PORT --> POSTGRES
    end

    APPLY --> PORT
    COMPUTED --> API

    subgraph API["HTTP API - <code>axum</code>"]
        direction TB
        AUTH["Role-based permissions<br/><code>X-DADL-Actor</code> policy checks"]
        ENDPOINTS["<code>/health</code> - <code>/api/model</code><br/>CRUD - list - typed query<br/>workflow transitions + actions"]
        EVAL["Evaluate computed fields on reads<br/>chains + nested references"]
        ERR["Typed JSON errors<br/>stable status mapping"]
        AUTH --> ENDPOINTS
        ENDPOINTS --> EVAL
        ENDPOINTS --> ERR
    end

    CLIENT(["Browser"]) --> UI["React Web Runtime<br/><code>apps/web-runtime</code><br/>navigation - tables - forms - cards - filters - actions - conditions"]
    CLIENT --> STUDIO["DADL Studio<br/><code>apps/studio</code><br/>editor - diagnostics - inspector - graph - expression debugger"]
    UI -->|"/api/model + entities<br/><code>X-DADL-Actor</code>"| AUTH
    STUDIO -->|"/api/dev/check - graph - eval - templates"| ENDPOINTS
    ENDPOINTS -->|"read / write"| PORT
    POSTGRES --> POSTGRES_DB[("PostgreSQL<br/><code>_dadl</code> metadata + app schema")]

    classDef model fill:#f3eefc,stroke:#7a5ac8,color:#1c2b3a
    classDef toolchain fill:#eef6ff,stroke:#4a7fc1,color:#1c2b3a
    classDef runtime fill:#eefbf3,stroke:#3d9a67,color:#1c2b3a
    classDef data fill:#fff4e5,stroke:#c98428,color:#1c2b3a
    classDef api fill:#fceef2,stroke:#b5567a,color:#1c2b3a

    class MODEL,APPMODEL,POSTGRES_DB model
    class PARSER,ANALYZER,EXPR,DEPS,CLI toolchain
    class LOAD,COMPARE,PLAN,APPLY,SKIP,COMPUTED runtime
    class PORT,MEMORY,POSTGRES data
    class AUTH,ENDPOINTS,EVAL,ERR,CLIENT,UI,STUDIO api
```

Единая модель DADL проходит валидацию в языковом инструментарии, синхронизируется
с хранилищем через планировщик схемы рантайма и предоставляется через HTTP API.
Чтение возвращает сохранённые `fields` и вычисленные значения `computed`; запись
и запросы идут через один и тот же контракт `StoragePort` для хранилищ in-memory
или PostgreSQL.

Общая концепция и дорожная карта: [`docs/concept.md`](concept.md).

## Требования

- Rust-инструментарий (`cargo`, `rustc`) для сборки и тестирования workspace.
- Node.js + pnpm для веб-рантайма, Studio и SDD-инструментов репозитория (OpenSpec
  вызывается через закреплённый `npx`; SDD-скрипты запускаются напрямую на Node.js).
- PostgreSQL (или Docker с Compose для автоматической базы данных `dadl dev`).

## Быстрый старт: демо одной командой

Установите зависимости фронтенда один раз, затем запустите демо Issue Tracker:

```bash
pnpm install
cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100
```

`dadl dev` загружает `examples/issue-tracker/dadl.yaml` (или `./dadl.yaml`), запускает
PostgreSQL через `docker compose up -d --wait`, когда база данных недоступна и
присутствует `compose.yaml`, собирает выбранный UI (`apps/web-runtime/dist`), если он
отсутствует, добавляет или засеивает переиспользуемого демо-актора `admin` и
обслуживает API + UI на одном порту. Команда выводит готовый URL, UUID актора и
кликабельный URL `?actor=<uuid>`.

Основные опции:

```bash
cargo run -p dadl-cli -- dev --ui studio --bind 127.0.0.1:3101   # DADL Studio
cargo run -p dadl-cli -- dev --ui api --no-build                  # API only
cargo run -p dadl-cli -- dev --model my-app/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test
cargo run -p dadl-cli -- dev --no-docker --no-seed               # use existing DB, no seed
cargo run -p dadl-cli -- dev --seed-role member --seed-name Bob \
  --seed-email bob@example.com
```

Если порт `3000` (привязка по умолчанию) занят, передайте другой порт в `--bind`,
например `127.0.0.1:3100`.

### Флаги production-рантайма

`dadl-runtime` предоставляет опции усиления безопасности для production:

```bash
# signed bearer-token auth instead of X-DADL-Actor
cargo run -p dadl-cli -- token --actor <user-uuid> --secret "$env:DADL_AUTH_SECRET"
cargo run -p dadl-runtime -- --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 --token-secret "$env:DADL_AUTH_SECRET" \
  --cors-origin http://localhost:5174 --rate-limit-rps 20

# Studio manual runtime needs --dev-endpoints (dadl dev enables it automatically)
cargo run -p dadl-runtime -- --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3001 --dev-endpoints --web-dir apps/studio/dist
```

Эндпоинты `/api/dev/*` отключены по умолчанию; белый список CORS и глобальный
лимит запросов (`429 RATE_LIMITED`) включаются явно (`docs/runtime.md`).

Опции пула, TLS и переподключения PostgreSQL общие для `dadl-runtime` и `dadl dev`:

```bash
# flags override matching DADL_DATABASE_* environment variables
cargo run -p dadl-runtime -- --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --database-pool-size 16 --database-connect-timeout-seconds 10 \
  --database-connect-retries 3 --database-tls-mode verify-full \
  --database-ca-cert ./certs/postgres-ca.pem

# env-only example
$env:DADL_DATABASE_TLS_MODE = "require"
$env:DADL_DATABASE_POOL_SIZE = "8"
```

Поддерживаемые переменные окружения: `DADL_DATABASE_POOL_SIZE`,
`DADL_DATABASE_CONNECT_TIMEOUT_SECONDS`, `DADL_DATABASE_CONNECT_RETRIES`,
`DADL_DATABASE_TLS_MODE` (`disable` по умолчанию, `require`, `verify-full`) и
`DADL_DATABASE_CA_CERT` (PEM, только для `verify-full`). Некорректные значения
приводят к ошибке запуска до привязки порта или запуска Compose; TLS никогда не
откатывается на незашифрованное соединение. Соединения из пула автоматически
переподключаются после их разрыва PostgreSQL (`docs/runtime.md`,
`docs/data-engine.md`).

## Использование

```bash
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.json
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --print-model
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml --format mermaid
cargo run -p dadl-cli -- eval examples/computed-fields/dadl.yaml \
  --entity order --expression "subtotal * 2" \
  --context '{"price":"10.5","quantity":2}' --format json
cargo run -p dadl-cli -- init my-app --template issue-tracker
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- build my-site/dadl.yaml --out dist   # site plugin model
```

Запустить HTTP Runtime API с PostgreSQL:

```bash
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000
```

Собрать и обслуживать React-веб-рантайм с того же origin, что и API:

```bash
pnpm install
pnpm --dir apps/web-runtime build
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/web-runtime/dist
```

Запустить DADL Studio (редактор, инспектор, просмотр графа зависимостей, отладчик
выражений):

```bash
pnpm --dir apps/studio dev      # http://127.0.0.1:5174, proxies /api to :3000
pnpm --dir apps/studio build    # dist servable with --web-dir apps/studio/dist
pnpm --dir apps/studio test
```

Запустить веб-сайт DADL (интерактивная целевая страница с частичным словесным
логотипом и встроенный браузер документации):

```bash
pnpm website:dev                # http://127.0.0.1:5175, landing at /, docs at /docs
pnpm website:test
pnpm website:parity             # build static DADL website and compare DOM/docs/CSS parity
pnpm website:build              # dist servable with --web-dir apps/website/dist
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/website/dist
```

Сайт отображает английскую документацию (`docs/en-US/README.md` +
`docs/en-US/*.md`) по адресам `/docs` и `/docs/:slug`, а русское зеркало
(`docs/ru-RU/README.md` + `docs/ru-RU/*.md`) — по адресам `/docs/ru-RU` и
`/docs/ru-RU/:slug`. Обе локали
используют одинаковые slug и сгруппированную боковую панель (`Начало работы`,
`Руководство`, `Платформа`, `Дорожная карта`), переключатель языка (`EN-US` /
`RU-RU`) с сохранением текущей страницы, заголовки/оглавление страницы, клиентскую
маршрутизацию относительных Markdown-ссылок внутри активной локали, поиск по
документации активной локали по заголовкам и тексту, оформление callout-блоков и
ленивую отрисовку диаграмм Mermaid (исходный текст остаётся запасным вариантом при
ошибке отрисовки). На телефонах документация использует компактную верхнюю панель в
одну строку с локализованной кнопкой `Menu`/`Меню`, открывающей сгруппированную
боковую навигацию как drawer; статья видна сразу, а закрытие происходит по Escape,
повторному нажатию или переходу. Каждый маршрут обновляет в браузере локализованные метаданные
title/description/canonical/Open Graph/Twitter, а `pnpm website:build` создаёт
статические копии маршрутов в `dist/docs/{,ru-RU}/index.html` и
`dist/docs/{,ru-RU}/<slug>/index.html` для поисковых ботов и социальных превью;
задайте `DADL_SITE_URL` (например, `https://example.com`) во время сборки, чтобы
canonical и `og:url` были абсолютными.

Либо соберите и обслуживайте декларативную модель сайта:

```bash
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out examples/website/dist
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir examples/website/dist
```

Сгенерированный каталог включает целевую страницу `index.html`, английскую
документацию в `docs/` (`docs/index.html` из `docs/en-US/README.md` и каждый slug
`docs/en-US/*.md`) и русскую документацию в `docs/ru-RU/` (через `source_root: ../..`),
сгруппированную боковую навигацию, ссылки переключения языка, CSS документации и
клиентский скрипт поиска/Mermaid (`docs/docs.css`, `docs/docs.js`), CSS/JS словесного
логотипа, CSS/скрипт сайта и `404.html` (отдаётся с HTTP 404 через `--web-dir` для
неизвестных маршрутов). Необязательный `site.base_path: /dadl` или
`dadl build --base-path /dadl` добавляет префикс к корнево-абсолютным
ссылкам/ресурсам/head/компонентам/документации для хостинга в подпути, не меняя пути
выходных файлов (CLI-переопределение имеет приоритет). `pnpm website:parity` собирает
эту модель во временный каталог и сравнивает каждую английскую и русскую страницу
документации (локализованные заголовки/сгруппированная боковая панель/переключатель
языка/оглавление/заголовки/ссылки/метаданные), а также семантический DOM целевой
страницы, теги head и ключевые CSS-токены/объявления с `apps/website` и стилями
прототипа.

Собрать статический декларативный сайт в `dist-site/` (игнорируемый результат сборки):

```bash
pnpm website:build:dadl
```

CI (`.github/workflows/ci.yml`) запускает Rust fmt/clippy/тесты с сервисом
PostgreSQL 16, тесты/сборки фронтенда + `website:parity` и загружает сгенерированный
артефакт `dist-site`. `.github/workflows/website-pages.yml` сначала запускает
`actions/configure-pages@v5`, передаёт его вывод `base_path` в
`cargo run -p dadl-cli -- build ... --base-path` и разворачивает статический сайт на
GitHub Pages в ветке `main` для публичных репозиториев или по ручному запуску
(приватные репозитории без плана с поддержкой Pages пропускаются автоматически). С
эффективным base path подпути project Pages вроде `/dadl/` работают без
пользовательского домена.

Создайте и запустите заготовку нового внешнего WebAssembly-плагина:

```bash
cargo run -p dadl-cli -- plugin init my-plugin --id @acme/my-plugin
cargo run -p dadl-cli -- check my-plugin/model.yaml --plugin-dir my-plugin
cargo run -p dadl-cli -- build my-plugin/model.yaml --out my-plugin/dist --plugin-dir my-plugin
cargo run -p dadl-cli -- plugin build my-plugin
```

Полное руководство по разработке плагинов см. в
[`docs/plugin-authoring.md`](plugin-authoring.md).

Некорректные примеры находятся в `examples/invalid/`.

## Разработка

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Документация является частью реализации по SDD: `plan.md` фиксирует влияние на
документацию (или `None.`), `tasks.md` перечисляет необходимые обновления в разделе
`Documentation`, а `verify.md` не может получить статус `CURRENT`, пока какая-либо
такая задача остаётся открытой.

Интеграционные тесты адаптера PostgreSQL запускаются на реальной базе данных, когда
задана `DADL_TEST_DATABASE_URL` (при её отсутствии они корректно пропускаются):

```powershell
$env:DADL_TEST_DATABASE_URL = "postgres://postgres:postgres@localhost:55432/dadl_test"
cargo test -p dadl-data-postgres
```

SDD-проверки:

```bash
node scripts/sdd-state.mjs check
node scripts/check-change-size.mjs
node scripts/backlog.mjs check
node --test scripts/backlog.test.mjs
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --frozen
cargo run -p dadl-cli -- plugins --model examples/website/dadl.yaml --frozen
npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive
```

Lock-файлы плагинов: `dadl.lock` рядом с моделью фиксирует разрешённые плагины, версии
платформы/ABI/схемы манифеста, ограничения зависимостей, config, permissions и integrity
артефактов. Генерация/обновление — `dadl plugins --model <model> --write-lock`;
`--frozen`/`--check-lock` проверяет без записи; `dadl check`/`build`/`dev` и рантайм
`load_model` автоматически проверяют соседний lock-файл, если он существует.

Централизованный бэклог: редактируйте `docs/backlog.json` (единый канонический
источник с текстами `en`/`ru`, статусами и зависимостями), затем запустите
`node scripts/backlog.mjs render` (или `pnpm backlog:render`) для перегенерации
`docs/en-US/roadmap.md` и `docs/ru-RU/roadmap.md`. `node scripts/backlog.mjs check`
падает на невалидных пунктах или устаревших страницах дорожной карты и выполняется
в CI.

## Документация

- [`docs/language.md`](language.md) — справочник по языку MVP и ограниченный
  профиль YAML/JSON.
- [`docs/data-engine.md`](data-engine.md) — контракт порта хранилища Data Engine,
  гибридное реляционное отображение, системная схема, миграции и политика вычисляемых
  полей.
- [`docs/expressions.md`](expressions.md) — синтаксис, семантика, ошибки и
  встроенные функции типизированного движка выражений.
- [`docs/dependencies.md`](dependencies.md) — граф зависимостей, циклы,
  топологическое вычисление и инкрементальный пересчёт.
- [`docs/diagnostics.md`](diagnostics.md) — структура диагностик, коды и контракт
  CLI.
- [`docs/concept.md`](concept.md) — предварительная концепция платформы и
  долгосрочный план.
- [`docs/runtime.md`](runtime.md) - HTTP API рантайма, синхронизация схемы,
  вычисление вычисляемых полей, сопоставление ошибок и обзор Issue Tracker.
- [`docs/web-runtime.md`](web-runtime.md) - настройка React-веб-рантайма, статический
  хостинг, поток UI для акторов/прав и обзор Issue Tracker.
- [`docs/devtools.md`](devtools.md) - инструменты разработчика CLI: инспекция модели,
  графы зависимостей, отладчик выражений, шаблоны и рабочий процесс разработки.
- [`docs/studio.md`](studio.md) - редактор DADL Studio, dev API рантайма,
  просмотр графа зависимостей, отладчик выражений и dev/статический хостинг.
- [`apps/website/`](../../apps/website/) - целевая страница и двуязычный встроенный браузер
  документации (`/docs`, `/docs/ru-RU`); `pnpm website:dev`, `website:test` и
  `website:build`.
- [`docs/plugins.md`](plugins.md) - plugin-first архитектура ядра (базовое
  `dadl-kernel`, `crates/dadl-standard-plugins`, управление возможностями,
  `plugins: ["@dadl/preset-app"]`, хуки секций/компонентов, `dadl plugins`, внешние
  манифесты/разрешения/целостность `--plugin-dir`, ABI/лимиты песочницы WASM-плагинов)
  и модель расширений.
- [`docs/plugin-authoring.md`](plugin-authoring.md) - руководство автора плагина:
  создание через `dadl plugin init`/`build`, манифест/разрешения/целостность, ABI WASM
  и импорты хоста, Rust-плагины в репозитории, диагностика/устранение неполадок.
- [`docs/site.md`](site.md) - HTML/site-плагин (`@dadl/preset-site`), схема `site`
  и статический вывод `dadl build`.
- [`docs/docs-plugin.md`](docs-plugin.md) - плагин Markdown-документации
  (`@dadl/plugin-docs`): устаревшие и локализованные коллекции `locales`,
  сгруппированная навигация, переключатель языка, front matter/callout/Mermaid/поиск,
  боковая панель/оглавление/маршрутизация ссылок, объединённый вывод сборки.
- [`docs/en-US/`](../en-US/) - английская документация (`README.md` overview +
  language/runtime/data-engine/plugin/site/studio docs с теми же slug, что и
  русское зеркало).
- [`docs/ru-RU/`](./) - русские переводы, зеркалирующие документацию и
  `README.md` с теми же slug для двуязычного сайта/модели.
- [`docs/wordmark-plugin.md`](wordmark-plugin.md) - плагин частичного словесного
  логотипа (`@dadl/plugin-particle-wordmark`), пропсы/ресурсы компонента и
  декларативная модель целевой страницы/документации `examples/website/dadl.yaml`.
- [`docs/backlog.json`](../../docs/backlog.json) - канонический централизованный
  бэклог (локализованные снимок, разделы, пункты, статусы, приоритеты, зависимости,
  следующий шаг); редактируйте его и запускайте `node scripts/backlog.mjs render`.
- [`docs/ru-RU/roadmap.md`](roadmap.md) - сгенерированная русская страница
  дорожной карты/бэклога (английское зеркало генерируется в `docs/en-US/roadmap.md`).
- [`openspec/`](../../openspec/) — SDD-спецификации, изменения и схема `sdd-loop`.
