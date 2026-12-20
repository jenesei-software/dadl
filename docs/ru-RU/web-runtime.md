---
navTitle: "Веб-runtime"
---

# Веб-runtime DADL

`apps/web-runtime` — это UI Runtime для DADL на React + TypeScript. Он загружает
`ApplicationModel` (включая `views`) из `GET /api/model` и отрисовывает навигацию,
страницы-таблицы, страницы-карточки и страницы-формы поверх существующего HTTP
API Runtime.

## Стек и рабочая область

- Рабочая область фронтенда: `pnpm-workspace.yaml`, скрипты корневого
  `package.json` и `apps/web-runtime` (React 19, TypeScript, Vite, Vitest +
  Testing Library).
- Инструменты SDD по-прежнему используют только закреплённые `npx`/Node-скрипты;
  зависимости фронтенда — это зависимости приложения, зафиксированные в
  `pnpm-lock.yaml`.
- Точка входа в браузере: `src/main.tsx` -> `App` -> `TablePage` / `CardPage` /
  `FormPage`.
- API-клиент: `src/api.ts` (`DadlApi`, структурированная `ApiRequestError`).
- Вычисление условий: `src/conditions.ts` (`visible_when`).
- Dev-сервер Vite проксирует `/api` и `/health` на `http://127.0.0.1:3000`.

## Команды

Установите зависимости фронтенда один раз:

```bash
pnpm install
```

Запуск проверок и сборки фронтенда:

```bash
pnpm --dir apps/web-runtime test
pnpm --dir apps/web-runtime build
```

Запуск dev-сервера (API runtime должен слушать `127.0.0.1:3000`):

```bash
pnpm --dir apps/web-runtime dev
```

или из корня репозитория:

```bash
pnpm web:dev
pnpm web:test
pnpm web:build
```

## Быстрый старт с `dadl dev`

```bash
pnpm install
cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100
```

`dadl dev` собирает это приложение, если `apps/web-runtime/dist` отсутствует,
запускает PostgreSQL через `compose.yaml` при необходимости, создаёт демо-актора
и печатает URL и UUID актора. Ручные шаги ниже показывают базовые компоненты и
параметры.

## Отдача собранного UI через runtime

Соберите фронтенд, затем запустите `dadl-runtime` с `--web-dir`:

```bash
pnpm --dir apps/web-runtime build
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/web-runtime/dist
```

Runtime отдаёт собранные ассеты из `--web-dir` с SPA-фолбэком на `index.html`
для не-API путей, при этом `/health`, `/api/model` и маршруты API сущностей
сохраняют приоритет. Запуск завершается ошибкой, если `--web-dir` не существует.
Без `--web-dir` поведение API не меняется.

## Актор и разрешения

`examples/issue-tracker/dadl.yaml` объявляет `permissions`, поэтому эндпоинтам
сущностей нужен `X-DADL-Actor: <user-record-uuid>` или bearer-токен runtime.
Веб-runtime:

- предоставляет поля **Actor (UUID)**, **Bearer token** и **Refresh token** в
  верхней панели; **Apply** сохраняет их в `localStorage["dadl.actor"]` /
  `localStorage["dadl.token"]` / `localStorage["dadl.refresh_token"]` и запускает
  перезагрузку текущей страницы;
- также принимает `?actor=<uuid>` / `?token=<token>` / `?refresh_token=<token>` в
  URL как начальные учётные данные;
- **Refresh** отправляет refresh-токен на `/api/auth/refresh`, сохраняет
  обновлённые access/refresh-токены и переключает последующие запросы на новый
  bearer-токен; **Sign out** отправляет текущий access-токен на
  `/api/auth/revoke` и очищает поля токена/актора и учётные данные в localStorage;
- отправляет `Authorization: Bearer <token>` в запросах API сущностей, когда
  задан токен (токен имеет приоритет над `X-DADL-Actor`); иначе отправляет
  `X-DADL-Actor` только когда значение актора не пустое;
- отображает структурированные ошибки API (например, `401 UNAUTHENTICATED`,
  `403 FORBIDDEN`, `409 INVALID_TRANSITION`, `422 WORKFLOW_VIOLATION`) в баннере,
  включая ошибки refresh/sign-out.

Bearer/refresh-токены выпускаются командой
`dadl token --actor <uuid> --secret <secret>` (добавьте `--refresh` для
refresh-токена; см. `docs/runtime.md`). Хранение токенов использует localStorage,
как и поле актора; в продакшне используйте короткие TTL и доверенных клиентов.

