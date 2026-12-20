---
navTitle: "Авторинг плагинов"
---

# Руководство по авторингу плагинов DADL

Это руководство описывает авторинг внешних плагинов WebAssembly для ядра DADL: от
создания каркаса до валидации, блокировки и сборки сайта/компонентов. Об архитектуре ядра
и стандартных in-repo плагинах см. [`plugins.md`](plugins.md); о флагах CLI —
[`devtools.md`](devtools.md).

## Быстрый старт

Сгенерируйте работающий пакет внешнего плагина:

```bash
cargo run -p dadl-cli -- plugin init my-plugin --id @acme/my-plugin
```

Каркас записывает:

- `manifest.json` — метаданные плагина, возможности, разрешения, `entry` и SHA-256
  `integrity`; `version`, `dadl`, `manifest_version` и `abi` выводятся из
  централизованных констант контракта платформы/ABI;
- `plugin.wat` — исходник WAT, экспортирующий `dadl_validate` и `dadl_render_component`;
- `plugin.wasm` — скомпилированный артефакт, зафиксированный целостностью в манифесте;
- `model.yaml` — пример модели, включающей секцию `example` плагина и рендерящей
  `example_widget` через `@dadl/preset-site`;
- `README.md` — локальные команды пакета.

Запустите всё end-to-end:

```bash
cargo run -p dadl-cli -- plugins --plugin-dir my-plugin
cargo run -p dadl-cli -- check my-plugin/model.yaml --plugin-dir my-plugin
cargo run -p dadl-cli -- plugins --model my-plugin/model.yaml --plugin-dir my-plugin --format json
cargo run -p dadl-cli -- build my-plugin/model.yaml --out my-plugin/dist --plugin-dir my-plugin
```

Отредактируйте `plugin.wat`, затем перекомпилируйте и обновите целостность в манифесте:

```bash
cargo run -p dadl-cli -- plugin build my-plugin
```

`plugin init` отказывается перезаписывать существующие файлы. `plugin build` ожидает
`<dir>/plugin.wat` и `<dir>/manifest.json`, записывает артефакт `entry` из манифеста
(по умолчанию `plugin.wasm`) и обновляет `integrity` до нового дайджеста.

## Структура пакета и манифест

Каждый каталог `--plugin-dir` сканируется в отсортированном порядке на наличие `*.json`-манифестов. Каждый
манифест должен ссылаться на безопасный относительный `.wasm`-`entry` (относительно каталога
манифеста) и строку `integrity` вида `sha256:<64 lowercase hex>`, соответствующую
байтам артефакта.

```json
{
  "id": "@acme/my-plugin",
  "version": "0.1.0",
  "dadl": "^0.1",
  "manifest_version": 1,
  "abi": "^1.0",
  "description": "Example external DADL wasm plugin",
  "sections": ["example"],
  "components": ["example_widget"],
  "commands": [],
  "includes": [],
  "requires": [{ "id": "@dadl/plugin-site", "version": "^0.1" }],
  "permissions": {
    "filesystem": ["read:data/config.txt"],
    "network": ["http:api.example.com"],
    "environment": ["MY_PLUGIN_TOKEN"]
  },
  "entry": "plugin.wasm",
  "integrity": "sha256:..."
}
```

Поля:

- `id`, `version`, `dadl` (semver-требование к платформе/ядру), `manifest_version` (`1`),
  `abi` (semver-требование ABI хоста вроде `^1.0`), `description` — обязательны;
- `sections`, `components`, `commands` — объявления возможностей, используемые для
  управления возможностями модели и диспетчеризации компонентов;
- `includes`/`requires` — записи пресетов/зависимостей, разрешаемые транзитивно; каждая
  запись — строковый id (устаревшая форма без ограничения) или `{id, version}` с
  semver-требованием вроде `^0.1`; конфликтующие транзитивные ограничения ломают разрешение;
- `permissions` — необязательные типизированные списки, проверяемые при загрузке:
  - `filesystem`: `read:<safe-relative-path>` / `write:<safe-relative-path>` / `read:*`
    / `write:*`;
  - `network`: `http:<host>` / `http:*`;
  - `environment`: имя переменной окружения или `*`;
