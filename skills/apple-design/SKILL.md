---
name: apple-design
description: Build or review app interfaces that follow Apple's design guidance in any frontend (web, React, Tailwind, React Native, SwiftUI, Flutter), and check the code with the apple-design-lint command. Use when asked for an Apple-style, iOS-style or polished app interface, or for a design review or design lint of frontend code.
---

# Apple design

Work in this order.

1. **Read `guide.md`** in this folder before writing any interface code.
2. **Settle the screen.** Name its one main task, the content in order of importance, and the one prominent action. Choose `touch` or `desktop` by how people use it.
3. **Build** with the values in `tokens.css` or `tokens.json`. Copy the file into the project, or map its roles onto the project's own theme. A project that already has a design system keeps it: apply the guide through its tokens.
4. **Run the lint** on the files you changed, after each change:

   ```sh
   apple-design-lint --format json <files or folders>
   ```

   Add `--profile desktop` for pointer-first apps. Exit code 1 means errors, 2 means wrong use. Each finding has the line, the actual and expected value, and the source.
5. **Fix and run it again until no error is left.** Fix the cause as the guide's rule says; do not turn a rule off or hide a value to pass. Fix warnings too, or say why one stays.
6. **Read `skipped` in the output.** Those files were not checked; check them by hand.
7. **Go through the review checklist** in `guide.md`. Look at the running screen in light and dark appearance, at a narrow and a wide size, and with large text.

Report what you built, the last lint result, and any warning or checklist item left open.

If the command is missing, ask to install it with `cargo install --git https://github.com/juhyeonni/apple-design-lint --locked` (needs Rust); if that is not possible, say that the lint did not run.
