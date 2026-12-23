# Design guide

How to build an interface that follows Apple's design guidance in any frontend: web, React Native, SwiftUI or Flutter.

The guidance is restated from Apple's [Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/) (HIG). Each part links to its source and says when it was checked. The HIG changes several times a year; when the two differ, the HIG is right.

## How the values apply

- 1 CSS px, 1 dp and 1 pt are treated as equal. The HIG gives no web or Android values, so this is this project's choice.
- `touch` uses the HIG's iOS sizes and is the default. `desktop` uses its macOS sizes, for apps used with a pointer.
- Below a HIG minimum is an error. Below a HIG default, or against a recommendation, is a warning. The severities are this project's choice, not Apple's.
- On Apple platforms, prefer system components, text styles and system colors to the tokens: they adapt by themselves.

## Tokens

`tokens.css` and `tokens.json` hold the same values: colors by role with light and dark values, text styles, spacing, corner radii, control sizes and motion. Text styles and control sizes are the HIG's iOS values. Colors, spacing, radii and motion are this project's choices.

- Text: `large-title`, `title1` to `title3` for headings; `headline` for a row or card title; `body` for reading; `subhead` and `footnote` for supporting text; `caption1` and `caption2` for labels on images and charts.
- Color: `background-grouped` behind cards and lists, `surface` for the cards; `label` and `label-secondary` for text; `accent` for links and icons that act; `accent-fill` with `on-accent-fill` for the prominent button; `scrim` behind a sheet or dialog.
- Space: `sm` inside a group, `lg` for screen edges and card padding, `xl` or more between groups.

## Fonts, icons and other assets

