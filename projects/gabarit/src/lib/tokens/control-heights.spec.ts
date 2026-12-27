import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { controlHeightPx } from '../../testing/control-height'

const COMPONENTS = join(process.cwd(), 'projects/gabarit')
const read = (file: string) => readFileSync(join(COMPONENTS, file), 'utf8')

function ruleBody(source: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const found = new RegExp(`^[ \\t]*${escaped} \\{`, 'm').exec(source)
  if (!found) {
    throw new Error(`no rule '${selector}'`)
  }
  let depth = 0
  let body = ''
  for (let i = source.indexOf('{', found.index); i < source.length; i++) {
    const ch = source[i]
    if (ch === '{') {
      depth++
      if (depth === 1) continue
    } else if (ch === '}') {
      depth--
      if (depth === 0) return body
    }
    if (depth === 1) body += ch
  }
  throw new Error(`unclosed rule '${selector}'`)
}

// jsdom has no layout: these read the stylesheets.
describe('control heights', () => {
  it('resolves the scale to 32 / 38 / 44px', () => {
    expect(controlHeightPx('sm')).toBe(32)
    expect(controlHeightPx('md')).toBe(38)
    expect(controlHeightPx('lg')).toBe(44)
  })

  it.each([
    ['input/input.scss', 'input', 'height', 'md'],
    ['input/input.scss', '&--sm input', 'height', 'sm'],
    ['select/select.scss', '.gbt-select__trigger', 'height', 'md'],
    ['select/select.scss', ':host(.gbt-select--sm) .gbt-select__trigger', 'height', 'sm'],
    ['autocomplete/autocomplete.scss', '.gbt-autocomplete__input', 'height', 'md'],
    ['date-picker/calendar-field.scss', '.gbt-date-picker__trigger', 'height', 'md'],
    ['tag-input/tag-input.scss', '.gbt-tag-input__field', 'min-height', 'md'],
    ['list-toolbar/list-toolbar.scss', '.gbt-list-toolbar__direction', 'height', 'md'],
    ['list-toolbar/list-toolbar.scss', '.gbt-list-toolbar__direction', 'width', 'md'],
    ['copy-field/copy-field.scss', '.gbt-copy-field__value', 'min-height', 'sm'],
    ['secret-reveal/secret-reveal.scss', '.gbt-secret-reveal__value', 'min-height', 'sm'],
  ])('%s: `%s` takes its %s from the %s control height', (file, selector, property, tier) => {
    expect(ruleBody(read(file), selector)).toMatch(
      new RegExp(`(^|[\\s;])${property}:\\s*var\\(--gbt-control-height-${tier}\\);`),
    )
  })

  it('makes the segmented control, track included, the sm control height', () => {
    const scss = read('segmented-control/segmented-control.scss')
    expect(ruleBody(scss, '.gbt-segmented-control')).toMatch(/\spadding: 2px;/)
    expect(ruleBody(scss, '.gbt-segmented-control__option')).toMatch(
      /\smin-height: calc\(var\(--gbt-control-height-sm\) - 4px\);/,
    )
    expect(ruleBody(scss, '.gbt-segmented-control--sm .gbt-segmented-control__option')).not.toMatch(
      /height/,
    )
  })

  it.each([
    'input/input.scss',
    'select/select.scss',
    'autocomplete/autocomplete.scss',
    'date-picker/calendar-field.scss',
    'date-picker/date-picker.scss',
    'date-picker/date-range-picker/date-range-picker.scss',
    'tag-input/tag-input.scss',
    'list-toolbar/list-toolbar.scss',
  ])('%s hard-codes no control height', (file) => {
    expect(read(file)).not.toMatch(/(^|\s)(min-)?height:\s*(40px|35px|2\.5rem|2\.1875rem);/m)
  })
})
