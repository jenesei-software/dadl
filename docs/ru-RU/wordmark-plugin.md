---
navTitle: "Wordmark-плагин"
---

# Плагин частиц wordmark

Статус: реализован (`add-wordmark-landing`).

`@dadl/plugin-particle-wordmark` (крейт `crates/dadl-plugin-wordmark`) предоставляет
компонент сайта `particle_wordmark`: интерактивный canvas-компонент частиц wordmark с
резервным вариантом на чистом HTML и поддержкой уменьшенного движения. Он требует `@dadl/plugin-html` и
`@dadl/plugin-site` и включён в `@dadl/preset-site`.

```yaml
version: 1
application:
  id: dadl-website
  name: DADL Website
plugins:
  - "@dadl/preset-site"
site:
  pages:
    landing:
      body:
        - element: main
          id: stage
          class: stage
          children:
            - component: particle_wordmark
              props:
                text: DADL
                colors: ["#F3F2EE", "#7CC2F5", "#0C8CE9", "#9747FF", "#FFD66B"]
            - element: a
              class: landing-docs-link
              attributes:
                href: /docs
              text: Docs
  routes:
    - path: /
      page: landing
```

## Свойства

- `text` (обязательно): непустая строка, рендерится как wordmark (`h1.wordmark`) и
  растеризуется в сетку частиц.
- `colors` (необязательно): последовательность из 1..=5 hex-цветов `#RRGGBB`; по умолчанию
  палитра прототипа `["#F3F2EE", "#7CC2F5", "#0C8CE9", "#9747FF", "#FFD66B"]`.

Неизвестные свойства, отсутствующий/пустой `text`, невалидные цвета или свойства не в виде отображения
приводят к ошибке валидации/сборки с `DADL_INVALID_WORDMARK` по
`site.pages.<page>.body....props.<key>`.

## Отрендеренный вывод и ассеты

Узел компонента рендерит:

```html
<div class="wordmark-wrap" data-wordmark-text="DADL" data-wordmark-colors="#F3F2EE,...">
  <canvas class="wordmark-canvas" aria-hidden="true"></canvas>
  <h1 class="wordmark">DADL</h1>
</div>
```

Компонент также внедряет теги head для `/assets/particle-wordmark.css` и
`/assets/particle-wordmark.js` (с отложенной загрузкой) и добавляет оба ассета в отчёт/вывод сборки.
JS переносит поведение прототипа: закадровую растеризацию текста в
сетку частиц, пять корзин скорости/палитры, пружинные силы, простаивающий виртуальный указатель
(Лиссажу) и взаимодействие указателя/клика с кольцами клика, приостановку/перезапуск видимости через `IntersectionObserver`,
повторную растеризацию по `ResizeObserver`/изменению окна/готовности шрифтов,
очистку при `pagehide`, обработку переполнения body и статический путь для уменьшенного движения. Неизвестные
компоненты или небезопасные пути ассетов приводят к ошибке сборки сайта до записи любых страниц.

## Пример модели сайта

`examples/website/dadl.yaml` использует `@dadl/preset-site`, компонент частиц wordmark,
встроенный `site.css` (стили stage/landing/not-found), Google Fonts `Bricolage Grotesque`,
страницу `not_found` и секцию `docs` с `source_root: ../..`, собирающую
`docs/en-US/README.md` + каждую страницу `docs/en-US/*.md` и русское зеркало
`docs/ru-RU/`:

```bash
cargo run -p dadl-cli -- check examples/website/dadl.yaml
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist
```

Это выдаёт `index.html`, `404.html`, `docs/index.html` (README репозитория), каждую
slug-страницу документации репозитория, `site.css`, `assets/site.js`,
`assets/particle-wordmark.css`, `assets/particle-wordmark.js` и `docs/docs.css`.
Модель объявляет `not_found` для стилизованной страницы not-found; её
`assets/site.js` обновляет сообщение/slug для путей `/docs/...`. Обслуживание собранного
каталога через `dadl-runtime --web-dir <dist>` напрямую возвращает страницы `/docs/...`,
ассеты с их типами контента и `404.html` с HTTP 404 для неизвестных не-API
путей. `pnpm website:parity` собирает эту модель и сравнивает каждую сгенерированную страницу документации
(заголовки/боковая панель/TOC/заголовки/ссылки) плюс семантический DOM лендинга/not-found, ассеты head
и ключевые токены/объявления CSS с исходниками `apps/website` и стилями прототипа.
Необязательное попиксельное сравнение скриншотов остаётся на потом.
