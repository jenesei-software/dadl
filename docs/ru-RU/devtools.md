---
navTitle: "Инструменты разработчика"
---

# Инструменты разработчика DADL

`dadl-devtools` (`crates/dadl-devtools`) предоставляет просмотр модели, графы
зависимостей вычисляемых полей, отладку выражений и шаблоны проектов, общие для
CLI `dadl` и dev API Runtime, используемого в DADL Studio.

## `dadl check`

Проверка YAML/JSON-модели (существующая команда):

```bash
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --print-model
```

## `dadl plugins` — реестр плагинов и метаданные lock-файла

Вывести список зарегистрированных манифестов плагинов или разрешить объявления
плагинов модели и хеш lock-файла:

```bash
cargo run -p dadl-cli -- plugins
cargo run -p dadl-cli -- plugins --format json
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --write-lock
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --frozen
```

Все команды, поддерживающие плагины (`check`, `build`, `plugins`, `inspect`,
`graph`, `eval`, `dev`), принимают повторяемый глобальный параметр
`--plugin-dir <dir>` для добавления в реестр внешних JSON-манифестов и `.wasm`-
артефактов, проверенных по `sha256:`. Внешние модули компилируются и выполняются
в песочнице (`dadl-plugin-wasm`): хуки валидации/компонентов работают с
ограничениями топлива/памяти, доступ к хост-импортам `env_read`/`fs_read`
контролируется разрешениями, а при ошибках выдаются диагностики
`DADL_INVALID_PLUGIN`/`DADL_WASM_PLUGIN_ERROR`.

Без `--model` человекочитаемый вывод перечисляет для каждого плагина
`id@version`, описание, секции/includes/requires (плюс `permissions`/`integrity`
для внешних плагинов); JSON выводит `{ "plugins": [manifest...] }`. С `--model`
разбирается документ модели, а его объявления `plugins` разрешаются относительно
стандартного реестра (развёртывание пресетов/зависимостей), и вывод включает
разрешённые плагины и `lock_hash` (`sha256:...` по версиям платформы/ABI/схемы,
ограничениям зависимостей и упорядоченным данным id/version/config/permissions/
integrity). С `--model` флаг `--write-lock` записывает/обновляет `dadl.lock` рядом с
моделью (или по `--lockfile <path>`), `--check-lock` (алиас `--frozen`) требует
актуальный валидный lock-файл без записи, а существующий соседний `dadl.lock`
автоматически проверяется в `dadl plugins --model`, `check`, `build`, `dev` и рантайме
`load_model`. Ошибки разрешения/lock печатают диагностики (в человекочитаемом режиме
путь/сообщение/код либо JSON `{valid:false,diagnostics}`) и завершаются с кодом `1`.

## `dadl build` — вывод статического сайта

Сборка модели с помощью плагина сайта (`@dadl/plugin-site` / `@dadl/preset-site`):

```bash
cargo run -p dadl-cli -- build examples/site/dadl.yaml --out dist
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist --format json
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist-site --base-path /dadl
```

Команда проверяет модель с учётом плагинов, рендерит маршруты/страницы сайта и
HTML `<head>`/`<body>`, включая узлы компонентов плагинов (`particle_wordmark`
из `@dadl/plugin-particle-wordmark` добавляет разметку, теги в `<head>` и
CSS/JS-ассеты), записывает встроенные/файловые/компонентные ассеты, а затем
собирает Markdown-страницы `docs` (боковая панель/оглавление/маршрутизация
ссылок/docs.css) через `@dadl/plugin-docs`, когда объявлен `docs`. Если сайт
объявляет `not_found: <page>`, рендерится `<out>/404.html`, который попадает в
сводный отчёт; `dadl-runtime --web-dir <out>` отдаёт его со статусом 404 для
неизвестных не-API путей. Невалидные модели, отсутствующие возможности или
секции site/docs, неизвестные компоненты, неверные свойства wordmark, небезопасные
пути и отсутствующие файлы ассетов/исходников завершаются с кодом `1` и
диагностиками. `--base-path <PATH>` добавляет публичный префикс URL к корнево-
абсолютным ссылкам/ресурсам site и docs, не меняя пути выхода; невалидное значение
завершается до записи файлов. Схемы см. в `docs/site.md`, `docs/docs-plugin.md` и
`docs/wordmark-plugin.md`.