Когда в runtime настроен вход через OIDC (`--oidc-client-id` +
`--oidc-redirect-uri` + эндпоинты/discovery; см. `docs/runtime.md`), UI
запрашивает `GET /api/auth/oidc/config` и показывает **Sign in with OIDC**. При
нажатии генерируются state и PKCE S256 verifier/challenge (сохраняются в
`sessionStorage["dadl.oidc.session"]`) и выполняется перенаправление на эндпоинт
авторизации IdP с `response_type=code`, `client_id`, `redirect_uri`, `scope`,
`state`, `code_challenge` и `code_challenge_method=S256`. При callback
(`?code=&state=`) UI проверяет state, вызывает `POST /api/auth/oidc/exchange` с
сохранёнными verifier/redirect URI, сохраняет возвращённые access/refresh-токены
в localStorage, удаляет параметры callback из URL и показывает ошибки OIDC или
несовпадение state, не сохраняя токены. Альтернативно можно вставить OIDC JWT
или полученный access-токен в поле Bearer token (runtime проверяет его через
JWKS).

Создайте начальные записи актора/роли после того, как runtime создал схему (схема
для `application.id: issue-tracker` называется `dadl_issue_tracker`):

```sql
INSERT INTO dadl_issue_tracker.role (_id, name) VALUES
  ('11111111-1111-1111-1111-111111111111', 'admin'),
  ('22222222-2222-2222-2222-222222222222', 'member')
ON CONFLICT (_id) DO NOTHING;

INSERT INTO dadl_issue_tracker.user (_id, name, email, role) VALUES
  ('33333333-3333-3333-3333-333333333333', 'Root', 'root@example.com',
   '11111111-1111-1111-1111-111111111111')
ON CONFLICT (_id) DO NOTHING;
```

Затем введите `33333333-3333-3333-3333-333333333333` в поле Actor (или откройте
`http://127.0.0.1:3000/?actor=33333333-3333-3333-3333-333333333333`).

## Пошаговый пример с Issue Tracker

1. Запустите PostgreSQL и `dadl-runtime`, как показано выше, затем создайте
   актора/роль администратора.
2. Откройте UI и примените UUID актора администратора. Навигация показывает
   **Issues**, **Projects**, **Comments**, **Users** и **Roles**.
3. Таблица **Issues**:
   - показывает `title`, `status`, `priority`, вычисляемые
     `project_label`/`assignee_label`/`display` и условную колонку `resolution`
     (видна, когда есть завершённая задача);
   - фильтры: `Status` (`eq`/`ne`/`in`/`isnull`), `Title` (`eq`/`ne`),
     `Assignee` (`isnull`), применяются через `POST /api/entities/issue/query` с
     пагинацией;
   - действия: **New Issue** (вверху) и для каждой строки **Open**, **Edit**,
     **Delete** (Delete скрыт для завершённых задач `done` через
     `visible_when`).
4. **New Issue** открывает форму с полями title, assignee, project, priority,
   status и условным resolution. Изначально `resolution` скрыт; выбор
   `status = done` показывает его. При отправке через
   `POST /api/entities/issue` передаются только видимые поля; отсутствующий/null
   status запускает workflow в состоянии `open`.
5. **Edit** открывает форму со значениями записи и версией. Отклонённый переход
   состояния показывает ошибку бэкенда (например, `INVALID_TRANSITION` или
   `WORKFLOW_VIOLATION`); допустимый переход обновляет запись и переходит к
   представлению карточки. `in_progress -> done` применяет workflow
   `set: resolution = done`.
6. **Open** отрисовывает карточку с сохранёнными + вычисляемыми полями,
   условным `resolution` и действиями **Edit**, **Delete** (скрыт для done),
   **Back**.
7. Таблица/форма/карточка **Projects** управляет полями проекта `name`,
   `description`, `owner`, `status` и вычисляемым `owner_label` с фильтрами по
   статусу/имени.
8. Таблица/форма/карточка **Comments** управляет полями `body`, `issue`,
   `author`, вычисляемыми `author_label`/`summary`, с фильтрами `isnull` по
   issue/author.
9. Страницы **Users** / **Roles** показывают список записей и открывают формы
   создания/редактирования; поля-ссылки загружают целевые записи в select (с
   откатом на ввод UUID, если это недоступно).

## Детали поведения

- **Темы и токены дизайна**: `views.theme.mode` (`light`/`dark`/`system`, по
  умолчанию `system`) и `views.theme.tokens` применяются к оболочке приложения
  как `data-theme="light|dark"` и встроенные CSS-переменные `--dadl-<token>`,
  переопределяющие встроенные значения по умолчанию для светлой/тёмной темы.
  Селектор **Theme** в верхней панели (`System`/`Light`/`Dark`) переопределяет
  предпочтение модели/по умолчанию и сохраняется в `localStorage["dadl.theme"]`;
  `system` следует `prefers-color-scheme`.
- **Пользовательские компоненты и вложенные макеты**: `views.components`
  объявляет переиспользуемые панели отображения, привязанные к сущности; страницы
  card/form могут рендерить рекурсивные `sections` (`layout`:
  `stack`/`grid`/`columns`), содержащие поля, панели компонентов той же сущности
  (`aria-label="Component <name>"`) и вложенные секции. Секции карточки могут
  отображать сохранённые/вычисляемые поля; поля секций формы участвуют в
  `visible_when`, инициализации черновика, отправке обязательных полей и
  валидации так же, как поля верхнего уровня (с дедупликацией, если одно и то же
  поле встречается в обоих местах).
