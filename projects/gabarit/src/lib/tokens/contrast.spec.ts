import {
  SCOPES,
  THEMES,
  type Theme,
  hoverOver,
  luminance,
  mix,
  ratio,
  resolve,
  token,
} from '../../testing/theme-colors'

const LIGHT_BG = token('bg-principal', 'light')
const DARK_BG = token('bg-principal', 'dark')
const PANEL_BG_LIGHT = token('bg-panel', 'light')
const PANEL_BG_DARK = token('bg-panel', 'dark')

const CASES: [string, Theme, string, number, string][] = [
  ['text-primary', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['text-secondary', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['text-discret', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['primary', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['color-error-text', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['color-success-text', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['color-warning-text', 'light', LIGHT_BG, 7, '3.2 (AAA)'],
  ['border-color', 'light', LIGHT_BG, 3, '3.3'],
  ['color-error-base', 'light', LIGHT_BG, 3, '3.3'],
  ['color-success-base', 'light', LIGHT_BG, 3, '3.3'],
  ['color-warning-base', 'light', LIGHT_BG, 3, '3.3'],
  ['chart-series-1-base', 'light', LIGHT_BG, 3, '3.3'],
  ['chart-series-2-base', 'light', LIGHT_BG, 3, '3.3'],
  ['chart-series-3-base', 'light', LIGHT_BG, 3, '3.3'],
  ['chart-series-4-base', 'light', LIGHT_BG, 3, '3.3'],
  ['chart-series-5-base', 'light', LIGHT_BG, 3, '3.3'],
  ['chart-series-6-base', 'light', LIGHT_BG, 3, '3.3'],
  ['text-primary', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — app-shell panel background'],
  ['text-secondary', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — app-shell panel background'],
  ['text-primary', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['text-secondary', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['text-discret', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['primary', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['color-error-text', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['color-success-text', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['color-warning-text', 'dark', DARK_BG, 7, '3.2 (AAA)'],
  ['border-color', 'dark', DARK_BG, 3, '3.3'],

  ['color-error-base', 'dark', DARK_BG, 3, '3.3'],
  ['color-success-base', 'dark', DARK_BG, 3, '3.3'],
  ['color-warning-base', 'dark', DARK_BG, 3, '3.3'],
  ['chart-series-1-base', 'dark', DARK_BG, 3, '3.3'],
  ['chart-series-2-base', 'dark', DARK_BG, 3, '3.3'],
  ['chart-series-3-base', 'dark', DARK_BG, 3, '3.3'],
  ['chart-series-4-base', 'dark', DARK_BG, 3, '3.3'],
  ['chart-series-5-base', 'dark', DARK_BG, 3, '3.3'],
  ['chart-series-6-base', 'dark', DARK_BG, 3, '3.3'],
  ['text-primary', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — app-shell panel background'],
  ['text-secondary', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — app-shell panel background'],
  ['primary', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — button link variant on a panel'],
  ['primary', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — button link variant on a panel'],
  ['primary-hover', 'light', LIGHT_BG, 7, '3.2 (AAA) — button link variant, hover'],
  ['primary-hover', 'dark', DARK_BG, 7, '3.2 (AAA) — button link variant, hover'],
  ['color-info-bg-text', 'light', LIGHT_BG, 7, '3.2 (AAA) — outline badge, info'],
  ['color-info-bg-text', 'dark', DARK_BG, 7, '3.2 (AAA) — outline badge, info'],
  ['color-success-text', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-warning-text', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-error-text', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-info-bg-text', 'light', PANEL_BG_LIGHT, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-success-text', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-warning-text', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-error-text', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — outline badge on a panel'],
  ['color-info-bg-text', 'dark', PANEL_BG_DARK, 7, '3.2 (AAA) — outline badge on a panel'],
]

const PAIR_CASES: [string, string, Theme, number, string][] = [
  ['text-on-primary', 'primary', 'light', 7, '3.2 (AAA)'],
  ['text-on-primary', 'primary', 'dark', 7, '3.2 (AAA)'],
  ['text-on-error', 'color-error-fill', 'light', 7, '3.2 (AAA)'],
  ['text-on-error', 'color-error-fill', 'dark', 7, '3.2 (AAA)'],

  ['text-on-primary', 'primary-hover', 'light', 7, '3.2 (AAA) — hover'],
  ['text-on-primary', 'primary-hover', 'dark', 7, '3.2 (AAA) — hover'],
  ['text-on-error', 'color-error-hover', 'light', 7, '3.2 (AAA) — hover'],
  ['text-on-error', 'color-error-hover', 'dark', 7, '3.2 (AAA) — hover'],
  ['color-error-bg-text', 'color-error-bg', 'light', 7, '3.2 (AAA) — ghost-danger button, hover'],
  ['color-error-bg-text', 'color-error-bg', 'dark', 7, '3.2 (AAA) — ghost-danger button, hover'],
  [
    'color-error-bg-text',
    'color-error-bg',
    'light',
    7,
    '3.2 (AAA) — confirm modal, danger icon disc',
  ],
  [
    'color-error-bg-text',
    'color-error-bg',
    'dark',
    7,
    '3.2 (AAA) — confirm modal, danger icon disc',
  ],
  [
    'color-warning-bg-text',
    'color-warning-bg',
    'light',
    7,
    '3.2 (AAA) — confirm modal, warning disc',
  ],
  [
    'color-warning-bg-text',
    'color-warning-bg',
    'dark',
    7,
    '3.2 (AAA) — confirm modal, warning disc',
  ],
  ['color-info-bg-text', 'color-info-bg', 'light', 7, '3.2 (AAA) — confirm modal, neutral disc'],
  ['color-info-bg-text', 'color-info-bg', 'dark', 7, '3.2 (AAA) — confirm modal, neutral disc'],
  ['text-secondary', 'bg-track', 'light', 7, '3.2 (AAA) — segmented control, unselected option'],
  ['text-secondary', 'bg-track', 'dark', 7, '3.2 (AAA) — segmented control, unselected option'],
  ['text-primary', 'bg-track', 'light', 7, '3.2 (AAA) — segmented control, hovered option'],
  ['text-primary', 'bg-track', 'dark', 7, '3.2 (AAA) — segmented control, hovered option'],
  ['color-success-bg-text', 'color-success-bg', 'light', 7, '3.2 (AAA) — copy button, copied'],
  ['color-success-bg-text', 'color-success-bg', 'dark', 7, '3.2 (AAA) — copy button, copied'],
  ['color-error-bg-text', 'color-error-bg', 'light', 7, '3.2 (AAA) — copy button, copy failed'],
  ['color-error-bg-text', 'color-error-bg', 'dark', 7, '3.2 (AAA) — copy button, copy failed'],
]

describe('token contrast', () => {
  for (const [name, theme, bg, threshold, criterion] of CASES) {
    it(`--${name} (${theme}) reaches ${threshold}:1 — criterion ${criterion}`, () => {
      const measured = ratio(token(name, theme), bg)
      expect(measured).toBeGreaterThanOrEqual(threshold)
    })
  }

  for (const [fg, bg, theme, threshold, criterion] of PAIR_CASES) {
    it(`--${fg} on --${bg} (${theme}) reaches ${threshold}:1 — criterion ${criterion}`, () => {
      const measured = ratio(token(fg, theme), token(bg, theme))
      expect(measured).toBeGreaterThanOrEqual(threshold)
    })
  }

  it('ghost button text stays readable on the translucent --bg-hover fill, in both themes', () => {
    for (const [theme, page, panel] of [
      ['light', LIGHT_BG, PANEL_BG_LIGHT],
      ['dark', DARK_BG, PANEL_BG_DARK],
    ] as const) {
      for (const base of [page, panel]) {
        const fill = hoverOver(theme, base)
        for (const name of ['text-primary', 'text-secondary']) {
          expect(
            ratio(token(name, theme), fill),
            `--${name} on --bg-hover over ${base} (${theme})`,
          ).toBeGreaterThanOrEqual(7)
        }
      }
    }
  })

  it('alert, card and empty-state washes keep their text readable, in both themes', () => {
    for (const theme of THEMES) {
      const page = token('bg-principal', theme)

      for (const variant of ['info', 'success', 'warning', 'error']) {
        const wash = mix(token(`color-${variant}-bg`, theme), 55, page)
        expect(
          ratio(token(`color-${variant}-bg-text`, theme), wash),
          `--color-${variant}-bg-text on the subtle ${variant} alert (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }

      for (const bg of [token('bg-panel', theme), mix(token('bg-panel', theme), 55, page)]) {
        expect(
          ratio(token('text-primary', theme), bg),
          `neutral alert text (${theme})`,
        ).toBeGreaterThanOrEqual(7)
        expect(
          ratio(token('text-secondary', theme), bg),
          `neutral alert icon (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }

      const selected = mix(token('primary', theme), 4, page)
      for (const name of ['text-primary', 'text-secondary', 'primary']) {
        expect(
          ratio(token(name, theme), selected),
          `--${name} on a selected card (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }

      for (const tone of ['success', 'warning', 'error']) {
        expect(
          ratio(token(`color-${tone}-bg-text`, theme), token(`color-${tone}-bg`, theme)),
          `--color-${tone}-bg-text on --color-${tone}-bg (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
    }
  })

  it('the card header (above the box, on the page) keeps its text readable, in both themes', () => {
    for (const theme of THEMES) {
      const edge = token('border-color', theme)
      const surfaces = {
        'the page': token('bg-principal', theme),
        'a panel': token('bg-panel', theme),
      }
      for (const [where, surface] of Object.entries(surfaces)) {
        for (const name of ['text-primary', 'text-secondary']) {
          expect(
            ratio(token(name, theme), surface),
            `--${name} in a card header on ${where} (${theme})`,
          ).toBeGreaterThanOrEqual(7)
        }
        expect(
          ratio(token('text-primary', theme), mix(edge, 8, surface)),
          `count pill on ${where} (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
      for (const tone of ['success', 'warning', 'error']) {
        expect(
          ratio(token(`color-${tone}-text`, theme), surfaces['the page']),
          `${tone} card title on the page (${theme})`,
        ).toBeGreaterThanOrEqual(7)
        expect(
          ratio(token(`color-${tone}-text`, theme), surfaces['a panel']),
          `${tone} card title on a panel (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
    }
  })

  it('the segmented track stays distinguishable from the page and from --bg-panel', () => {
    for (const [theme, page, panel] of [
      ['light', LIGHT_BG, PANEL_BG_LIGHT],
      ['dark', DARK_BG, PANEL_BG_DARK],
    ] as const) {
      const track = token('bg-track', theme)
      expect(ratio(track, page), `--bg-track vs page (${theme})`).toBeGreaterThanOrEqual(1.15)
      expect(ratio(track, panel), `--bg-track vs --bg-panel (${theme})`).toBeGreaterThanOrEqual(
        1.15,
      )
    }
  })

  it('status text stays readable on its translucent tint laid on a panel too, in both themes', () => {
    for (const theme of THEMES) {
      const panel = token('bg-panel', theme)
      for (const tone of ['success', 'warning', 'error', 'info']) {
        expect(
          ratio(token(`color-${tone}-bg-text`, theme), token(`color-${tone}-bg`, theme, panel)),
          `--color-${tone}-bg-text on --color-${tone}-bg over a panel (${theme})`,
        ).toBeGreaterThanOrEqual(7)
      }
    }
  })

  it('text on colored banner backgrounds stays readable', () => {
    expect(
      ratio(token('color-error-bg-text', 'light'), token('color-error-bg', 'light')),
    ).toBeGreaterThanOrEqual(7)
    expect(
      ratio(token('color-success-bg-text', 'light'), token('color-success-bg', 'light')),
    ).toBeGreaterThanOrEqual(7)
    expect(
      ratio(token('color-warning-bg-text', 'light'), token('color-warning-bg', 'light')),
    ).toBeGreaterThanOrEqual(7)
    expect(
      ratio(token('color-info-bg-text', 'light'), token('color-info-bg', 'light')),
    ).toBeGreaterThanOrEqual(7)
  })

  it('every hover fill is clearly distinct from its resting state', () => {
    for (const [rest, hover] of [
      ['primary', 'primary-hover'],
      ['color-error-fill', 'color-error-hover'],
    ] as const) {
      for (const theme of THEMES) {
        const delta = Math.abs(luminance(token(rest, theme)) - luminance(token(hover, theme)))
        expect(delta, `--${rest} vs --${hover} (${theme})`).toBeGreaterThan(0.02)
      }
    }
  })

  it('the dark scope resolves different values than the light scope', () => {
    expect(token('text-primary', 'dark')).not.toBe(token('text-primary', 'light'))
    expect(token('bg-principal', 'dark')).not.toBe(token('bg-principal', 'light'))
    expect(token('border-color', 'dark')).not.toBe(token('border-color', 'light'))

    expect(token('text-primary', 'dark')).toBe(resolve('var(--graphite-100)'))
    expect(token('bg-principal', 'dark')).toBe('#1c1c1e')
    expect(token('border-color', 'dark')).toBe(resolve('var(--graphite-500)'))
  })
})

describe('series palette', () => {
  const SERIES = [
    'chart-series-1-base',
    'chart-series-2-base',
    'chart-series-3-base',
    'chart-series-4-base',
    'chart-series-5-base',
    'chart-series-6-base',
  ]

  for (const theme of THEMES) {
    it(`the six series are pairwise distinct (${theme})`, () => {
      const hexes = SERIES.map((s) => token(s, theme))
      expect(new Set(hexes).size).toBe(SERIES.length)
    })
  }

  it('series 1 differs between light theme and dark theme', () => {
    expect(token('chart-series-1-base', 'light')).not.toBe(token('chart-series-1-base', 'dark'))
  })

  it('declares the seven dataviz tokens in the dark block', () => {
    for (const name of [...SERIES, 'chart-grid']) {
      expect(SCOPES.dark, `--${name} absent du mixin sombre`).toContain(`--${name}:`)
    }
  })
})
