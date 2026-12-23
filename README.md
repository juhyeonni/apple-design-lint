# apple-design-lint

Helps AI agents build app interfaces that follow Apple's design guidance in any frontend, and checks the code they write.

- **`skill/`**: an agent skill with the design guide, the design tokens (CSS and JSON) and the order of work.
- **`apple-design-lint`**: a fast command that finds where the code breaks the guidance.

This is an independent project. It is not made or endorsed by Apple. The rules restate Apple's [Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/), and every finding links to its source.

## Use

```sh
cargo install --path .
apple-design-lint src
apple-design-lint --format json --profile desktop src/App.tsx
```

It exits with 0 when there is no error, 1 when there is one, and 2 when it is used wrongly. A file takes a few milliseconds, so it can run after every save.

To give an agent the skill, copy or link `skill/` into its skills folder under the name `apple-design`.

## Rules

| Rule | CSS, SCSS | HTML | JSX/TSX | React Native | SwiftUI | Flutter |
|---|---|---|---|---|---|---|
| `min-font-size` | yes | yes | yes | yes | yes | yes |
| `thin-font-weight` | yes | yes | yes | yes | yes | yes |
| `type-scale` | yes | yes | yes | yes | yes | yes |
| `contrast` | yes | yes | yes | yes | yes | yes |
| `touch-target` | yes | yes | yes | yes | yes | yes |
| `icon-button-label` | – | yes | yes | yes | yes | yes |
| `hardcoded-color` | yes | yes | yes | yes | yes | yes |
| `text-scaling-disabled` | yes | yes | yes | yes | yes | yes |

HTML and JSX/TSX include Tailwind's default classes. [The guide](skill/guide.md) says what each rule asks for and how to fix it.

## Settings

Put `apple-design-lint.config.json` in the folder you run the command from:

```json
{
  "profile": "desktop",
  "rules": { "type-scale": "off", "hardcoded-color": "error" }
}
```

`profile` is `touch` (the default, with the HIG's iOS sizes) or `desktop` (its macOS sizes). A rule can be `off`, `warning` or `error`.

## What it does not see

The lint reports what the source states, and stays silent when it cannot know.

- Swift and Dart are matched by pattern, not parsed, so unusual code can be missed. CSS, HTML and JavaScript or TypeScript are parsed.
- Styles are not combined across elements, files or CSS rules. `contrast` needs both colors on the same element or rule.
- Values from variables, themes and calculations are not followed. Tailwind classes with a variant such as `md:` and custom Tailwind themes are not read.
- Vue, Svelte and other interface files it cannot read are listed as skipped.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release -- examples
```
