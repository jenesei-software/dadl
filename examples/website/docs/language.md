# Language Reference

The DADL root envelope declares `version`, `application`, and explicit `plugins`.
Section validation is provided by enabled plugins.

## Site and docs

`@dadl/preset-site` enables the `site` and `docs` sections. The landing page uses the
`particle_wordmark` component rendered by `@dadl/plugin-particle-wordmark`; docs pages
are generated from Markdown sources by `@dadl/plugin-docs`.

## Links

Return to [overview](../README.md) or read about [plugins](plugins.md).
