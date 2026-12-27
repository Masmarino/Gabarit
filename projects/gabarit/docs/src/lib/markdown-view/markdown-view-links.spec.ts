import { ErrorHandler } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { Router } from '@angular/router'
import { decodeFragment, MarkdownOutlineEntry, MarkdownView } from './markdown-view'
import { render } from './testing/markdown-view-testing'
describe('MarkdownView routed links (opt-in)', () => {
  function render(content: string, prefix: string | null) {
    const navigateByUrl = vi.fn(() => Promise.resolve(true))
    TestBed.configureTestingModule({
      providers: [{ provide: Router, useValue: { navigateByUrl } }],
    })
    const fixture = TestBed.createComponent(MarkdownView)
    fixture.componentRef.setInput('content', content)
    fixture.componentRef.setInput('routedLinkPrefix', prefix)
    fixture.detectChanges()
    const el = fixture.nativeElement as HTMLElement
    const click = (href: string, init: MouseEventInit = {}) => {
      let prevented = false
      const record = (event: Event) => {
        prevented = event.defaultPrevented
        event.preventDefault()
      }
      el.addEventListener('click', record)
      el.querySelector(`a[href="${href}"]`)!.dispatchEvent(
        new MouseEvent('click', { bubbles: true, cancelable: true, button: 0, ...init }),
      )
      el.removeEventListener('click', record)
      return prevented
    }
    return { click, navigateByUrl }
  }

  const LINKS =
    '[ref](/docs/ci-cd/reference-yaml#variables) [accueil](/docs) [autre](/docsearch) [dépôt](/repositories/a/b) [site](https://example.com/docs/x)'

  it('sends a link under the prefix, fragment included, through the router', () => {
    const { click, navigateByUrl } = render(LINKS, '/docs')

    expect(click('/docs/ci-cd/reference-yaml#variables')).toBe(true)
    expect(click('/docs')).toBe(true)
    expect(navigateByUrl.mock.calls).toEqual([['/docs/ci-cd/reference-yaml#variables'], ['/docs']])
  })

  it('leaves other paths, look-alike prefixes and external links to the browser', () => {
    const { click, navigateByUrl } = render(LINKS, '/docs')

    for (const href of ['/docsearch', '/repositories/a/b', 'https://example.com/docs/x']) {
      expect(click(href), href).toBe(false)
    }
    expect(navigateByUrl).not.toHaveBeenCalled()
  })

  it('leaves modified and middle clicks to the browser (new tab)', () => {
    const { click, navigateByUrl } = render(LINKS, '/docs')

    expect(click('/docs', { ctrlKey: true })).toBe(false)
    expect(click('/docs', { metaKey: true })).toBe(false)
    expect(click('/docs', { button: 1 })).toBe(false)
    expect(navigateByUrl).not.toHaveBeenCalled()
  })

  it('is off by default: a README link reloads as before', () => {
    const { click, navigateByUrl } = render(LINKS, null)

    expect(click('/docs/ci-cd/reference-yaml#variables')).toBe(false)
    expect(navigateByUrl).not.toHaveBeenCalled()
  })
})

describe('decodeFragment', () => {
  it('percent-decodes a fragment (accented slugs are encoded in links)', () => {
    expect(decodeFragment('pr%C3%A9requis')).toBe('prérequis')
    expect(decodeFragment('installation')).toBe('installation')
  })

  it('returns a malformed %-sequence as written instead of throwing', () => {
    expect(() => decodeFragment('%E0%A4%A')).not.toThrow()
    expect(decodeFragment('%E0%A4%A')).toBe('%E0%A4%A')
    expect(decodeFragment('100%')).toBe('100%')
  })
})

