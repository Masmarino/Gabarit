import {
  SCOPES,
  THEMES,
  mixinBody,
  over,
  ratio,
  readTokens,
  token,
} from '../../testing/theme-colors'

describe('the ground and its surfaces', () => {
  const glassScss = readTokens('_glass.scss')
  const glassMixin = (name: string) => mixinBody(glassScss, name)

  it('on-ground gives the text and the edges their shades on the ground, wherever a surface is laid', () => {
    const onGround = glassMixin('on-ground')
    expect(onGround).toContain('--text-discret: var(--gbt-ground-text-discret);')
    expect(onGround).toContain('--border-color: var(--gbt-ground-border);')
    for (const tone of ['success', 'warning', 'error']) {
      expect(onGround).toContain(`--color-${tone}-text: var(--color-${tone}-bg-text);`)
    }
    expect(glassMixin('ground')).toContain('@include on-ground;')
    expect(glassMixin('surface')).toContain('@include on-ground;')
    for (const recipe of ['glass', 'liquid-glass', 'liquid-control']) {
      expect(glassMixin(recipe), recipe).toContain('@include surface(')
    }
  })

  for (const theme of THEMES) {
    const scope = theme === 'light' ? SCOPES.light : SCOPES.dark
    const ground = /--gbt-ground:\s*([^;]+);/.exec(scope)![1]
    const stops = [...ground.matchAll(/#[0-9a-f]{6}/gi)].map((m) => m[0])
    const glassOver = (density: string, stop: string) => token(`gbt-glass-${density}`, theme, stop)

    const TEXT = ['text-primary', 'text-secondary', 'gbt-ground-text-discret', 'primary']
    const STATUS = ['color-success-bg-text', 'color-warning-bg-text', 'color-error-bg-text']

    it(`finds the ground's colours (${theme})`, () => {
      expect(stops.length).toBeGreaterThanOrEqual(2)
    })

    for (const name of [...TEXT, ...STATUS, 'color-info-bg-text']) {
      it(`--${name} reaches 7:1 on the bare ground and under thin, regular and thick glass (${theme})`, () => {
        for (const stop of stops) {
          const surfaces = [stop, ...['thin', 'regular', 'thick'].map((d) => glassOver(d, stop))]
          for (const surface of surfaces) {
            expect(
              ratio(token(name, theme), surface),
              `${name} on ${surface}`,
            ).toBeGreaterThanOrEqual(7)
          }
        }
      })
    }

    it(`the text on the liquid glass reaches 7:1 at every colour of the ground (${theme})`, () => {
      for (const stop of stops) {
        const liquid = glassOver('liquid', stop)
        for (const name of ['text-primary', 'gbt-liquid-text']) {
          expect(ratio(token(name, theme), liquid), `${name} on ${liquid}`).toBeGreaterThanOrEqual(
            7,
          )
        }
      }
    })

    const glassScssValue = (name: string) =>
      Number(new RegExp(`\\$${name}: ([\\d.]+)`).exec(glassScss)![1])

    it(`the values of the glass are the tokens' (${theme})`, () => {
      expect(glassScssValue('press-scale')).toBe(1.04)
      expect(glassScssValue('press-light')).toBe(0.14)
      expect(glassScssValue('press-light-core')).toBeLessThan(0.14)
      expect(glassScssValue('prominent')).toBe(86)
      expect(glassScss).toContain(
        '$chosen-tint: var(--gbt-ground-accent, color-mix(in srgb, var(--accent) 50%, var(--primary)));',
      )
    })

    it(`the text on the prominent and on the chosen glass reaches 7:1 at every colour of the ground (${theme})`, () => {
      const prominent = glassScssValue('prominent') / 100
      const chosen = over(token('accent', theme), 0.5, token('primary', theme))
      for (const stop of stops) {
        for (const [what, tint] of [
          ['prominent', token('primary', theme)],
          ['chosen', chosen],
        ]) {
          const glass = over(tint, prominent, stop)
          expect(
            ratio(token('text-on-primary', theme), glass),
            `${what} glass ${glass} over ${stop}`,
          ).toBeGreaterThanOrEqual(7)
        }
      }
    })

    it(`the text on a held liquid glass reaches 7:1 (${theme})`, () => {
      const light = glassScssValue('press-light-core')
      for (const stop of stops) {
        const held = over('#ffffff', light, glassOver('liquid', stop))
        for (const name of ['text-primary', 'gbt-liquid-text']) {
          expect(ratio(token(name, theme), held), `${name} on ${held}`).toBeGreaterThanOrEqual(7)
        }
      }
    })

    it(`the label on the lens of a segmented control or of a page's tabs reaches 7:1 (${theme})`, () => {
      expect(glassScss).toContain(
        '$lens-light: linear-gradient(var(--gbt-relief-highlight), var(--gbt-relief-highlight));',
      )
      for (const stop of stops) {
        const lens = token('gbt-relief-highlight', theme, glassOver('liquid', stop))
        expect(
          ratio(token('text-primary', theme), lens),
          `label on ${lens}`,
        ).toBeGreaterThanOrEqual(7)
      }
    })

    it(`a field's edge with the focus reaches 3:1 on its hollow of thin glass (${theme})`, () => {
      expect(glassMixin('glass-hollow-focus')).toContain('border-color: $main;')
      expect(glassScss).toContain('$main: var(--gbt-ground-accent, var(--primary));')
      for (const stop of stops) {
        for (const surface of [
          stop,
          glassOver('thin', stop),
          glassOver('regular', stop),
          glassOver('thick', stop),
        ]) {
          expect(
            ratio(token('primary', theme), surface),
            `focused edge on ${surface}`,
          ).toBeGreaterThanOrEqual(3)
        }
      }
    })

    if (theme === 'light') {
      const backdrop = (stop: string) => over('#000000', 0.4, stop)
      const content = ['text-primary', 'text-secondary', 'gbt-ground-text-discret']
      const sheet = ['text-primary', 'gbt-liquid-text']
      const lightSurfaces = (): [string, string[]][] =>
        stops.flatMap((stop) => [
          [glassOver('regular', stop), content] as [string, string[]],
          [glassOver('thick', stop), content] as [string, string[]],
          [glassOver('thick', backdrop(stop)), sheet] as [string, string[]],
        ])
      const ink = (alpha: number, base: string) => over(token('text-primary', theme), alpha, base)

      it(`holds-controls gives the controls laid in it their shade, light only (light)`, () => {
        const holds = glassMixin('holds-controls')
        for (const name of ['low', 'contact', 'group-low']) {
          expect(holds).toMatch(
            new RegExp(`--gbt-nested-${name}: light-dark\\([^;]+, transparent\\);`),
          )
        }
        expect(glassMixin('glass-hollow')).toContain(
          'border: 1px solid var(--gbt-field-border, transparent);',
        )
        expect(glassMixin('glass-hollow')).toContain('background: var(--gbt-field-ground, ')
      })

      it(`the bottom of a chip's edge stands out at 1.3:1, the text keeps 7:1 (light)`, () => {
        for (const [surface, texts] of lightSurfaces()) {
          const chip = token('gbt-glass-liquid', theme, surface)
          const low = ink(glassScssValue('nested-low'), chip)
          expect(ratio(low, surface), `chip's bottom ${low} on ${surface}`).toBeGreaterThanOrEqual(
            1.3,
          )
          const hollow = token('gbt-glass-thin', theme, surface)
          for (const inside of [surface, chip, hollow]) {
            for (const name of texts) {
              expect(
                ratio(token(name, theme), inside),
                `${name} on ${inside}`,
              ).toBeGreaterThanOrEqual(7)
            }
          }
        }
      })
    }

    it(`a field's edge on the ground reaches 3:1, bare and under the liquid glass (${theme})`, () => {
      for (const stop of stops) {
        for (const surface of [stop, glassOver('liquid', stop), glassOver('thin', stop)]) {
          expect(
            ratio(token('gbt-ground-border', theme), surface),
            `edge on ${surface}`,
          ).toBeGreaterThanOrEqual(3)
        }
      }
    })
  }
})