- Do not ship San Francisco fonts or SF Symbols outside Apple platforms. [The font license](https://developer.apple.com/fonts/) limits San Francisco to Apple platforms, and SF Symbols is part of Apple's own toolset for them.
- Use the system font stack in the tokens: each device then shows its own system font.
- For icons elsewhere, use one open set with a single stroke weight, such as Lucide or Material Symbols, and match the weight to the text beside it.
- Do not copy Apple's logos, product images or app icons.

## Rules the lint checks

### `min-font-size`

Error. Text is at least 11 (`touch`) or 10 (`desktop`).

Fix: Use a text style from the tokens. If the text does not fit, cut words or move detail to another view; do not shrink it.

Source: <https://developer.apple.com/design/human-interface-guidelines/typography#Ensuring-legibility>, checked 2026-12-24

### `thin-font-weight`

Warning. Text is Regular (400) or heavier.

Fix: Show less important text with the secondary label color or a smaller style, not with a thin weight.

Source: <https://developer.apple.com/design/human-interface-guidelines/typography#Ensuring-legibility>, checked 2026-12-24

### `type-scale`

Warning. Text sizes come from the text styles: 11, 12, 13, 15, 16, 17, 20, 22, 28, 34 (`touch`) or 10, 11, 12, 13, 15, 17, 22, 26 (`desktop`). Larger display text is free.

Fix: Pick the style by role (title, body, footnote), not by size. In Tailwind, `text-sm`, `text-lg`, `text-2xl` and `text-3xl` are off this scale: use `text-[15px]`, `text-[17px]`, `text-[22px]`, `text-[28px]` or theme names built on the tokens.

Source: <https://developer.apple.com/design/human-interface-guidelines/typography#Specifications>, checked 2026-12-24

### `contrast`

Error. Text against its background reaches 4.5:1; text of 18 or more, or bold text, 3:1. Reported only when both colors are written on the same element or style rule.

Fix: Use the label and accent tokens: each is tested at 4.5:1 on every background token. Check pairs that sit on different elements yourself.

Source: <https://developer.apple.com/design/human-interface-guidelines/accessibility#Vision>, checked 2026-12-24

### `touch-target`

Error under 28 (`touch`) or 20 (`desktop`); warning under 44 or 28. Reported when the size is written in the code.

Fix: Grow the hit area, not the icon: a 20 icon in a 44 button. React Native can also use `hitSlop`.

Source: <https://developer.apple.com/design/human-interface-guidelines/accessibility#Mobility>, checked 2026-12-24

### `icon-button-label`

Error. A button that shows only an icon has a label for screen readers.

Fix: Web: `aria-label`. React Native: `accessibilityLabel`. SwiftUI: `.accessibilityLabel("Delete")` or `Label`. Flutter: `tooltip`. Name the action, not the picture: "Delete", not "Trash can".

Source: <https://developer.apple.com/design/human-interface-guidelines/voiceover#Descriptions>, checked 2026-12-24

### `hardcoded-color`

Warning. Colors come from tokens, not from values written in place.

Fix: Define the color once as a custom property, theme entry or asset, with a dark value, and refer to it by its role.

Source: <https://developer.apple.com/design/human-interface-guidelines/color#System-colors>, checked 2026-12-24

### `text-scaling-disabled`

Error when the code stops text from growing, or caps it under 200%. Warning for a fixed font size in SwiftUI.

Fix: Remove the cap and let the layout grow: wrap lines, stack side-by-side items, scroll. In SwiftUI use text styles, or `relativeTo:` with a custom font.

Source: <https://developer.apple.com/design/human-interface-guidelines/typography#Supporting-Dynamic-Type>, checked 2026-12-24

## Review checklist

The lint cannot judge these. Go through them after building a screen.

### Layout and hierarchy

- [ ] The most important content is near the top and the leading side.
- [ ] Related items are grouped by space, a shared container or a separator; unrelated ones are apart.
- [ ] Items line up on a few shared edges, and spacing uses the same steps throughout.
- [ ] Detail is revealed when it is needed, not shown all at once.
- [ ] The layout follows the available space, not the device type; it keeps every function at every size.
- [ ] Nothing important sits under a notch, a system bar or the bottom edge of a desktop window.

Source: <https://developer.apple.com/design/human-interface-guidelines/layout>, checked 2026-12-24

### Color and dark mode

- [ ] Every screen works in light and dark appearance, and follows the system setting.
- [ ] One color has one meaning: the accent color marks what can be tapped, and nothing else uses it.
- [ ] Status is shown by an icon or words as well as by color.
- [ ] Large white areas in images are softened in dark appearance.

Source: <https://developer.apple.com/design/human-interface-guidelines/dark-mode>, checked 2026-12-24

### Materials

- [ ] Translucent, glass-like surfaces are for controls that float over content, such as bars; content itself stays on plain surfaces.
- [ ] Few elements use the effect, and text on it stays readable over any content behind it.

Source: <https://developer.apple.com/design/human-interface-guidelines/materials>, checked 2026-12-24

### Buttons

- [ ] A view has one or two prominent buttons at most.
- [ ] The preferred choice differs by style, not by size.
- [ ] A destructive action never has the primary role.
- [ ] Custom buttons have a pressed state, and a slow action shows progress in the button.
- [ ] Labels start with a verb and say what will happen.

Source: <https://developer.apple.com/design/human-interface-guidelines/buttons>, checked 2026-12-24

### Navigation

- [ ] Tabs switch sections and never perform actions; five or fewer on a phone.
- [ ] The tab bar stays visible, and tabs are neither hidden nor disabled when empty.
- [ ] Each tab has an icon and a short label.
- [ ] Back and close controls look and behave the way the platform's do.

Source: <https://developer.apple.com/design/human-interface-guidelines/tab-bars>, checked 2026-12-24

### Sheets, dialogs and alerts

- [ ] Something is modal only when people have to focus or decide.
- [ ] There is always a visible way out, and only one modal view at a time.
- [ ] Closing asks first only when people would lose what they entered.
- [ ] Alerts are rare, have three buttons or fewer, and name the action on the button instead of OK.
- [ ] Actions that can be undone happen without an alert.

Source: <https://developer.apple.com/design/human-interface-guidelines/modality>, checked 2026-12-24

### Loading, empty and error states

- [ ] Something appears at once: a placeholder in the shape of the content, not a blank screen.
- [ ] Progress shows how much is left when that is known.
- [ ] Empty screens say what belongs there and offer the next step.
- [ ] Errors say what happened and how to fix it, next to where it happened.

Source: <https://developer.apple.com/design/human-interface-guidelines/loading>, checked 2026-12-24

### Motion

- [ ] Movement explains a change; frequent actions have little or none.
- [ ] It is short, and people can act before it ends.
- [ ] It respects the reduced motion setting: fades replace slides and zooms.

Source: <https://developer.apple.com/design/human-interface-guidelines/motion>, checked 2026-12-24

### Words

- [ ] Text is short, plain and free of jargon.
- [ ] Capitalization follows one rule per kind of element.
- [ ] The same thing has the same name everywhere.

Source: <https://developer.apple.com/design/human-interface-guidelines/writing>, checked 2026-12-24

### Privacy and permissions

- [ ] Permission is asked when a feature needs it, not at launch.
- [ ] The request says in one sentence what the data is for.

Source: <https://developer.apple.com/design/human-interface-guidelines/privacy>, checked 2026-12-24