describe('MarkdownView', () => {
  describe('outline and heading ids', () => {
    function renderWithOutline(content: string, headingOffset?: number) {
      const fixture = TestBed.createComponent(MarkdownView)
      const emitted: MarkdownOutlineEntry[][] = []
      fixture.componentInstance.outline.subscribe((entries) => emitted.push(entries))
      fixture.componentRef.setInput('content', content)
      if (headingOffset !== undefined) {
        fixture.componentRef.setInput('headingOffset', headingOffset)
      }
      fixture.detectChanges()
      return {
        fixture,
        el: fixture.nativeElement as HTMLElement,
        emitted,
        last: () => emitted[emitted.length - 1],
      }
    }

    it('emits the h2–h4 headings in document order, with their text and id', () => {
      const { last } = renderWithOutline(
        '# FerrisGit\n\n## Installation\n\n### Prérequis\n\n#### Linux\n\n##### Détail\n\n## Utilisation',
      )

      expect(last()).toEqual([
        { level: 2, text: 'Installation', id: 'user-content-installation' },
        { level: 3, text: 'Prérequis', id: 'user-content-prérequis' },
        { level: 4, text: 'Linux', id: 'user-content-linux' },
        { level: 2, text: 'Utilisation', id: 'user-content-utilisation' },
      ])
    })

    it('gives every rendered h1–h4 its slug id on the DOM (h5/h6 keep none)', () => {
      const { el } = renderWithOutline(
        '# FerrisGit\n\n## Installation\n\n#### Linux\n\n##### Détail',
      )

      expect(el.querySelector('h1')?.id).toBe('user-content-ferrisgit')
      expect(el.querySelector('h2')?.id).toBe('user-content-installation')
      expect(el.querySelector('h4')?.id).toBe('user-content-linux')
      expect(el.querySelector('h5')?.hasAttribute('id')).toBe(false)
      expect(el.querySelector('#user-content-installation')?.textContent).toBe('Installation')
    })

    it('slugs like GitHub: lower case, accents kept, punctuation dropped, spaces as single hyphens', () => {
      const { last } = renderWithOutline(
        '## Démarrage rapide : v1.2 !\n\n## Le module `gix` (lecture)\n\n## 🚀 !!!',
      )

      expect(last().map((entry) => entry.id)).toEqual([
        'user-content-démarrage-rapide-v12',
        'user-content-le-module-gix-lecture',
        'user-content-section',
      ])
      expect(last()[1].text).toBe('Le module gix (lecture)')
    })

    it('de-duplicates repeated titles with -2, -3…', () => {
      const { el, last } = renderWithOutline(
        '## Exemple\n\n## Exemple\n\n### Exemple\n\n## Exemple 2',
      )

      expect(last().map((entry) => entry.id)).toEqual([
        'user-content-exemple',
        'user-content-exemple-2',
        'user-content-exemple-3',
        'user-content-exemple-2-2',
      ])
      const ids = Array.from(el.querySelectorAll('[id]')).map((node) => node.id)
      expect(new Set(ids).size).toBe(ids.length)
    })

    it('ignores "headings" inside code, and leaves quoted or folded headings out of the outline', () => {
      const { el, last } = renderWithOutline(
        '## Vrai titre\n\n```md\n## Pas un titre\n```\n\n    ## Indenté\n\n> ## Citation\n\n<details><summary>Plus</summary>\n\n## Replié\n\n</details>',
      )

      expect(last()).toEqual([{ level: 2, text: 'Vrai titre', id: 'user-content-vrai-titre' }])
      expect(el.querySelector('blockquote h2')?.id).toBe('user-content-citation')
      expect(el.querySelector('details h2')?.id).toBe('user-content-replié')
    })

    it('sets the ids after sanitising: an author id on a heading cannot override them', () => {
      const { el, last } = renderWithOutline(
        '<h2 id="x">Titre</h2>\n\n<h3 id="mr-diff-heading">Autre</h3>',
      )

      expect(el.querySelector('h2')?.id).toBe('user-content-titre')
      expect(el.querySelector('h3')?.id).toBe('user-content-autre')
      expect(el.querySelector('#user-content-x')).toBeNull()
      expect(el.querySelector('#mr-diff-heading')).toBeNull()
      expect(last().map((entry) => entry.id)).toEqual(['user-content-titre', 'user-content-autre'])
    })

    it('keeps heading ids unique when an author plants the same id elsewhere', () => {
      const { el } = renderWithOutline('<p id="installation">Leurre</p>\n\n## Installation')

      expect(el.querySelectorAll('#user-content-installation')).toHaveLength(1)
      expect(el.querySelector('#user-content-installation')?.tagName).toBe('H2')
      expect(el.querySelector('p')?.hasAttribute('id')).toBe(false)
    })

    it('takes the heading text as plain text (no markup reaches the outline)', () => {
      const { last } = renderWithOutline('## <img src=x onerror="window.pwned3=1">Sûr **gras**')

      expect(last()).toEqual([{ level: 2, text: 'Sûr gras', id: 'user-content-sûr-gras' }])
      expect((window as unknown as { pwned3?: number }).pwned3).toBeUndefined()
    })

    it('reports the rendered levels when headingOffset shifts them', () => {
      const { el, last } = renderWithOutline('# Un\n\n## Deux\n\n### Trois\n\n#### Quatre', 1)

      expect(last()).toEqual([
        { level: 2, text: 'Un', id: 'user-content-un' },
        { level: 3, text: 'Deux', id: 'user-content-deux' },
        { level: 4, text: 'Trois', id: 'user-content-trois' },
      ])
      expect(el.querySelector('h5')?.textContent).toBe('Quatre')
    })

    it('emits [] for empty content or content without headings', () => {
      expect(renderWithOutline('').last()).toEqual([])
      expect(renderWithOutline('Juste un paragraphe.').last()).toEqual([])
    })

    it('emits again after each render, and only then', () => {
      const { fixture, emitted, last } = renderWithOutline('## Avant')
      expect(emitted).toHaveLength(1)

      fixture.detectChanges()
      expect(emitted).toHaveLength(1)

      fixture.componentRef.setInput('content', '## Après\n\n### Suite')
      fixture.detectChanges()
      expect(emitted).toHaveLength(2)
      expect(last().map((entry) => entry.text)).toEqual(['Après', 'Suite'])
      expect((fixture.nativeElement as HTMLElement).querySelector('h2')?.id).toBe(
        'user-content-après',
      )
    })
  })

  describe('in-content anchor links', () => {
    let attached: HTMLElement | null = null
    let savedMatchMedia: PropertyDescriptor | undefined

    beforeEach(() => {
      savedMatchMedia = Object.getOwnPropertyDescriptor(window, 'matchMedia')
    })

    afterEach(() => {
      attached?.remove()
      attached = null
      if (savedMatchMedia) {
        Object.defineProperty(window, 'matchMedia', savedMatchMedia)
      } else {
        delete (window as { matchMedia?: unknown }).matchMedia
      }
    })

    function renderAttached(content: string) {
      const el = render(content)
      attached = el
      document.body.appendChild(el)
      const spies = new Map<string, ReturnType<typeof vi.fn>>()
      for (const node of Array.from(el.querySelectorAll<HTMLElement>('[id], a[name]'))) {
        const spy = vi.fn()
        node.scrollIntoView = spy
        spies.set(node.id || node.getAttribute('name')!, spy)
      }
      return { el, spies }
    }

    function click(el: HTMLElement, link: Element, init: MouseEventInit = {}) {
      let prevented = false
      const record = (event: Event) => {
        prevented = event.defaultPrevented
        event.preventDefault()
      }
      el.addEventListener('click', record)
      link.dispatchEvent(
        new MouseEvent('click', { bubbles: true, cancelable: true, button: 0, ...init }),
      )
      el.removeEventListener('click', record)
      return prevented
    }

    const DOC =
      '[Installation](#installation) [Direct](#user-content-utilisation) [Nulle part](#absent)\n\n## Installation\n\nPas à pas.\n\n## Utilisation\n\nAu quotidien.'

    it('scrolls to the heading of a [x](#slug) link (id user-content-slug) and focuses it', () => {
      const { el, spies } = renderAttached(DOC)
      const heading = el.querySelector<HTMLElement>('#user-content-installation')!

      const prevented = click(el, el.querySelector('a[href="#installation"]')!)

      expect(prevented).toBe(true)
      expect(spies.get('user-content-installation')).toHaveBeenCalledTimes(1)
      expect(spies.get('user-content-installation')).toHaveBeenCalledWith({
        behavior: 'smooth',
        block: 'start',
      })
      expect(spies.get('user-content-utilisation')).not.toHaveBeenCalled()
      expect(heading.getAttribute('tabindex')).toBe('-1')
      expect(document.activeElement).toBe(heading)
    })

    it('also follows a link written with the full user-content- id', () => {
      const { el, spies } = renderAttached(DOC)

      expect(click(el, el.querySelector('a[href="#user-content-utilisation"]')!)).toBe(true)
      expect(spies.get('user-content-utilisation')).toHaveBeenCalledTimes(1)
    })

    it('decodes the fragment (accented slugs are percent-encoded in links)', () => {
      const { el, spies } = renderAttached('[Prérequis](#pr%C3%A9requis)\n\n## Prérequis')

      expect(click(el, el.querySelector('a')!)).toBe(true)
      expect(spies.get('user-content-prérequis')).toHaveBeenCalledTimes(1)
    })

    // `dispatchEvent` swallows a listener's error and Angular hands it to the ErrorHandler.
    it('looks a malformed fragment up as written: no error, stays on the page, scrolls to the matching anchor', () => {
      const errorHandler = TestBed.inject(ErrorHandler)
      const handleError = vi.spyOn(errorHandler, 'handleError')
      const { el, spies } = renderAttached(
        '[Cassé](#%E0%A4%A) [Titre](#titre)\n\n<a name="%E0%A4%A"></a>\n\n## Titre',
      )
      expect(spies.has('user-content-%E0%A4%A')).toBe(true)

      expect(click(el, el.querySelector('a[href="#%E0%A4%A"]')!)).toBe(true)

      expect(handleError).not.toHaveBeenCalled()
      expect(spies.get('user-content-%E0%A4%A')).toHaveBeenCalledTimes(1)
      expect(spies.get('user-content-titre')).not.toHaveBeenCalled()

      expect(click(el, el.querySelector('a[href="#titre"]')!)).toBe(true)
      expect(spies.get('user-content-titre')).toHaveBeenCalledTimes(1)
      handleError.mockRestore()
    })

    it('does nothing (but still stays on the page) for an unknown target', () => {
      const { el, spies } = renderAttached(DOC)

      expect(click(el, el.querySelector('a[href="#absent"]')!)).toBe(true)
      for (const spy of spies.values()) {
        expect(spy).not.toHaveBeenCalled()
      }
    })

    it('jumps without animation when the reader prefers reduced motion', () => {
      Object.defineProperty(window, 'matchMedia', {
        configurable: true,
        writable: true,
        value: vi.fn((query: string) => ({
          matches: query === '(prefers-reduced-motion: reduce)',
        })),
      })
      const { el, spies } = renderAttached(DOC)

      click(el, el.querySelector('a[href="#installation"]')!)

      expect(spies.get('user-content-installation')).toHaveBeenCalledWith({
        behavior: 'auto',
        block: 'start',
      })
    })

    it('handles a click on markup inside the link too', () => {
      const { el, spies } = renderAttached('[**Installation**](#installation)\n\n## Installation')

      expect(click(el, el.querySelector('a strong')!)).toBe(true)
      expect(spies.get('user-content-installation')).toHaveBeenCalledTimes(1)
    })

    it('leaves ctrl/meta/shift-clicks and middle clicks to the browser (new tab, new window)', () => {
      const { el, spies } = renderAttached(DOC)
      const link = el.querySelector('a[href="#installation"]')!

      expect(click(el, link, { ctrlKey: true })).toBe(false)
      expect(click(el, link, { metaKey: true })).toBe(false)
      expect(click(el, link, { shiftKey: true })).toBe(false)
      expect(click(el, link, { button: 1 })).toBe(false)
      expect(spies.get('user-content-installation')).not.toHaveBeenCalled()
    })

    it('leaves external and relative links alone', () => {
      const { el } = renderAttached(
        '[Site](https://example.com/#installation) [Autre page](Autre-page) [Section](Autre-page#installation)\n\n## Installation',
      )

      for (const link of Array.from(el.querySelectorAll('a'))) {
        expect(click(el, link), link.getAttribute('href')!).toBe(false)
      }
    })

    it("stops listening once destroyed (the listener is the template's own)", () => {
      const fixture = TestBed.createComponent(MarkdownView)
      fixture.componentRef.setInput('content', '[Installation](#installation)\n\n## Installation')
      fixture.detectChanges()
      const el = fixture.nativeElement as HTMLElement
      attached = el
      document.body.appendChild(el)
      const link = el.querySelector('a')!
      fixture.destroy()

      expect(click(el, link)).toBe(false)
    })
  })
})
