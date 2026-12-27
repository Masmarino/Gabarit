import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const PACKAGE = join(process.cwd(), 'projects/gabarit')

const CONTROL_MIXINS = new Map(
  [
    ...readFileSync(join(PACKAGE, 'src/lib/tokens/_control.scss'), 'utf8').matchAll(
      /@mixin ([\w-]+)(?:\([^)]*\))? \{([\s\S]*?)\n\}/g,
    ),
  ].map(([, name, body]): [string, string] => [name, body.trim()]),
)

const expand = (source: string): string =>
  source.replace(/@include (?:control\.)?([\w-]+)(?:\([^)]*\))?;/g, (include, name: string) => {
    const body = CONTROL_MIXINS.get(name)
    return body === undefined ? include : expand(body)
  })

/** The source of a stylesheet of the library, the mixins of `_control.scss` written out. */
export const readStylesheet = (path: string): string =>
  expand(readFileSync(path.startsWith('/') ? path : join(PACKAGE, path), 'utf8'))

/** The declarations of a rule, on one line, or null when the stylesheet has no such selector. */
export function ruleBody(scss: string, selector: string): string | null {
  const flat = ' ' + scss.replace(/\/\/.*$/gm, '').replace(/\s+/g, ' ')
  const start = flat.search(new RegExp(`(?:^|[};]) +${selector.replace(/[.[\]()]/g, '\\$&')} \\{`))
  if (start === -1) return null
  const open = flat.indexOf('{', start)
  return flat.slice(open + 1, flat.indexOf('}', open)).trim()
}
