# Liquid Glass Design System

A high-contrast, dark-themed design system with cyberpunk/synthwave aesthetics for the Agent Orchestrator.

## Core Principles

- **Dark background**: `#05040a` (near-black with subtle blue tint)
- **Glass morphism**: Frosted glass panels with `backdrop-blur-xl` and `rgba(255,255,255,0.05)` backgrounds
- **Neon accents**: Cyan (`#00f0ff`), Blue (`#2563eb`), Violet (`#8b5cf6`), Magenta (`#d946ef`)
- **Monospace typography**: Use `font-mono` for code/logs, sans-serif for headings
- **Subtle grain texture**: SVG `<feTurbulence>` filter overlays on panels

## Color Palette

```css
--synth-dark: #05040a;
--synth-card: #0b0914;
--synth-cyan: #00f0ff;
--synth-neon-blue: #2563eb;
--synth-violet: #8b5cf6;
--synth-magenta: #d946ef;
```

## Component Styles

- Cards: Rounded-2xl, border-white/10, bg opacity 5-10%, backdrop blur
- Buttons: Gradient from cyan to blue, uppercase mono text, letter-spacing
- Inputs: Dark bg, white/10 border, cyan focus ring
- Status badges: Colored dot + label, uppercase mono, pill shape

