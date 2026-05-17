# Inline Calc for Zed

Inline Calc is a Zed extension that adds code actions for evaluating math expressions in Markdown and Plain Text buffers.

## Current scope

- Markdown and Plain Text only
- Code actions for the current line or current selection
- Arithmetic powered by `fasteval`

## How it works

Place the cursor on a line such as `12 * (3 + 4) =` or select an expression such as `12 * (3 + 4)`, then open code actions in Zed and choose one of these actions:

- `Calculate selection`
- `Calculate expression on line`

The extension rewrites the text to include the result, for example `12 * (3 + 4) = 84`.

## Local development

1. Install the language server binary on your `PATH`:

   ```sh
   cargo install --path language-server
   ```

2. Install this repository as a dev extension in Zed with `zed: install dev extension`.

3. Open Zed from a terminal with `zed --foreground` if you want extension logs.

## Build checks

```sh
cargo check -p inline-calc
cargo test -p calc-language-server
```

## Next steps

- Improve expression extraction for Markdown list items and prose-like lines
- Add packaging or download logic for the language server binary
- Expand test coverage around line rewriting edge cases
