# Плагин документации

Статус: реализовано (`add-docs-plugin`, двуязычная локализация в
`add-bilingual-structured-docs`).

`@dadl/plugin-docs` превращает исходники Markdown в статические страницы документации
в рамках сборки сайта. Требует `@dadl/plugin-html` и `@dadl/plugin-site`;
`@dadl/preset-site` включает docs вместе с site/html/particle-wordmark.

Устаревшая одноязычная конфигурация остаётся допустимой:

```yaml
version: 1
plugins:
  - "@dadl/preset-site"
application:
  id: dadl-site
  name: DADL Website
site:
  # landing pages/routes/assets
docs:
  title: Documentation
  brand: DADL
  base_path: /docs
  # source_root: ../.. # optional, model-relative trusted directory
  sources:
    - README.md
    - docs/*.md
  overview: README.md
  # optional:
  # stylesheets: [/custom.css]
  # scripts: [/custom.js]
```

Локализованная документация задаёт упорядоченный список `locales` вместо `sources`/
`overview` верхнего уровня:

```yaml
docs:
  brand: DADL
  base_path: /docs
  source_root: ../..
  locales:
    - code: en-US
      label: English
      lang: en-US
      title: Documentation
      sources:
        - docs/en-US/README.md
        - docs/en-US/*.md
      overview: docs/en-US/README.md
      navigation:
        - title: Getting started
          items: [overview, concept]
        - title: Guide
          items: [language, runtime, studio]
    - code: ru-RU
      label: Русский
      lang: ru-RU
      title: Документация
      sources:
        - docs/ru-RU/README.md
        - docs/ru-RU/*.md
      overview: docs/ru-RU/README.md
      navigation:
        - title: Начало работы
          items: [overview, concept]
        - title: Руководство
          items: [language, runtime, studio]
```

Без возможности docs (`@dadl/plugin-docs` или `@dadl/preset-site`) объявление `docs`
падает с `DADL_MISSING_CAPABILITY` по пути `docs`.

## Правила конфигурации

- `title`: необязательная непустая строка, по умолчанию `Documentation`.
- `brand`: необязательная непустая строка, по умолчанию `DADL`.
- `base_path`: безопасный абсолютный не-корневой путь (по умолчанию `/docs`); без
  `..`, query и wildcard. Это путь монтирования/вывода документации; если модель
  объявляет валидный `site.base_path` (или используется `dadl build --base-path`),
  генерируемые URL документации наследуют этот публичный префикс, а выходные файлы
  остаются под `docs.base_path` (`docs/...`).
- `source_root`: необязательный путь каталога относительно модели (по умолчанию:
  каталог модели). Сегменты `..` разрешены, чтобы модель в `examples/website` могла
  включать документацию репозитория через `source_root: ../..`; абсолютные пути,
  обратные слеши, wildcard, query и завершающие слеши отклоняются. Отсутствующий/
  некаталожный корень даёт `DADL_INVALID_DOCS` по `docs.source_root` до записи файлов.
- `sources`: обязательная непустая последовательность безопасных относительных
  `.md` путей или шаблона с одной `*` в имени файла, например `docs/*.md` (wildcard
  допускается только в последнем компоненте); пути/шаблоны разрешаются относительно
  `source_root` (или каталога модели, если не задан). Обязателен для каждой локали при
  использовании `locales`; `sources`/`overview` верхнего уровня нельзя сочетать с
  `locales`.
- `overview`: необязательный безопасный относительный `.md` путь, выбирающий, какой
  исходник становится страницей `overview` (по умолчанию `README.md`, если найден,
  иначе первый отсортированный файл).
- `stylesheets` / `scripts`: необязательные последовательности непустых URL,
  добавляемых на страницы документации.
- `locales`: необязательная непустая упорядоченная последовательность описаний
  локалей с уникальными BCP-47-кодами (`en-US`, `ru-RU`), необязательными
  `label`/`lang`/`title` (по умолчанию код / `title` верхнего уровня), обязательным
  `sources`, необязательным `overview` и необязательной сгруппированной `navigation`
  (`{title, items}`, где items — уникальные slug страниц в нижнем регистре). Первая
  локаль — локаль по умолчанию и выводится в `base_path`; остальные выводятся в
  `base_path` с кодом локали.

Неизвестные ключи или недопустимые/отсутствующие источники, корни, overview, коды
локалей, дубли slug/пунктов навигации либо пункты навигации на неизвестный slug дают
локализованные по пути диагностики `DADL_INVALID_DOCS` (`docs`, `docs.sources.N`,
`docs.locales.N.code`, `docs.locales.N.navigation.G.items.I` и т.д.). Разрешение,
чтение, рендеринг и валидация исходников выполняются до записи любых файлов
документации.