## `dadl dev` — однокомандный запуск демо

Запуск модели + PostgreSQL + UI + предварительно заполненного демо-актора одной
командой:

```bash
pnpm install
cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100
```

Порядок работы:

- Модель по умолчанию — `./dadl.yaml`, если он существует, иначе
  `examples/issue-tracker/dadl.yaml`; `--model` переопределяет это, а невалидные
  модели печатают диагностики и завершаются с кодом `1`.
- URL базы данных берётся из `--database-url`, иначе из `DADL_DATABASE_URL`,
  иначе `postgres://postgres:postgres@localhost:55432/dadl_test`. Если
  подключиться не удалось и существует `compose.yaml` (и не задан `--no-docker`),
  `dadl dev` выполняет `docker compose up -d --wait` и повторяет попытку.
- `--ui web|studio|api` выбирает статический UI (по умолчанию `web`); если его
  `index.html` в dist отсутствует и не задан `--no-build`, выполняет
  `pnpm --dir apps/<web-runtime|studio> build`. `--web-dir` отдаёт указанную
  сборку.
- Когда модель объявляет `permissions` (и не задан `--no-seed`), команда создаёт
  или переиспользует роль (`--seed-role`, по умолчанию `admin`) и пользователя-
  актора (`--seed-name` по умолчанию `Demo Admin`, `--seed-email` по умолчанию
  `demo@example.com`) через транзакционные вставки в хранилище, заполняя
  обязательные строковые/email/enum-поля и учитывая значения по умолчанию.
- Печатает `Model`, `Database`, `URL` и данные актора `Actor role`/`Actor UUID`/
  `Actor URL` (`http://<bind>/?actor=<uuid>`). Адреса привязки, начинающиеся с
  `0.0.0.0`, печатаются как `127.0.0.1`.
- `--no-docker` и `--no-seed` отключают автоматический запуск compose и
  заполнение демо-данных.

## `dadl token` — выпуск bearer-токена

Выпуск подписанного runtime bearer-токена для UUID актора:

```bash
cargo run -p dadl-cli -- token --actor 33333333-3333-3333-3333-333333333333 \
  --secret my-secret --ttl-seconds 3600
# or with DADL_AUTH_SECRET set:
cargo run -p dadl-cli -- token --actor <uuid>
```

Печатает `dadl1.<base64url(payload)>.<base64url(hmac-sha256)>`. TTL по умолчанию —
3600 секунд; `--ttl-seconds 0` выпускает уже истёкший токен. Ошибки (невалидный
UUID актора, отсутствующий секрет) завершаются с кодом `1`. Используйте с
`dadl-runtime --token-secret <secret>` и `Authorization: Bearer <token>` (см.
`docs/runtime.md`).

## `dadl inspect` — инспектор модели

Вывод структурной сводки по валидной модели:

```bash
cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml --format json
```

Человекочитаемый вывод включает метаданные приложения, количество сущностей и
полей, поля каждой сущности с типами/ограничениями/вычисляемыми выражениями,
политики разрешений, переходы и действия workflow, страницы и навигацию views.
JSON-вывод сериализует `InspectReport`:

```json
{
  "application_id": "issue-tracker",
  "application_name": "Issue Tracker",
  "entity_count": 5,
  "field_count": 23,
  "computed_field_count": 6,
  "entities": [{"name": "issue", "id": "entity:issue", "fields": []}],
  "permissions": {"user_entity": "user", "role_field": "role", "role_name_field": "name", "policies": {}},
  "workflows": [{"entity": "issue", "field": "status", "initial": "open", "transitions": []}],
  "views": {"default": "issue_list", "navigation": [], "pages": []}
}
```

Невалидные модели печатают те же диагностики, что и `dadl check`, и завершаются
с кодом `1`.

