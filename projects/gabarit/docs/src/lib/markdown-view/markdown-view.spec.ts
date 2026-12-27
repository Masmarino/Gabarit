import DOMPurify from 'dompurify'
import { marked } from 'marked'
import { nameTaskCheckboxes, makeScrollableBlocksFocusable } from './markdown-view'
import { render } from './testing/markdown-view-testing'
describe('makeScrollableBlocksFocusable', () => {
  it('lets the keyboard reach every code block and table, so a wide one can be scrolled sideways', () => {
    const container = document.createElement('div')
    container.innerHTML =
      '<p>Texte</p><pre><code>cargo build</code></pre><pre><code>cargo test</code></pre><table><tr><td>a</td></tr></table>'

    makeScrollableBlocksFocusable(container, { codeBlock: 'Code block', table: 'Table' })

    const blocks = Array.from(container.querySelectorAll('pre'))
    expect(blocks.map((pre) => pre.getAttribute('tabindex'))).toEqual(['0', '0'])
    expect(blocks.map((pre) => pre.getAttribute('aria-label'))).toEqual([
      'Code block',
      'Code block',
    ])
    expect(container.querySelector('table')?.getAttribute('tabindex')).toBe('0')
    expect(container.querySelector('table')?.getAttribute('aria-label')).toBe('Table')
    expect(container.querySelector('p')?.hasAttribute('tabindex')).toBe(false)
  })
})

describe('nameTaskCheckboxes', () => {
  it('names each task-list checkbox by its item, so its state is announced with what it is about', () => {
    const container = document.createElement('div')
    container.innerHTML =
      '<ul><li><input type="checkbox" checked disabled> Le port est libre</li><li><p><input type="checkbox" disabled> La clé est sauvegardée</p></li></ul>'

    nameTaskCheckboxes(container)

    expect(
      Array.from(container.querySelectorAll('input')).map((box) => box.getAttribute('aria-label')),
    ).toEqual(['Le port est libre', 'La clé est sauvegardée'])
  })
})

