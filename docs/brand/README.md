# Kuotes Brand Kit

The brand for **Kuotes**, the editable quote collection served over HTTP and MCP, with its offline Kindle cover maker.

The logo is **Big Quotes**: two heavy opening quote marks, one warm white and one rose, on a slate rounded square.

## What's Inside

- `logo/svg` and `logo/png`: every form of the logo.
  - `kuotes-icon`: the mark on its slate tile, the default. `-on-dark` is for very dark backgrounds, `-light` is the light tile for light surfaces.
  - `kuotes-lockup`: icon plus wordmark. Use this wherever there is room. `-white` is for dark backgrounds.
  - `kuotes-wordmark`: "Kuotes" alone, in Inter Display Bold converted to outlines (no font needed). `-white` is for dark backgrounds.
  - `kuotes-monochrome`: one colour on transparent, for themed icons, pinned tabs and print. `-white` is for dark backgrounds.
- `icons`: PNGs from 16 to 1024 px (`icon-*`) and on the light tile (`icon-light-*`), `favicon.ico` (16, 32, 48), `favicon.svg` and `favicon-dark.svg`, `apple-touch-icon-180.png`, `android-chrome-192.png` and `-512.png`, `maskable-192.png` and `-512.png`, `monochrome-432.png`, and a `site.webmanifest`.
- `social`: `github-avatar-500` and `banner-1280x640` (repo social preview, README header), plus a dark banner.
- `colors`: `palette.css` (CSS variables as light-dark() pairs), `tokens.json`, `palette.svg` and `palette.png`.

## Quick Use

Repo social preview: Settings, General, Social preview, upload `social/banner-1280x640.png`.

README header (paths assume the kit sits in `docs/brand/`):

```html
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/svg/kuotes-lockup-white.svg">
    <img alt="Kuotes" src="docs/brand/logo/svg/kuotes-lockup.svg" width="280">
  </picture>
</p>
```

Website `<head>`:

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon-180.png">
<link rel="manifest" href="/site.webmanifest">
```

## Colours

Contrast is WCAG 2.x, against the canvas for text tokens and against accent-strong for on-accent.

| Token | Light | Dark | Use | Contrast |
| --- | --- | --- | --- | --- |
| canvas | #F5F5F6 | #111417 | Page background | Not text |
| surface | #FFFFFF | #1A1E23 | Cards, quote panels | Not text |
| line | #DDE0E4 | #30363D | Dividers | Not text |
| fg | #1E252C | #EEF0F2 | Body text, quotes | 14.2 / 16.2 |
| muted | #59636D | #A8B0B8 | Authors, secondary text | 5.6 / 8.4 |
| accent | #E8798A | #E8798A | Quote marks, highlights (shapes only) | Not text |
| accent-strong | #2F3A45 | #E8798A | Primary button fill | Not text |
| on-accent | #FFFFFF | #111417 | Text on accent-strong | 11.6 / 6.6 |
| accent-text | #B03A52 | #F2A3AF | Links, active tab | 5.4 / 9.4 |

## Fonts

Fraunces for headings and Inter for body text. The wordmark is Inter Display Bold, already outlined. All are under the SIL Open Font License; ship them as local `woff2` files in the app rather than loading them from a font service.

## Rules

- Clear space around the icon is at least a quarter of its width.
- Smallest sizes: icon 16 px (use the favicon files at 32 px and below), lockup 120 px wide.
- The left quote is warm white and the right one rose. Don't turn them into closing quotes or add a third.
- In text, write "Kuotes" with a capital K.
- Use the files as they are: no stretching, rotating, outlines, shadows or gradients.
- On dark backgrounds use the on-dark icon and the `-white` lockup and wordmark.

## Trademark

The Kuotes™ name and logo are trademarks of this project. The repository's license does not cover them or the image files in this folder, and nobody may use them for another project. See [TRADEMARKS.md](../../TRADEMARKS.md).