## `dadl graph` — просмотр графа зависимостей

Показ зависимостей вычисляемых полей и порядка вычисления для каждой сущности:

```bash
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml --format json
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml --format mermaid
```

Пример человекочитаемого вывода:

```text
Entity order:
  evaluation order: greeting, subtotal, doubled
  - doubled = subtotal * 2
    dependencies: subtotal
    external inputs: none
  - subtotal = price * quantity
    dependencies: none
    external inputs: price, quantity
```

JSON сериализует `GraphReport { entities: [{ entity, evaluation_order, nodes: [{ field,
expression, dependencies, external_inputs }] }] }`. Mermaid выводит диаграмму
`flowchart LR` с рёбрами зависимостей вычисляемых полей (`dependency --> dependent`).
Для моделей без вычисляемых полей печатается `No computed fields.` / пустые
сущности.

## `dadl eval` — отладчик выражений

Компиляция и вычисление выражения в типовом окружении сущности с JSON-контекстом:

```bash
cargo run -p dadl-cli -- eval examples/computed-fields/dadl.yaml \
  --entity order \
  --expression "subtotal * 2" \
  --context '{"price":"10.5","quantity":2}'

cargo run -p dadl-cli -- eval examples/issue-tracker/dadl.yaml \
  --entity issue \
  --expression 'coalesce(assignee.name, "Unassigned")' \
  --context '{"title":"Fix","status":"open","assignee":null}' \
  --format json
```

Поведение:

- Контекст — это JSON-объект с ключами по именам полей сущности; неизвестные
  ключи или неверные JSON-типы дают `DADL_INVALID_CONTEXT`.
- Отсутствующие сохранённые поля по умолчанию равны null; отсутствующие поля
  ссылок принимают null-образный объект, чтобы работали вложенные пути/`coalesce`;
  значения ссылок в контексте принимают объекты или null.
- Значения контекста преобразуются по типу модели (integer, decimal
  string/number, boolean, date/datetime/string).
- Вычисляемые поля, на которые ссылается выражение, вычисляются автоматически в
  порядке зависимостей по контексту сохранённых полей, если только они не заданы
  явно в контексте; не связанные с выражением вычисляемые поля не вычисляются.
- JSON-вывод при успехе: `{ "valid": true, "entity", "expression", "type",
  "references", "value" }`; человекочитаемый вывод печатает `type`, `references`
  и `result`.
- Ошибки завершаются с кодом `1` с человекочитаемой ошибкой в stderr либо JSON
  `{ "valid": false, "error": { "code", "message" } }` в stdout с кодами
  `DADL_UNKNOWN_ENTITY`, `DADL_INVALID_CONTEXT`, `DADL_INVALID_EXPRESSION` и
  `DADL_EVAL_ERROR` (невалидные модели печатают обычные диагностики).

## `dadl plugin` — каркас внешнего плагина

Создание пакета внешнего WASM-плагина и пересборка его артефакта после
редактирования `plugin.wat`:

```bash
cargo run -p dadl-cli -- plugin init my-plugin --id @acme/my-plugin
cargo run -p dadl-cli -- plugin build my-plugin
```

`plugin init` записывает `manifest.json`, `plugin.wat`, скомпилированный
`plugin.wasm`, `model.yaml` и `README.md`; он отказывается перезаписывать
существующие файлы. `plugin build` компилирует `plugin.wat`, записывает артефакт
из поля манифеста `entry` и обновляет поле `integrity` с SHA-256. Запустите
созданный плагин с `--plugin-dir my-plugin`; ABI манифеста/WASM, разрешения,
ограничения и устранение неполадок см. в `docs/plugin-authoring.md`.

## `dadl migrate` — предпросмотр/применение миграций схемы

Планирование и применение миграций схемы PostgreSQL вне запуска сервера:

```bash
# preview only (no schema/migration writes)
cargo run -p dadl-cli -- migrate examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --dry-run --format json

# apply, supplying a required-field backfill value
cargo run -p dadl-cli -- migrate model.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --backfill note.status=active --format json

# opt in to destructive drops
cargo run -p dadl-cli -- migrate model.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --allow-destructive
```

