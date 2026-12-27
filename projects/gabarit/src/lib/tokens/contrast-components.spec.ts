import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import {
  SCOPES,
  THEMES,
  hoverOver,
  mix,
  planes,
  ratio,
  surfaces,
  token,
} from '../../testing/theme-colors'

describe('layout tokens (page header, panel, list card and rows)', () => {
  for (const theme of THEMES) {
    it(`the hairline and the card border stay visible on the page and on a panel (${theme})`, () => {
      const page = token('bg-principal', theme)
      const panel = token('bg-panel', theme)
      for (const name of ['gbt-hairline', 'gbt-card-border']) {
        for (const surface of [page, panel]) {
          expect(
            ratio(token(name, theme, surface), surface),
            `--${name} on ${surface} (${theme})`,
          ).toBeGreaterThanOrEqual(1.3)
        }
      }
    })

    it(`the list row's status glyph tones stay perceivable on the row hover fill (${theme})`, () => {
      const page = token('bg-principal', theme)
      for (const base of [page, token('bg-panel', theme)]) {
        for (const surface of [base, hoverOver(theme, base)]) {
          for (const tone of [
            'text-secondary',
            'color-success-text',
            'color-warning-text',
            'color-error-text',
            'color-info-bg-text',
          ]) {
            expect(
              ratio(token(tone, theme), surface),
              `--${tone} on ${surface} (${theme})`,
            ).toBeGreaterThanOrEqual(4.5)
          }
        }
      }
    })
  }

  it('--gbt-font-mono is declared once and the mono input and textarea fall back to the same stack', () => {
    const declared = /--gbt-font-mono:\s*([^;]+);/.exec(SCOPES.light)
    if (!declared) throw new Error('--gbt-font-mono not found in _semantic.scss')
    const normalize = (stack: string) => stack.replace(/\s+/g, ' ').replace(/'/g, '"').trim()
    const components = join(process.cwd(), 'projects/gabarit')
    for (const file of ['input/input.scss', 'textarea/textarea.scss']) {
      const scss = readFileSync(join(components, file), 'utf8')
      const used = /var\(\s*--gbt-font-mono,\s*([^)]+)\)/.exec(scss)
      if (!used) throw new Error(`${file} does not read var(--gbt-font-mono, …)`)
      expect(normalize(used[1]), file).toBe(normalize(declared[1]))
    }
  })
})

