import { readFileSync } from 'node:fs'
import { join } from 'node:path'

export type Theme = 'light' | 'dark'
export const THEMES: readonly Theme[] = ['light', 'dark']

const TOKENS = join(process.cwd(), 'projects/gabarit/src/lib/tokens')
export const readTokens = (name: string): string => readFileSync(join(TOKENS, name), 'utf8')

const palette = readTokens('_palette.scss')
const semantic = readTokens('_semantic.scss')
const themes = readTokens('_themes.scss')

export function mixinBody(source: string, name: string): string {
  const found = new RegExp(`@mixin ${name}(?:\\([^)]*\\))?\\s*\\{([\\s\\S]*?)\\n\\}`).exec(source)
  if (!found) throw new Error(`@mixin ${name} not found`)
  return found[1]
}

export const SCOPES: Record<Theme, string> = {
  light: mixinBody(themes, 'light-tokens') + semantic.split('@media')[0],
  dark: mixinBody(themes, 'dark-tokens'),
}

const RGBA = /rgba\((\d+),\s*(\d+),\s*(\d+),\s*([\d.]+)\)/

const channels = (hex: string): number[] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16))
const toHex = (rgb: number[]): string =>
  `#${rgb.map((c) => c.toString(16).padStart(2, '0')).join('')}`

function lastValue(name: string, theme: Theme): string | null {
  return (
    [...SCOPES[theme].matchAll(new RegExp(`--${name}:\\s*([^;]+);`, 'g'))].pop()?.[1].trim() ?? null
  )
}

export function resolve(value: string): string {
  if (value.startsWith('#')) return value
  const ref = /var\(--([a-z0-9-]+)\)/.exec(value)
  if (!ref) throw new Error(`unresolved value: ${value}`)
  const found = new RegExp(`--${ref[1]}:\\s*(#[0-9a-fA-F]{6})`).exec(palette)
  if (!found) throw new Error(`palette token not found: --${ref[1]}`)
  return found[1]
}

/** `top` at `alpha` (0 to 1) laid over `base`. */
export function over(top: string, alpha: number, base: string): string {
  const under = channels(base)
  return toHex(channels(top).map((c, i) => Math.round(c * alpha + under[i] * (1 - alpha))))
}

/** `percent` of `top` mixed with `base`, as `color-mix` does. */
export function mix(top: string, percent: number, base: string): string {
  const under = channels(base)
  return toHex(
    channels(top).map((c, i) => Math.round((c * percent + under[i] * (100 - percent)) / 100)),
  )
}

/** The token's colour; a translucent one is laid over `ground`, the page by default. */
export function token(name: string, theme: Theme, ground?: string): string {
  const value = lastValue(name, theme)
  if (value === null) {
    if (theme === 'dark') return token(name, 'light', ground)
    throw new Error(`token not found: --${name} (${theme})`)
  }
  const rgba = RGBA.exec(value)
  if (!rgba || rgba[0] !== value) return resolve(value)
  const [r, g, b, alpha] = rgba.slice(1).map(Number)
  return over(toHex([r, g, b]), alpha, ground ?? token('bg-principal', theme))
}

export const hoverOver = (theme: Theme, base: string): string => {
  if (!RGBA.test(lastValue('bg-hover', theme) ?? '')) {
    throw new Error(`--bg-hover rgba not found (${theme})`)
  }
  return token('bg-hover', theme, base)
}

/** The page and a panel. */
export const planes = (theme: Theme): string[] => [
  token('bg-principal', theme),
  token('bg-panel', theme),
]

/** The page and a panel, bare and hovered. */
export const surfaces = (theme: Theme): string[] => [
  ...planes(theme),
  ...planes(theme).map((plane) => hoverOver(theme, plane)),
]

export function luminance(hex: string): number {
  const linear = channels(hex)
    .map((c) => c / 255)
    .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
}

export function ratio(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}

export function expectRatio(a: string, b: string, threshold: number, message: string): void {
  expect(ratio(a, b), message).toBeGreaterThanOrEqual(threshold)
}