- `entry` — обязательный безопасный относительный путь `.wasm` (без ведущего `/`, `..`, обратных косых черт);
- `integrity` — обязательный `sha256:<64 lowercase hex>`, соответствующий артефакту.

Загрузка отклоняет неизвестные ключи манифеста, отсутствующий/неподдерживаемый
`manifest_version` или несовместимый `abi`, невалидные версионные требования зависимостей,
невалидные записи разрешений, небезопасные/отсутствующие записи, некорректный integrity,
несовпадения дайджеста, невалидные модули и невалидную semver/совместимость с платформой с
диагностикой `DADL_INVALID_PLUGIN` по путям `external.<manifest>...`.

Разрешённые строки lock-файла плагинов включают версии контрактов, ограничения зависимостей,
разрешения и integrity:

```text
@acme/my-plugin@0.1.0#dadl=^0.1#abi=^1.0#manifest_version=1#requires=@dadl/plugin-site@^0.1#permissions=filesystem[read:data/config.txt];network[http:api.example.com];environment[MY_PLUGIN_TOKEN]#integrity=sha256:...
```

Изменение версии платформы/ABI, ограничений зависимостей, разрешения, конфигурации или
дайджеста артефакта меняет детерминированный хеш lock-файла и `dadl.lock`. Записывайте/обновляйте
соседний lock-файл командой `dadl plugins --model <model> --write-lock`, проверяйте его в CI
через `--frozen`/`--check-lock` (опционально `--lockfile <path>`) и полагайтесь на
автоматическую проверку в `dadl check`/`build`/`dev` и рантайме `load_model`, когда рядом
существует `dadl.lock`.

## ABI WASM-хоста

Хост (`dadl-plugin-wasm`) выполняет внешние модули в песочнице `wasmi`:

- каждый вызов хука использует свежее хранилище/экземпляр (никаких утечек состояния между вызовами);
- ограничения ресурсов: 1 000 000 топлива, 1 MiB линейной памяти;
- не связывается ни один импорт, кроме ограниченных разрешениями `dadl.env_read`,
  `dadl.fs_read` и `dadl.http_get` (см. ниже);
- гость должен экспортировать `memory` плюс функцию(и) хуков, которые он реализует:

```wat
(export "dadl_validate" (func (param i32 i32) (result i64)))
(export "dadl_render_component" (func (param i32 i32) (result i64)))
```

### Кодирование входа

Перед вызовом хука хост:

1. сериализует входное значение JSON;
2. отклоняет входы больше 8 KiB;
3. записывает байты UTF-8 по смещению линейной памяти гостя `1024`;
4. вызывает экспортированную функцию с `(input_ptr = 1024, input_len)`.

Формы входа:

```json
// dadl_validate
{ "section": "example", "root": { "example": { "...": "..." } } }
```

`root` — полный корень документа, преобразованный в JSON; `example` — имя объявленной секции.

```json
// dadl_render_component
{ "component": "example_widget", "props": { "label": "Hello" } }
```

`props` равно `null`, если не указано. Хуки запускаются только когда модель объявляет секцию или
страница сайта использует компонент, перечисленный в `capabilities` плагина.

### Кодирование выхода

Хук возвращает `i64`, упаковывающий указатель и длину в байтах:

```text
packed = (response_ptr as u64 << 32) | (response_len as u64 as u32)
```

Хост читает `response_len` байт (максимум 256 KiB) по `response_ptr` внутри памяти
гостя, требует валидный JSON UTF-8 и отображает ответ:

```json
// dadl_validate response
{
  "diagnostics": [
    { "code": "DADL_EXAMPLE_ERROR", "path": "example.rule", "message": "rule failed" }
  ]
}
```

Пустой массив `diagnostics` означает, что секция валидна. Сообщённые диагностики присоединяются
к обычным диагностикам анализатора и приводят к ошибке валидации/сборки как обычно.

```json
// dadl_render_component response
{
  "handled": true,
  "html": "<div class=\"example-widget\">Rendered by wasm plugin</div>",
  "head_html": "<style>.example-widget{padding:1rem}</style>",
  "assets": [
    { "path": "assets/example-widget.css", "content": ".example-widget{}" }
  ]
}
```