describe('widgets (counter, code chip, icon marker, stat tile…)', () => {
  for (const theme of THEMES) {
    it(`gbt-counter (${theme}): --text-primary on the 14% border wash reaches 7:1 on every surface, primary text on --primary too`, () => {
      for (const surface of surfaces(theme)) {
        const wash = mix(token('border-color', theme), 14, surface)
        expect(
          ratio(token('text-primary', theme), wash),
          `neutral counter over ${surface} (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
      expect(
        ratio(token('text-on-primary', theme), token('primary', theme)),
      ).toBeGreaterThanOrEqual(7)
    })

    it(`gbt-code-chip (${theme}): --text-primary on the --bg-hover chip reaches 7:1 on every surface, also under a hovered row`, () => {
      for (const surface of surfaces(theme)) {
        const chip = hoverOver(theme, surface)
        expect(
          ratio(token('text-primary', theme), chip),
          `chip text over ${surface} (${theme})`,
        ).toBeGreaterThanOrEqual(7)
        for (const name of ['text-secondary', 'color-success-text', 'color-error-text']) {
          expect(
            ratio(token(name, theme), chip),
            `--${name} over the chip on ${surface} (${theme})`,
          ).toBeGreaterThanOrEqual(4.5)
        }
      }
    })

    it(`gbt-icon-marker (${theme}): every tone's glyph stays perceivable on its disc, on every surface`, () => {
      for (const tone of ['success', 'warning', 'error', 'info']) {
        expect(
          ratio(token(`color-${tone}-bg-text`, theme), token(`color-${tone}-bg`, theme)),
          `--color-${tone}-bg-text on --color-${tone}-bg (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
      for (const surface of surfaces(theme)) {
        expect(
          ratio(token('text-secondary', theme), mix(token('border-color', theme), 18, surface)),
          `neutral marker over ${surface} (${theme})`,
        ).toBeGreaterThanOrEqual(4.5)
        expect(
          ratio(token('primary', theme), mix(token('primary', theme), 12, surface)),
          `primary marker over ${surface} (${theme})`,
        ).toBeGreaterThanOrEqual(4.5)
      }
      for (const surface of planes(theme)) {
        for (const name of [
          'text-secondary',
          'primary',
          'color-success-text',
          'color-warning-text',
          'color-error-text',
          'color-info-bg-text',
        ]) {
          expect(
            ratio(token(name, theme), surface),
            `outline marker --${name} on ${surface} (${theme})`,
          ).toBeGreaterThanOrEqual(4.5)
        }
      }
    })

    it(`gbt-stat-tile (${theme}): label, figure, hint and trend colours reach 7:1 on the tile background`, () => {
      for (const name of [
        'text-primary',
        'text-secondary',
        'color-success-text',
        'color-error-text',
      ]) {
        expect(
          ratio(token(name, theme), token('bg-principal', theme)),
          `--${name} on the stat tile (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
    })

    it(`gbt-disclosure (${theme}): text on the toggle hover fill and on the tinted panel reaches 7:1`, () => {
      for (const base of planes(theme)) {
        for (const name of ['text-primary', 'text-secondary']) {
          expect(
            ratio(token(name, theme), hoverOver(theme, base)),
            `--${name} on --bg-hover over ${base} (${theme})`,
          ).toBeGreaterThanOrEqual(7)
        }
      }
    })
  }
})

describe('navigation (nav tabs, app-shell nav group, compact search)', () => {
  for (const theme of THEMES) {
    it(`gbt-nav-tabs (${theme}): link text reaches 7:1 on every surface, also under hover, and the active pill keeps 7:1`, () => {
      for (const surface of surfaces(theme)) {
        for (const name of ['text-primary', 'text-secondary']) {
          expect(
            ratio(token(name, theme), surface),
            `--${name} on ${surface} (${theme})`,
          ).toBeGreaterThanOrEqual(7)
        }
      }
      for (const base of planes(theme)) {
        const pill = mix(token('primary', theme), 10, base)
        expect(
          ratio(token('text-primary', theme), pill),
          `active pill over ${base} (${theme})`,
        ).toBeGreaterThanOrEqual(7)
        expect(
          ratio(token('primary', theme), pill),
          `active icon over ${base} (${theme})`,
        ).toBeGreaterThanOrEqual(4.5)
      }
    })

    it(`gbt-nav-tabs (${theme}): the underline of the active tab and the badge meet their bars`, () => {
      for (const base of planes(theme)) {
        expect(
          ratio(token('primary', theme), base),
          `active underline on ${base} (${theme})`,
        ).toBeGreaterThanOrEqual(3)
      }
      for (const surface of surfaces(theme)) {
        const wash = mix(token('border-color', theme), 14, surface)
        expect(
          ratio(token('text-primary', theme), wash),
          `badge over ${surface} (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
      expect(
        ratio(token('text-on-primary', theme), token('primary', theme)),
      ).toBeGreaterThanOrEqual(7)
    })

    it(`gbt-app-shell-nav-group (${theme}): the group's toggle and sub-links keep 7:1 on the shell's panel, hover included`, () => {
      const panel = token('bg-panel', theme)
      for (const surface of [panel, hoverOver(theme, panel)]) {
        for (const name of ['text-primary', 'text-secondary']) {
          expect(
            ratio(token(name, theme), surface),
            `--${name} on ${surface} (${theme})`,
          ).toBeGreaterThanOrEqual(7)
        }
      }
      expect(
        ratio(token('text-on-primary', theme), token('primary', theme)),
      ).toBeGreaterThanOrEqual(7)
      expect(
        ratio(token('text-primary', theme), token('bg-principal', theme)),
      ).toBeGreaterThanOrEqual(7)
    })

    it(`gbt-search-bar compact toggle (${theme}): the icon button reaches 7:1 on the header surfaces, hover included`, () => {
      for (const surface of surfaces(theme)) {
        expect(
          ratio(token('text-primary', theme), surface),
          `search icon on ${surface} (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
    })
  }
})