## Сгенерированный вывод

Для каждой локали и найденного исходника:

- overview локаль по умолчанию: slug `overview` -> `{base_rel}/index.html` (например
  `docs/index.html`);
- остальные документы локали по умолчанию: строчное имя файла ->
  `{base_rel}/{slug}/index.html`;
- дополнительные локали используют то же отображение под `{base_rel}/{code}/...`
  (например `/docs/ru-RU/index.html`, `/docs/ru-RU/language/index.html`);
- `{base_rel}/docs.css` — тёмная адаптивная таблица стилей документации, а
  `{base_rel}/docs.js` — сгенерированный индекс поиска по локалям и скрипт
  поиска/Mermaid/мобильного меню.

Каждая страница включает:

- локализованные `<html lang="...">`/`data-docs-locale`, метаданные
  title/description/Open Graph/Twitter из необязательного YAML front matter
  (`title`, `seoTitle`, `description`) с запасным вариантом H1/первый абзац; front
  matter не отображается в теле статьи;
- самостоятельный HTML с тёмной оболочкой документации, брендом/локализованным
  заголовком в верхней панели, ссылками верхнеуровневых групп, переключателем локали
  (`EN-US` / `RU-RU`) с сохранением текущего slug (или переходом на overview этой
  локали) и локализованной ссылкой `Landing`/`На главную`;
- адаптивная мобильная навигация: локализованная кнопка `Menu`/`Меню`
  (`aria-controls`/`aria-expanded`) открывает боковую панель (`#docs-sidebar`) как
  фиксированный вертикальный drawer с поиском/сгруппированными ссылками; верхняя
  панель на телефоне остаётся компактной в одну строку (заголовок скрыт,
  переключатель языка и ссылка на главную не переносятся), а статья видна сразу.
  `docs.js` переключает drawer, закрывает его по Escape и блокирует прокрутку body
  при открытии; десктопный макет не меняется;
- UI поиска в боковой панели и сгруппированную навигацию из `navigation` (маркер
  активной страницы, локализованная запасная группа для не перечисленных документов
  или плоский устаревший список без navigation) и контейнер результатов поиска по
  локали;
- HTML Markdown (pulldown-cmark GFM таблицы, зачёркивание, task lists, сноски);
- id заголовков H2/H3 и локализованные подписи оглавления;
- blockquote с `Note`/`Tip`/`Warning`/`Danger` (и русскими
  `Примечание`/`Совет`/`Внимание`/`Осторожно`), оформленные как callout-блоки;
- блоки `mermaid` в виде контейнеров `.mermaid` с читаемым запасным исходником;
  `docs.js` лениво загружает Mermaid и выставляет состояние rendered/error;
- внутренние относительные `.md` ссылки переписываются внутри текущей локали
  (overview -> `{locale_base}/`, остальные документы -> `{locale_base}/{slug}/`);
  якоря сохраняются; внешние http(s)/mailto ссылки получают
  `target="_blank" rel="noopener noreferrer"`.

`dadl build <model> --out <dist>` объединяет отчёты site и docs
(`pages`/`assets` сортируются/дедуплицируются) и записывает оба в `<dist>`.
Устаревшие одноязычные модели сохраняют те же пути страниц и ресурс `docs/docs.css`,
а также выводят `docs/docs.js` для поиска/Mermaid.

При base path сайта `/dadl` (из `site.base_path` или CLI `--base-path`, например
`dadl build examples/website/dadl.yaml --out dist-site --base-path /dadl`) страницы
документации по-прежнему записываются в `docs/index.html`, `docs/<slug>/index.html` и
`docs/ru-RU/...`, а URL CSS/JS документации, ссылки боковой панели/верхней
навигации/переключателя языка, переписанные внутренние `.md`-ссылки, URL поискового
индекса в `docs.js`, URL метаданных и ссылки бренда/лендинга используют
`/dadl/docs/...` и `/dadl/`. CLI-переопределение имеет приоритет над значением модели и
применяется к site и docs в одной сборке.

## Ограничения / следующие шаги

- Поиск клиентский по сгенерированному индексу; серверного поискового backend,
  версионирования и маршрутизации истории документации пока нет.
- Отрисовка Mermaid зависит от загрузки ESM-модуля Mermaid во время выполнения;
  при ошибке сохраняются читаемый исходник/состояние ошибки и не ломаются
  оглавление/поиск.
- Поведение 404 для неизвестных маршрутов зависит от статического хоста;
  сгенерированного плагином SPA fallback пока нет.
- Тема — тёмный CSS документации плагина с необязательными хуками
  stylesheet/script.
