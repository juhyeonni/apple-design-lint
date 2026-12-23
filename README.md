# apple-design-lint

Helps AI agents build app interfaces that follow Apple's design guidance in any frontend, and checks the code they write.

- **[`skills/apple-design`](skills/apple-design/)**: an agent skill with the design guide, the design tokens (CSS and JSON) and the order of work.
- **`apple-design-lint`**: a fast command that finds where the code breaks the guidance.

This is an independent project. It is not made or endorsed by Apple. The rules restate Apple's [Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/), and every finding links to its source.

## Use

```sh
cargo install --git https://github.com/juhyeonni/apple-design-lint --locked
apple-design-lint src
apple-design-lint --format json --profile desktop src/App.tsx
```

It exits with 0 when there is no error, 1 when there is one, and 2 when it is used wrongly. A file takes a few milliseconds, so it can run after every save.

In Claude Code, install the skill as a plugin, then ask for an Apple-style screen or run `/apple-design:apple-design`:

```
/plugin marketplace add juhyeonni/cc-plugins
/plugin install apple-design@juhyeonni
```

The plugin brings the skill only; install the command as above. For another agent, copy or link `skills/apple-design` into its skills folder.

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

HTML and JSX/TSX include Tailwind's default classes. [The guide](skills/apple-design/guide.md) says what each rule asks for and how to fix it.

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

## License

[MIT](LICENSE)
