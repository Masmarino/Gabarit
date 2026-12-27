import { execFileSync } from 'node:child_process'
import { readFileSync, readdirSync } from 'node:fs'
import { join, relative } from 'node:path'

const LIB = join(process.cwd(), 'projects/gabarit')
const TOKENS = join(LIB, 'src/lib/tokens')

const STYLESHEETS = (readdirSync(LIB, { recursive: true }) as string[])
  .filter((file) => file.endsWith('.scss') && !/^(fonts|\.storybook)/.test(file))
  .filter((file) => !file.endsWith('_themes.scss') && !file.endsWith('_semantic.scss'))
  .map((file) => join(LIB, file))

const source = (file: string) => readFileSync(file, 'utf8').replace(/\/\/.*$/gm, '')

describe('depth', () => {
  it('every clickable selector has its hover and press, and keeps still under reduced motion', () => {
    expect(() =>
      execFileSync(process.execPath, [join(process.cwd(), 'tools/web_states.mjs')], {
        stdio: 'pipe',
      }),
    ).not.toThrow()
  }, 60_000)

  it('the sink keeps still when less motion is asked for', () => {
    const depth = readFileSync(join(TOKENS, '_depth.scss'), 'utf8')
    expect(depth).toMatch(/prefers-reduced-motion: no-preference\) \{\s+transform: translateY/)
  })

  it('text keeps 7:1 on a filled button under the pointer', () => {
    const themes = readFileSync(join(TOKENS, '_themes.scss'), 'utf8')
    const palette = readFileSync(join(TOKENS, '_palette.scss'), 'utf8')
    const hex = (body: string, name: string): number[] => {
      const value = new RegExp(`--${name}:\\s*([^;]+);`).exec(body)![1].trim()
      const ref = /var\(--([\w-]+)\)/.exec(value)
      const code = ref
        ? new RegExp(`--${ref[1]}:\\s*#([0-9a-f]{6})`).exec(palette)![1]
        : value.slice(1)
      return [0, 2, 4].map((i) => parseInt(code.slice(i, i + 2), 16))
    }
    const luminance = (rgb: number[]) => {
      const [r, g, b] = rgb.map((c) => {
        const v = c / 255
        return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4
      })
      return 0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    const ratio = (a: number[], b: number[]) => {
      const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
      return (hi + 0.05) / (lo + 0.05)
    }
    for (const mixin of ['light-tokens', 'dark-tokens']) {
      const body = new RegExp(`@mixin ${mixin} \\{([\\s\\S]*?)\\n\\}`).exec(themes)![1]
      const [hoverLight, hoverDark] = [0.1, 0.14]
      const primary = hex(body, 'primary')
      const veiled =
        mixin === 'light-tokens'
          ? primary.map((c) => c * (1 - hoverLight))
          : primary.map((c) => c * (1 - hoverDark) + 255 * hoverDark)
      expect(ratio(hex(body, 'text-on-primary'), veiled), mixin).toBeGreaterThanOrEqual(7)
      expect(
        ratio(hex(body, 'text-on-error'), hex(body, 'color-error-hover')),
        mixin,
      ).toBeGreaterThanOrEqual(7)
      const ink = hex(body, 'color-error-bg-text')
      const page = hex(body, 'bg-principal')
      const veil = ink.map((c, i) => c * 0.1 + page[i] * 0.9)
      expect(ratio(ink, veil), mixin).toBeGreaterThanOrEqual(7)
    }
  })

  it('the corners are those of the apps, from the common scale', () => {
    const json = JSON.parse(readFileSync(join(process.cwd(), 'tokens/gabarit.json'), 'utf8'))
    const themes = readFileSync(join(TOKENS, '_themes.scss'), 'utf8')
    const { xs, sm, md, lg } = json.radius
    expect(themes).toContain(`--site-border-radius-xs: ${xs}px;`)
    expect(themes).toContain(`--site-border-radius-sm: ${sm}px;`)
    expect(themes).toContain(`--site-border-radius: ${md}px;`)
    expect(themes).toContain(`--site-border-radius-lg: ${lg}px;`)
    expect(readFileSync(join(TOKENS, '_semantic.scss'), 'utf8')).not.toMatch(
      /border-radius[\w-]*:\s*\d/,
    )
  })

  it('the recipes are generated, in both themes', () => {
    const themes = readFileSync(join(TOKENS, '_themes.scss'), 'utf8')
    for (const mixin of ['light-tokens', 'dark-tokens']) {
      const body = new RegExp(`@mixin ${mixin} \\{([\\s\\S]*?)\\n\\}`).exec(themes)![1]
      for (const token of ['--bg-press', '--bg-row-hover', '--gbt-line', '--gbt-depth-knob']) {
        expect(body, `${mixin} ${token}`).toContain(`${token}:`)
      }
    }
  })

  it('every depth token a stylesheet reads exists', () => {
    const themes = readFileSync(join(TOKENS, '_themes.scss'), 'utf8')
    for (const file of STYLESHEETS) {
      for (const [, token] of source(file).matchAll(
        /var\(\s*(--gbt-(?:depth|glass|line|knob)(?![\w-]*#)[\w-]*)/g,
      )) {
        expect(themes, `${relative(LIB, file)} ${token}`).toContain(`${token}:`)
      }
    }
  })

  it('a form card takes its fields out of their frame, through hooks with fallbacks', () => {
    const card = readFileSync(join(LIB, 'card/card.scss'), 'utf8')
    for (const hook of ['--gbt-field-border:', '--gbt-field-ground:', '--gbt-field-hollow:']) {
      expect(card).toContain(hook)
    }
    for (const field of [
      'input/input.scss',
      'textarea/textarea.scss',
      'tag-input/tag-input.scss',
    ]) {
      const css = readFileSync(join(LIB, field), 'utf8')
      expect(css, field).toContain('@include glass.glass-hollow;')
    }
    const glass = readFileSync(join(LIB, 'src/lib/tokens/_glass.scss'), 'utf8')
    expect(glass).toContain('var(--gbt-field-border, transparent)')
    expect(glass).toContain('var(--gbt-field-ground, var(--gbt-glass-hollow))')
    expect(glass).toContain('--gbt-field-hollow,')
  })

  it('the ground is that of the apps', () => {
    const json = JSON.parse(readFileSync(join(process.cwd(), 'tokens/gabarit.json'), 'utf8'))
    const themes = readFileSync(join(TOKENS, '_themes.scss'), 'utf8')
    const { light, dark } = json.semantic.apps.background
    const grounds = [...themes.matchAll(/--bg-principal: (#[0-9a-f]{6});/g)].map(([, hex]) => hex)
    expect(grounds).toEqual([light.toLowerCase(), dark.toLowerCase()])
  })

  it('only what floats free or shows a picture has a shadow, as in the apps', () => {
    const lifted = [
      'call-stage/share-panel',
      'chat-line/chat-line',
      'drag-preview/drag-preview',
      'floating-assistant/drop-disc',
      'hover-actions/hover-actions',
      'media-shelf/media-card',
      'media-shelf/media-header',
      'player/now-playing',
      'player/playing-title',
      'profile-card/profile-card',
      'slider/slider',
      'story-viewer/story-card',
      'switch/switch',
      'volume-slider/volume-slider',
    ]
    const drops =
      /box-shadow:[^;]*(?:site-shadow-lg|gbt-depth-knob|(?:^|[\s,:])(?!0 0 )-?\d+(?:px)? \d+px \d)/
    for (const file of STYLESHEETS) {
      const name = relative(LIB, file).replace(/\.scss$/, '')
      const css = source(file).replace(/inset [^,;]*/g, '')
      if (!lifted.includes(name)) expect(css, name).not.toMatch(drops)
    }
  })
})