Флаги включают `--app-id` (по умолчанию `application.id` модели), `--dry-run`,
`--allow-destructive`, повторяемый `--backfill entity.field=value`
(скаляры boolean/integer/quoted-string/bare-string), `--format human|json` и
общие параметры пула/TLS `--database-*`. Идентичное активное содержимое (без
учёта версии) обрабатывается как успешная операция без изменений; изменённые
модели увеличивают целевую версию (`active.version + 1`) и применяются через
`SchemaPlanner::plan_with_backfills`. Ошибки подключения/планирования/применения
завершаются с кодом `1` с JSON-ошибкой
`{valid:false,error:{code:"DADL_MIGRATION_ERROR",message}}` или человекочитаемой
ошибкой. Studio также предоставляет интерактивный предпросмотр/применение
миграций через локальный dev API (`docs/studio.md`), использующий тот же путь
планирования/применения к схеме хранилища/приложения запущенного runtime.

## `dadl init` — шаблоны проектов

Создание каталога нового проекта с валидным `dadl.yaml`:

```bash
cargo run -p dadl-cli -- init my-app
cargo run -p dadl-cli -- init my-issue-tracker --template issue-tracker
```

Шаблоны:

- `blank` (по умолчанию): минимальная модель `my-app` с сущностью `note`
  (`title`, `done`).
- `issue-tracker`: полный пример Issue Tracker с сущностями
  role/user/project/issue/comment, вычисляемыми полями, разрешениями, workflow и
  13 страницами views.

`dadl init` создаёт каталог, если его нет, записывает `dadl.yaml`, печатает
`Created <path> (template: <name>)` и отказывается перезаписывать существующий
`dadl.yaml` (код выхода `1`; существующий файл не изменяется). Ошибки файловой
системы завершаются с кодом `1`; неверное использование CLI или неверные имена
шаблонов — с кодом `2`.

## Рабочий процесс разработчика и горячая перезагрузка

```bash
cargo run -p dadl-cli -- init demo --template issue-tracker
cargo run -p dadl-cli -- check demo/dadl.yaml
cargo run -p dadl-cli -- inspect demo/dadl.yaml
cargo run -p dadl-cli -- graph demo/dadl.yaml --format mermaid
cargo run -p dadl-cli -- eval demo/dadl.yaml --entity issue \
  --expression 'concat(title, " [", coalesce(status, "open"), "]")' \
  --context '{"title":"Demo","status":"open"}'
```

Фронтенд-приложения используют dev-серверы Vite с горячей заменой модулей:

```bash
pnpm --dir apps/web-runtime dev
pnpm --dir apps/studio dev
```

Vite проксирует `/api` и `/health` на Rust runtime по адресу
`http://127.0.0.1:3000`. Продакшн-сборки отдаются с того же origin через
`dadl-runtime --web-dir <dist>` (см. `docs/web-runtime.md`).

DADL Studio (`apps/studio`) строится на этих возможностях CLI/библиотек через
локальный dev API runtime (`/api/dev/check`, `/graph`, `/eval`, `/templates`) и
предоставляет браузерный редактор с живой диагностикой, инспектором модели,
просмотром графа зависимостей и отладчиком выражений. Использование и форматы
dev-эндпоинтов см. в `docs/studio.md`.

## API библиотеки

`dadl-devtools` предоставляет:

- `inspect_model(&ApplicationModel) -> InspectReport`
- `dependency_graph(&ApplicationModel) -> Result<GraphReport, ToolError>`
- `evaluate_expression(&ApplicationModel, entity, expression, &serde_json::Value) ->
  Result<EvalReport, ToolError>`
- `TEMPLATES`, `template_by_name(name)` (встроенные корневые `templates/*/dadl.yaml`)

Анализатор предоставляет `entity_type_environment(model, entity)` для построения
того же защищённого от циклов типового окружения выражений, которое используется
при проверке вычисляемых полей и отладке.
