# PFSE Tokens Catalog (authoritative values)

This document lists the exact literal values for all theme and shared tokens. These are binding; do not use examples.

- Source of truth CSS: `style/design_tokens.css`
- Themes: `.theme-dark` (default), `.theme-light`

## Local / Module-scoped CSS variables

- Purpose: components may declare local CSS variables inside their module or scoped stylesheet to avoid embedding magic numbers and to make micro-layout tweaks explicit and discoverable.
- Naming convention: `--pfse-mod-<component>-<name>` (example: `--pfse-mod-layer-inspector-gap`, `--pfse-mod-color-picker-handle-size`).
- Rules:
  - Keep module-scoped variables inside the component's stylesheet (CSS Module scope, `:local`, or component-scoped `<style>` block) and document them in the file header.
  - Do not list module-scoped variables in this canonical catalog unless they are promoted to a global token.
  - If a module-scoped variable is reused by multiple components, promote it to `style/design_tokens.css` and add it to this catalog with rationale and examples.

This file remains the authoritative source for global tokens; module-scoped variables are intentionally absent from this catalog to avoid token bloat.

## Shared tokens (theme-agnostic)
- Fonts
  - --pfse-font-sans: system-ui,-apple-system,Segoe UI,Roboto,Ubuntu,Cantarell,Noto Sans,Arial,sans-serif
  - --pfse-font-mono: ui-monospace,SFMono-Regular,Menlo,Consolas,"Liberation Mono",monospace
- Typography sizes
  - --pfse-font-size-h1: 21px
  - --pfse-font-size-h2: 18px
  - --pfse-font-size-h3: 16px
  - --pfse-font-size-body: 14px
  - --pfse-line-height-body: 1.45
- Radii
  - --pfse-radius-sm: 4px
  - --pfse-radius-md: 6px
  - --pfse-radius-lg: 10px
- Spacing
  - --pfse-spacing-1: 4px
  - --pfse-spacing-2: 8px
  - --pfse-spacing-3: 12px
  - --pfse-spacing-4: 16px
  - --pfse-spacing-5: 24px
  - --pfse-spacing-6: 32px
- Controls
  - --pfse-control-height-sm: 32px
  - --pfse-control-height-md: 36px
  - --pfse-control-height-lg: 40px
- Z-index
  - --pfse-z-base: 0
  - --pfse-z-raised-1: 1
  - --pfse-z-raised-2: 2
  - --pfse-z-overlay: 20
  - --pfse-z-toast: 30
- Panel widths
  - --pfse-panel-width-left: 30vw
  - --pfse-panel-width-right: 70vw
 - History / Thumbnails
  - --pfse-thumb-size: 72px (dynamic runtime override for history strip sizing)
  - Animation durations
    - --pfse-anim-instant: 40ms
    - --pfse-anim-micro: 100ms
    - --pfse-anim-swift: 160ms
    - --pfse-anim-standard: 240ms
    - --pfse-anim-deliberate: 375ms
    - --pfse-anim-extended: 600ms
  - Animation easing
    - --pfse-ease-standard: cubic-bezier(0.4, 0, 0.2, 1)
    - --pfse-ease-in: cubic-bezier(0.4, 0, 1, 1)
    - --pfse-ease-out: cubic-bezier(0, 0, 0.2, 1)
    - --pfse-ease-linear: linear
  - State/feedback
    - --pfse-active-scale: 0.98
    - --pfse-selection-bg: #E6E9EE
    - --pfse-error-shake-distance: 8px
  - Organism microinteractions
    - --pfse-toast-slide-duration: 160ms
    - --pfse-modal-backdrop-fade: 375ms
    - --pfse-input-flash-bg: #FFF9C4
    - --pfse-validation-pulse: 160ms

## Dark theme tokens (.theme-dark)
- Background
  - --pfse-bg: #0B0D10
- Surfaces
  - --pfse-surface-primary: #111418
  - --pfse-surface-secondary: #161A20
- Borders
  - --pfse-border-primary: #222831
  - --pfse-border-secondary: #2A313B
- Text
  - --pfse-text-high: #E6E9EE
  - --pfse-text-muted: #A8B0BD
- Accent
  - --pfse-accent-primary: #3DA9FF
  - --pfse-accent-secondary: #FF8A3D
- Status
  - --pfse-success: #2EA043
  - --pfse-warning: #F5A524
  - --pfse-danger: #FF5A5F
- Overlay
  - --pfse-overlay-scrim: rgba(0,0,0,0.60)
- Focus
  - --pfse-focus-ring-width: 2px
  - --pfse-focus-ring-color: #3DA9FF

## Light theme tokens (.theme-light)
- Background
  - --pfse-bg: #F7F9FC
- Surfaces
  - --pfse-surface-primary: #FFFFFF
  - --pfse-surface-secondary: #F0F4F8
- Borders
  - --pfse-border-primary: #D1D9E2
  - --pfse-border-secondary: #C2CBD6
- Text
  - --pfse-text-high: #13181F
  - --pfse-text-muted: #5E6A75
- Accent
  - --pfse-accent-primary: #006DCC
  - --pfse-accent-secondary: #CC5E00
- Status
  - --pfse-success: #2F8F41
  - --pfse-warning: #F5A524
  - --pfse-danger: #D92D3A
- Overlay
  - --pfse-overlay-scrim: rgba(0,0,0,0.35)
- Focus
  - --pfse-focus-ring-width: 2px
  - --pfse-focus-ring-color: #006DCC

## Accessibility overlay tokens (stack with a base theme)

### .theme-cvd-protan (red-weak)
- --pfse-accent-primary: #2E86FF
- --pfse-accent-secondary: #FF8A3D
- --pfse-success: #2BB3B1
- --pfse-warning: #FFB000
- --pfse-danger: #D81B60
- --pfse-focus-ring-color: #2E86FF

### .theme-cvd-deutan (green-weak)
- --pfse-accent-primary: #2E86FF
- --pfse-accent-secondary: #FF8A3D
- --pfse-success: #2BB3B1
- --pfse-warning: #FFB000
- --pfse-danger: #D81B60
- --pfse-focus-ring-color: #2E86FF

### .theme-cvd-tritan (blue/yellow-weak)
- --pfse-accent-primary: #D81B60
- --pfse-accent-secondary: #2BB3B1
- --pfse-success: #8E44AD
- --pfse-warning: #E66C2C
- --pfse-danger: #8B1E3F
- --pfse-focus-ring-color: #D81B60

### .theme-monochrome (grayscale)
- --pfse-accent-primary: #FFFFFF
- --pfse-accent-secondary: #BDBDBD
- --pfse-success: #D0D0D0
- --pfse-warning: #A0A0A0
- --pfse-danger: #707070
- --pfse-text-high: #F5F5F5
- --pfse-text-muted: #BDBDBD
- --pfse-focus-ring-width: 3px
- --pfse-focus-ring-color: #FFFFFF

### .theme-high-contrast
- --pfse-bg: #000000
- --pfse-surface-primary: #0A0A0A
- --pfse-surface-secondary: #151515
- --pfse-border-primary: #4D4D4D
- --pfse-border-secondary: #666666
- --pfse-text-high: #FFFFFF
- --pfse-text-muted: #D0D0D0
- --pfse-accent-primary: #00A3FF
- --pfse-accent-secondary: #FFB000
- --pfse-success: #00D38A
- --pfse-warning: #FFC233
- --pfse-danger: #FF4D6D
- --pfse-overlay-scrim: rgba(0,0,0,0.80)
- --pfse-focus-ring-width: 3px
- --pfse-focus-ring-color: #00A3FF
