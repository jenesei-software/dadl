---
navTitle: "Движок выражений"
---

# DADL Expression Engine

Статус: автономный движок выражений (`crates/dadl-expressions`) и движок зависимостей
(`crates/dadl-dependencies`) реализованы. Синтаксис вычисляемых полей DADL и материализация
в хранилище остаются следующими шагами.

Движок выражений чистый и детерминированный: скомпилируйте строку выражения относительно
явного `TypeEnvironment`, затем вычислите `CompiledExpression` относительно
`EvaluationContext`.

```rust
use dadl_expressions::{EvaluationContext, ExprValue, ExpressionEngine, TypeEnvironment, ValueType};

let environment = TypeEnvironment::new().with_var(
    "issue",
    ValueType::Object(
        [
            ("title".to_string(), ValueType::String),
            ("priority".to_string(), ValueType::Integer),
        ]
        .into_iter()
        .collect(),
    ),
);
let compiled = ExpressionEngine::compile(
    r#"issue.priority >= 2 ? upper(issue.title) : "low""#,
    &environment,
)?;
let context = EvaluationContext::new().with_var(
    "issue",
    ExprValue::Object(
        [
            ("title".to_string(), ExprValue::String("Fix bug".to_string())),
            ("priority".to_string(), ExprValue::Integer(3)),
        ]
        .into_iter()
        .collect(),
    ),
);
assert_eq!(compiled.evaluate(&context)?, ExprValue::String("FIX BUG".to_string()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Синтаксис

- Литералы: `null`, `true`, `false`, десятичные целые (`42`), десятичные числа
  (`12.5`), строки в двойных кавычках с экранированием `\"`, `\\`, `\n`, `\r`, `\t`.
- Ссылки: идентификаторы и пути объектов через точку, например `issue.priority`,
  `issue.assignee.role.name`.
- Скобки: `(expr)`.
- Унарные: `-expr`, `!expr`.
- Мультипликативные: `*`, `/`, `%`.
- Аддитивные: `+`, `-`.
- Сравнение: `<`, `<=`, `>`, `>=`.
- Равенство: `==`, `!=`.
- Логические: `&&`, `||` (короткое замыкание).
- Условный: `condition ? then_expr : else_expr` (ленивая ветвь).
- Вызовы: `name(arg, ...)`.

Приоритет от низшего к высшему: условный, `||`, `&&`, равенство, сравнение,
аддитивный, мультипликативный, унарный, первичный. Бинарные операторы левоассоциативны;
условный оператор правоассоциативен.

## Типы

`ValueType` охватывает `Null`, `Boolean`, `Integer`, `Decimal`, `String`, `Date`,
`DateTime` и `Object(BTreeMap<String, ValueType>)`. `TypeEnvironment` сопоставляет имена корневых
переменных с типами; пути через точку проходят по типам `Object`.

- `CompiledExpression::result_type()` возвращает выведенный тип результата.
- `CompiledExpression::references()` возвращает упорядоченное множество упомянутых путей для
  последующей интеграции с Dependency Engine.

Правила числовых типов:

- `+`, `-`, `*` над двумя значениями `Integer` возвращают `Integer`; смешанные/Decimal операнды дают
  `Decimal`.
- `/` всегда возвращает `Decimal`.
- `%` требует два значения `Integer` и возвращает `Integer`.
- Сравнения допускают числовое смешение типов (`Integer` против `Decimal`).
- Равенство также допускает `null` с любым типом; упорядочивание отклоняет `Null`, `Boolean` и
  `Object`.
- Ветви условного оператора и `coalesce` требуют совместимых ненулевых типов (литерал `Null`
  совместим с любым типом).

## Вычисление

`ExprValue` охватывает `Null`, `Boolean`, `Integer`, `Decimal`, `String`, `Date`,
`DateTime` и `Object(BTreeMap<String, ExprValue>)`. `EvaluationContext` сопоставляет имена корневых
переменных со значениями.

- `&&`/`||` используют короткое замыкание; невыбранная сторона не вычисляется.
- `condition ? then : else` вычисляет только выбранную ветвь.
- Пути через точку проходят по значениям `Object`; отсутствующие корни/поля возвращают
  `EvalError::UnknownPath`.
- Целочисленная арифметика проверяется на 64-битное переполнение; переполнение возвращает
  `EvalError::Overflow`.
- Деление/остаток на ноль возвращает `EvalError::DivisionByZero`.
- Null в арифметических, логических операторах, упорядочивании или функциях, которые не принимают
  null, возвращает `EvalError::NullOperand`.
- Равенство с null следует правилам `null == null` истинно, `null != value` истинно; сравнения
  упорядочивания с операндом null возвращают `NullOperand`.
- Значения `Date` и `DateTime` сравниваются лексикографически как канонические строки;
  арифметика дат и функции разбора в этом срезе не предоставляются.
- Десятичная арифметика использует `rust_decimal` (точная десятичная, без преобразования в float).

## Ошибки

Ошибки компиляции (`CompileError`) включают позицию в байтах исходника:

- `Parse { position, message }` — некорректный токен/синтаксис/незавершённая строка;
- `UnknownPath { position, path, message }` — неизвестный корень/поле или доступ к полю у
  не-объекта;
- `UnknownFunction { position, name }`;
- `TypeError { position, message }` — некорректные типы оператора/операнда, арность или
  несовместимые типы условного оператора/coalesce.

Ошибки вычисления (`EvalError`):

- `UnknownPath { path }`;
- `NullOperand { message }`;
- `DivisionByZero`;
- `Overflow`;
- `TypeMismatch { message }`.

## Встроенные функции

| Функция | Сигнатура | Поведение |
|---|---|---|
| `lower` | `(String) -> String` | Строка в нижнем регистре |
| `upper` | `(String) -> String` | Строка в верхнем регистре |
| `length` | `(String) -> Integer` | Количество скалярных значений Unicode |
| `concat` | `(String, ...) -> String` | Конкатенация одной или нескольких строк |
| `contains` | `(String, String) -> Boolean` | Проверка подстроки |
| `startsWith` | `(String, String) -> Boolean` | Проверка префикса |
| `endsWith` | `(String, String) -> Boolean` | Проверка суффикса |
| `abs` | `(Integer) -> Integer`, `(Decimal) -> Decimal` | Абсолютное значение (с проверкой) |
| `coalesce` | `(T, T, ...) -> T` | Первый ненулевой аргумент; все null -> null |

## Не-цели в этом срезе

- Синтаксис вычисляемых полей в `dadl.yaml` и интеграция с Application Model.
- Граф зависимостей/обнаружение циклов/инвалидация.
- Материализация/продвижение запросов вычисляемых значений в Data Engine.
- Регулярные/пользовательские функции, лямбды, арифметика дат, часовые пояса.