- **Подсказки разрешений:** когда `/api/auth/me` сообщает
  `permissions_enabled`, верхняя панель показывает бейдж `Role: <role>` (или
  `Role: not signed in`). Статические подсказки по ролям/действиям отключают
  запрещённые кнопки действий create/view/edit/delete (`New Issue`, действия
  строк/карточек, отправка формы) с описательным `title` и отрисовывают видимую
  сводку `Permission hints` со списком запрещённых действий (например,
  `Role admin cannot delete issue`). Разрешённые действия остаются активными;
  условия `where` по-прежнему проверяются сервером. Если `/api/auth/me`
  недоступен/404 или разрешения отключены, подсказки не показываются и поведение
  не меняется.
- **Навигация**: элементы боковой панели из `views.navigation`; при запуске
  отрисовывается `views.default`.
- **Таблицы**: колонки используют `label` или человекочитаемые имена полей;
  значения ячеек объединяют сохранённые `fields` и `computed`; `visible_when`
  вычисляется для каждой записи для колонок и действий (заголовок колонки скрыт,
  если ни одна строка его не удовлетворяет).
- **Фильтры**: селекторы операторов используют объявленные операторы; пустые
  поля ввода пропускаются; `in` принимает значения через запятую; `isnull`
  использует выбор null/not-null; типизированные значения преобразуются по типам
  полей модели перед запросом.
- **Карточки**: поля и действия учитывают `visible_when`; значения форматируют
  null как `—`, булевы как `true`/`false`, объекты как JSON. Карточки также
  предоставляют **History** (загружает
  `GET /api/entities/{entity}/{id}/history` и отрисовывает строки переходов
  from/to/actor/role/occurred_at) и **Export CSV** (запрашивает `?format=csv` с
  текущими учётными данными и скачивает `<entity>-<id>-history.csv` через Blob).
  Ошибки загрузки истории и экспорта отображаются в баннере ошибок карточки;
  сама запись остаётся видимой.
- **Формы**: поля ввода по типу модели (`string`/`email`/`text`/`integer`/`decimal`/
  `boolean`/`date`/`datetime`/`enum`/`reference`); select ссылок загружает до 100
  целевых записей; `visible_when` следует живым значениям черновика (с
  использованием вычисляемых значений записи при редактировании); скрытые поля
  исключаются из полезной нагрузки; пустые поля ввода превращаются в `null`;
  `PATCH` при редактировании включает `version`; успех открывает представление
  карточки сущности, если оно объявлено, иначе страницу отмены/по умолчанию.
- **Действия**: `create`/`edit` переходят к целевой форме (edit передаёт id/mode
  записи); `view` открывает целевую карточку; `delete` вызывает
  `DELETE ...?version=n` и обновляет страницу или возвращается назад; `back`
  переходит к целевому или резервному представлению.
- **Нет views**: если у `/api/model` нет секции `views`, приложение показывает
  поясняющее сообщение о пустом состоянии.

## Тесты и ограничения

- Компонентные тесты (`src/App.test.tsx`) используют поддельный API с состоянием
  для проверки загрузки модели, потока 401 для актора и передачи заголовков,
  вычисляемых значений/условий таблиц, типизированных фильтров, пагинации, форм
  создания/редактирования с условными полями и отображением ошибок workflow,
  действий карточки/удаления/возврата, панели истории записи/экспорта CSV,
  состояния без views, редиректа/обмена в callback/обработки ошибок OIDC PKCE,
  режимов/токенов темы, пользовательских компонентов/вложенных секций и подсказок
  ролей/разрешений.
- Rust-тесты (`crates/dadl-runtime/tests/web_hosting.rs`) проверяют отдачу
  статических ассетов, SPA-фолбэк, приоритет API и ошибку запуска при
  отсутствующем каталоге.
- Браузерный E2E (`e2e/web-runtime.spec.ts`) запускается с Playwright:
  `pnpm --dir apps/web-runtime e2e` собирает SPA, запускает детерминированный
  сервер-фикстуру (`e2e/fixture-server.mjs`, отдающий `dist/` плюс mock-
  эндпоинты model/auth/entity/history) и управляет реальным Chrome через вход по
  refresh-токену/localStorage, навигацию по таблицам/карточкам, панель History,
  скачивание CSV и выход из системы. Playwright по умолчанию использует
  системный канал Chrome; переопределите через `PLAYWRIGHT_CHANNEL` (например,
  `chromium` после установки браузеров).
- Вне рамок этого этапа: визуальный редактор DADL Studio, повторяемые/динамические
  пользовательские компоненты между сущностями, предпросмотр подсказок разрешений
  `where` для отдельных записей и E2E против живого runtime с PostgreSQL/живого
  IdP.