Верните `{ "handled": false }`, чтобы отклонить имя компонента. `html` вставляется в
страницу, `head_html` — в `<head>`, а `assets` проверяются как безопасные относительные выходные
пути и объединяются/дедуплицируются сборщиком сайта.

### Ресурсы и поведение при сбоях

- невалидный модуль при загрузке -> `DADL_INVALID_PLUGIN` по
  `external.<manifest>.entry`;
- ловушка, исчерпание топлива, лимит памяти, отсутствующий экспорт/memory, выход за границы ответа,
  невалидный JSON или некорректная форма ответа -> `DADL_WASM_PLUGIN_ERROR` по пути секции
  или компонента (без паники, без частичного вывода);
- плагин не может читать файлы/env/сеть хоста, если он не объявил разрешения и не вызвал
  разрешённый импорт хоста.

## Импорты хоста, ограниченные разрешениями

Импорты объявляются из модуля `dadl`. Существуют только эти функции:

```wat
(import "dadl" "env_read" (func $env_read (param i32 i32) (result i64)))
(import "dadl" "fs_read" (func $fs_read (param i32 i32) (result i64)))
(import "dadl" "http_get" (func $http_get (param i32 i32) (result i64)))
```

Все они принимают `(ptr, len)`, указывающие на UTF-8 ключ/путь/URL в памяти гостя, и возвращают
упакованное значение `(ptr << 32) | len`, записанное хостом по смещению гостя `16384` (максимум
16 KiB), или `0` при отказе/отсутствии/невалидности.

- `env_read` разрешён только когда `permissions.environment` содержит точный ключ или
  `*`; он читает переменную окружения процесса хоста и возвращает её значение.
- `fs_read` разрешён только для безопасного относительного пути, соответствующего записи
  `permissions.filesystem` `read:<path>` (или любого безопасного пути, когда объявлено `read:*`).
  Разрешённый канонический файл должен оставаться внутри каталога манифеста плагина
  и иметь размер не более 16 KiB; иначе возвращается `0`.
- `http_get` выполняет блокирующий HTTP(S) GET с таймаутами подключения/чтения 5 секунд и
  ограничением тела ответа 16 KiB. Он разрешён только когда `permissions.network` в манифесте
  содержит `http:<host>`, совпадающий с хостом URL (без учёта регистра),
  или `http:*`; запрещённые хосты завершаются ошибкой до открытия любого соединения. Только 2xx-ответы
  возвращают байты тела; редиректы не отслеживаются, а ошибки/слишком большие ответы возвращают
  `0`.
- Разрешения `write:<path>` валидируются, но импорт записи в файловую систему пока не экспонируется.

### Пример WAT

Сгенерированный `plugin.wat` показывает оба хука со статическими JSON-ответами:

```wat
(module
  (memory (export "memory") 2)
  (data (i32.const 40960) "{\"diagnostics\":[]}")
  (data (i32.const 41100) "{\"assets\":[],\"handled\":true,\"head_html\":\"<style>.example-widget{padding:1rem;border:1px solid #7cc2f5;border-radius:8px}</style>\",\"html\":\"<div class=\\\"example-widget\\\">Rendered by wasm plugin</div>\"}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (i64.const 175921860444178))
  (func (export "dadl_render_component") (param i32 i32) (result i64)
    (i64.const 176523155865799))
)
```

Для реальной логики скомпилируйте Rust/C/Zig/WAT в `.wasm` без WASI, экспортирующий `memory`,
`dadl_validate`/`dadl_render_component` с сигнатурой `(i32, i32) -> i64` и
импортирующий только разрешённые функции хоста `dadl`. Обновите возможности `manifest.json` и
`permissions`, чтобы они соответствовали потребностям модуля.

Если вы редактируете только `plugin.wat`, запустите `dadl plugin build <dir>` (использует встроенный
компилятор `wat`) или замените `plugin.wasm` и пересчитайте дайджест вручную:

```powershell
(Get-FileHash plugin.wasm -Algorithm SHA256).Hash.ToLower()
# prefix with sha256:
```

```bash
sha256sum plugin.wasm
```

и укажите `"integrity": "sha256:<lowercase-hex>"` в `manifest.json`.