describe('MarkdownView', () => {
  it('renders basic markdown as HTML', () => {
    const el = render('# Title\n\nSome **bold** text.')
    expect(el.querySelector('h1')?.textContent).toBe('Title')
    expect(el.querySelector('strong')?.textContent).toBe('bold')
  })

  it('strips a raw script tag rather than rendering it', () => {
    const el = render('Hello <script>window.pwned = true;</script> world')
    expect(el.querySelector('script')).toBeNull()
    expect((window as unknown as { pwned?: boolean }).pwned).toBeUndefined()
  })

  it('strips an inline event handler attribute', () => {
    const el = render('<img src="x" onerror="window.pwned2=true">')
    const img = el.querySelector('img')
    expect(img?.getAttribute('onerror')).toBeNull()
  })

  it('strips a javascript: link target', () => {
    const el = render('<a href="javascript:alert(1)">clic</a> [aussi](javascript:alert(2))')
    for (const a of Array.from(el.querySelectorAll('a'))) {
      expect(a.getAttribute('href') ?? '').not.toContain('javascript:')
    }
  })

  describe('hardening', () => {
    it('drops a <style> element and its rules', () => {
      const el = render('<style>body{display:none}</style>\n\nTexte')
      expect(el.querySelector('style')).toBeNull()
      expect(el.textContent).not.toContain('display:none')
      expect(el.textContent).toContain('Texte')
    })

    it('drops a <style> element hidden inside an <svg>', () => {
      const el = render('<svg><style>body{display:none}</style><circle r="4"></circle></svg>')
      expect(el.querySelector('style')).toBeNull()
      expect(el.textContent).not.toContain('display:none')
    })

    it('drops inline style attributes (no full-page overlay)', () => {
      const el = render(
        '<div style="position:fixed;inset:0;z-index:9999">Overlay</div>\n\n<span style="color:red">rouge</span>',
      )
      expect(el.querySelector('[style]')).toBeNull()
      expect(el.textContent).toContain('Overlay')
    })

    it('drops a fake login form: the form, the password field and the button', () => {
      const el = render(
        '<form action="https://evil.example/steal"><input type="password" name="pw"><input type="text"><input><button>Se reconnecter</button></form>',
      )
      expect(el.querySelector('form')).toBeNull()
      expect(el.querySelector('input')).toBeNull()
      expect(el.querySelector('button')).toBeNull()
      expect(el.innerHTML).not.toContain('evil.example')
    })

    it('drops the other form controls and dialogs', () => {
      const el = render(
        '<textarea>a</textarea><select><optgroup><option>b</option></optgroup></select><fieldset>c</fieldset><dialog open>d</dialog>',
      )
      for (const tag of ['textarea', 'select', 'option', 'optgroup', 'fieldset', 'dialog']) {
        expect(el.querySelector(tag), tag).toBeNull()
      }
    })

    it('drops popover attributes', () => {
      const el = render(
        '<div popover id="pop">Surprise</div>\n\n<a popovertarget="pop" popovertargetaction="show">ouvrir</a>',
      )
      expect(el.querySelector('[popover]')).toBeNull()
      expect(el.querySelector('[popovertarget]')).toBeNull()
      expect(el.querySelector('[popovertargetaction]')).toBeNull()
    })

    it("prefixes author ids and names so they cannot collide with the page's own ids", () => {
      const el = render('<div id="mr-diff-heading">Titre</div>\n\n<a name="top">ancre</a>')
      expect(el.querySelector('#mr-diff-heading')).toBeNull()
      expect(el.querySelector('.gbt-markdown-view div')?.id).toBe('user-content-mr-diff-heading')
      expect(el.querySelector('a')?.getAttribute('name')).toBe('user-content-top')
    })

    it('keeps GFM task-list checkboxes, checked state intact but disabled', () => {
      const el = render('- [x] fait\n- [ ] à faire')
      const boxes = Array.from(el.querySelectorAll<HTMLInputElement>('input'))
      expect(boxes.length).toBe(2)
      expect(boxes.map((b) => b.type)).toEqual(['checkbox', 'checkbox'])
      expect(boxes.map((b) => b.checked)).toEqual([true, false])
      expect(boxes.every((b) => b.disabled)).toBe(true)
    })

    it('disables a raw HTML checkbox too', () => {
      const el = render('<input type="checkbox" checked> raw')
      const box = el.querySelector<HTMLInputElement>('input')
      expect(box?.type).toBe('checkbox')
      expect(box?.disabled).toBe(true)
    })

    it('keeps remote images, without a referrer and loaded lazily', () => {
      const el = render('![logo](https://example.com/logo.png)')
      const img = el.querySelector('img')!
      expect(img.getAttribute('src')).toBe('https://example.com/logo.png')
      expect(img.getAttribute('referrerpolicy')).toBe('no-referrer')
      expect(img.getAttribute('loading')).toBe('lazy')
    })

    it('keeps what READMEs, wikis and release notes use: align, image width, details, code language classes', () => {
      const el = render(
        '<p align="center"><img src="https://example.com/a.png" width="120"></p>\n\n<details><summary>Plus</summary>\n\nCaché\n\n</details>\n\n```ts\nconst a = 1;\n```',
      )
      expect(el.querySelector('p')?.getAttribute('align')).toBe('center')
      expect(el.querySelector('img')?.getAttribute('width')).toBe('120')
      expect(el.querySelector('details summary')?.textContent).toBe('Plus')
      expect(el.querySelector('pre code')?.classList).toContain('language-ts')
    })

    it('strips app CSS classes an author could use to spoof the UI', () => {
      const el = render(
        '<span class="sr-only">caché</span> <a class="skip-link" href="#x">passer</a> <p class="gbt-form-error">Erreur</p>',
      )
      expect(el.querySelector('.gbt-markdown-view [class]')).toBeNull()
      expect(el.textContent).toContain('caché')
    })

    it('keeps only language-* classes among several', () => {
      const el = render('<pre><code class="language-ts other sr-only">x</code></pre>')
      expect(el.querySelector('code')?.getAttribute('class')).toBe('language-ts')
    })

    it('keeps language classes with symbols such as c++', () => {
      const el = render('```c++\nint a;\n```')
      expect(el.querySelector('pre code')?.classList).toContain('language-c++')
    })

    it('drops the for attribute, so a label cannot toggle a control of the page', () => {
      const el = render('<label for="gbt-switch-3">Basculer</label>')
      expect(el.querySelector('label')?.hasAttribute('for')).toBe(false)
      expect(el.textContent).toContain('Basculer')
    })

    it('drops tabindex and aria IDREF attributes', () => {
      const el = render(
        '<section tabindex="1" aria-owns="a" aria-controls="b" aria-labelledby="c" aria-describedby="d" aria-label="ok">x</section>',
      )
      const div = el.querySelector('section')!
      expect(div.getAttribute('aria-label')).toBe('ok')
      for (const attr of [
        'tabindex',
        'aria-owns',
        'aria-controls',
        'aria-labelledby',
        'aria-describedby',
      ]) {
        expect(div.hasAttribute(attr), attr).toBe(false)
      }
    })

    it('leaves the global DOMPurify instance alone (the app may use it elsewhere)', () => {
      render('<style>x{}</style>')
      expect(DOMPurify.sanitize('<input type="text"><span style="color:red">x</span>')).toBe(
        '<input type="text"><span style="color:red">x</span>',
      )
    })
  })

  describe('headingOffset', () => {
    it('keeps the markdown heading levels by default', () => {
      const el = render('# Un\n\n## Deux')
      expect(el.querySelector('h1')?.textContent).toBe('Un')
      expect(el.querySelector('h2')?.textContent).toBe('Deux')
    })

    it('shifts every heading down by the offset, capped at h6', () => {
      const el = render('# Un\n\n## Deux\n\n##### Cinq\n\n###### Six', 2)
      expect(el.querySelector('h1')).toBeNull()
      expect(el.querySelector('h2')).toBeNull()
      expect(el.querySelector('h3')?.textContent).toBe('Un')
      expect(el.querySelector('h4')?.textContent).toBe('Deux')
      expect(Array.from(el.querySelectorAll('h6')).map((h) => h.textContent)).toEqual([
        'Cinq',
        'Six',
      ])
    })

    it('does not leak into other markdown renders', () => {
      render('# Décalé', 2)
      expect(render('# Normal').querySelector('h1')?.textContent).toBe('Normal')
      expect(marked.parse('# Direct', { async: false })).toContain('<h1>Direct</h1>')
    })
  })
})