## Рабочий процесс CLI

```bash
# list standard + external manifests (permissions/integrity shown)
dadl plugins --plugin-dir ./my-plugin

# resolve a model's plugins and lock hash
dadl plugins --model ./my-plugin/model.yaml --plugin-dir ./my-plugin --format json

# validate with external section hooks
dadl check ./my-plugin/model.yaml --plugin-dir ./my-plugin

# build pages with external component hooks
dadl build ./my-plugin/model.yaml --out ./my-plugin/dist --plugin-dir ./my-plugin

# other plugin-aware commands accept the same flag
dadl inspect ./model.yaml --plugin-dir ./my-plugin
dadl plugin build ./my-plugin
```

`--plugin-dir` является глобальным и повторяемым для `check`, `build`, `plugins`, `inspect`,
`graph`, `eval` и `dev`.

## Авторинг in-repo Rust-плагина

Стандартные плагины живут в Rust-крейтах и регистрируют манифесты/хуки ядра напрямую. См.
`crates/dadl-plugin-wordmark` (хук компонента + ассеты), `crates/dadl-plugin-site`
(валидация секции + сборка) и `crates/dadl-standard-plugins` (реестр/пресеты):

1. Создайте крейт, зависящий от `dadl-kernel`/`dadl-model`/`dadl-parser`.
2. Постройте `PluginManifest` (`PluginManifest::new(...)`, `with_requires`/`with_includes`,
   возможности sections/components/commands).
3. Реализуйте `dadl_kernel::Plugin`:
   - `manifest(&self)`;
   - `validate_section(&self, section, root, diagnostics)` для пользовательских корневых секций;
   - `render_component(&self, component, props)` для компонентов сайта.
4. Зарегистрируйте его через `PluginRegistry::register_plugin(Arc::new(MyPlugin))` или добавьте его в
   `dadl-standard-plugins` / пресет, если он должен быть стандартным.
5. Добавьте тесты анализатора/сборки, как в `crates/dadl-plugin-docs` и `crates/dadl-plugin-site`.

In-repo плагины — доверенный код в том же процессе; внешние плагины должны использовать формат
WASM-пакета, чтобы применялись целостность, ограничения и импорты, ограниченные разрешениями.

## Диагностика и устранение неполадок

| Симптом / код | Причина | Исправление |
|---|---|---|
| `DADL_INVALID_PLUGIN` по `external.<manifest>.entry` | отсутствующая/небезопасная запись, отсутствующий артефакт, невалидный wasm-модуль | оставьте entry безопасным относительным `.wasm`, скомпилируйте валидный модуль |
| `DADL_INVALID_PLUGIN` по `external.<manifest>.integrity` | некорректный дайджест или артефакт изменился | перезапустите `dadl plugin build <dir>` или обновите дайджест |
| `DADL_INVALID_PLUGIN` по `external.<manifest>.permissions.*` | неподдерживаемый синтаксис разрешений | используйте путь `read:/write:` или `*`, `http:<host>`, имя env |
| `DADL_INVALID_PLUGIN` по `external.<manifest>.<key>` | неизвестное поле манифеста | удалите опечатку/неподдерживаемое поле |
| `DADL_WASM_PLUGIN_ERROR` по секции/компоненту | ловушка, исчерпание топлива/памяти, отсутствующий экспорт/memory, некорректный JSON ответа, слишком большой ответ | проверьте экспорты/сигнатуры, форму/размер ответа, циклы/топливо |
| `DADL_MISSING_CAPABILITY` по секции | модель объявляет секцию без включения плагина, указанного в манифесте | добавьте id плагина в `plugins` модели или используйте `--plugin-dir` для внешнего пакета |
| `DADL_UNKNOWN_PLUGIN` | манифест плагина не загружен | передайте `--plugin-dir <dir>`, содержащий его `*.json`-манифест |
| `DADL_WASM_DIAGNOSTIC`/код диагностики плагина | хук вернул диагностику валидации | изучите путь/сообщение из ответа гостя |

Подробности об архитектуре/безопасности см. в [`plugins.md`](plugins.md) и
[`diagnostics.md`](diagnostics.md).
