import { Component, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { AppShell } from './app-shell'
import { Icon } from '../icon/icon'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { setup, collapseToggle } from './testing/app-shell-testing'

describe('AppShell', () => {
  it('projects content into a focusable main', () => {
    const fixture = setup()
    const main: HTMLElement = fixture.nativeElement.querySelector('main')
    expect(main).not.toBeNull()
    expect(main.getAttribute('tabindex')).toBe('-1')
    expect(main.querySelector('[data-content]')).not.toBeNull()
  })

  it('points the skip link at the main', () => {
    const fixture = setup()
    const link: HTMLAnchorElement = fixture.nativeElement.querySelector('.gbt-app-shell__skip')
    const main: HTMLElement = fixture.nativeElement.querySelector('main')
    expect(link.textContent?.trim()).toBe('Aller au contenu principal')
    expect(link.getAttribute('href')).toBe(`#${main.id}`)
  })

  it('gives each instance a distinct id', () => {
    const first = setup().nativeElement.querySelector('main').id
    const second = setup().nativeElement.querySelector('main').id
    expect(first).not.toBe(second)
  })

  it('names the navigation, projects the brand and the links into it', () => {
    const fixture = setup()
    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(nav.getAttribute('aria-label')).toBe('Navigation principale')
    expect(nav.querySelector('.gbt-app-shell__brand a')?.textContent?.trim()).toBe('Hangar')
    const links = [...nav.querySelectorAll<HTMLAnchorElement>('.gbt-app-shell__link')]
    expect(links.map((a) => a.getAttribute('href'))).toEqual(['/depots', '/utilisateurs'])
  })

  it('denotes the current page via aria-current, not a class', () => {
    const fixture = setup()
    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    const current = [...nav.querySelectorAll<HTMLAnchorElement>('a[aria-current]')]
    expect(current.map((a) => a.getAttribute('href'))).toEqual(['/depots'])
    expect(current[0].getAttribute('aria-current')).toBe('page')
  })

  it('is expanded by default, offering to collapse', () => {
    const fixture = setup()
    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(nav.classList.contains('gbt-app-shell__nav--collapsed')).toBe(false)
    expect(collapseToggle(fixture).getAttribute('aria-label')).toBe('Réduire la navigation')
    expect(collapseToggle(fixture).getAttribute('aria-expanded')).toBe('true')
  })

  it('collapses on click, emitting collapsedChange, and then offers to expand', () => {
    const fixture = setup()
    collapseToggle(fixture).click()
    fixture.detectChanges()

    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(nav.classList.contains('gbt-app-shell__nav--collapsed')).toBe(true)
    expect(collapseToggle(fixture).getAttribute('aria-label')).toBe('Agrandir la navigation')
    expect(collapseToggle(fixture).getAttribute('aria-expanded')).toBe('false')
  })

  it('keeps a single collapse-toggle icon and rotates it 180° when collapsed, instead of swapping icons', () => {
    const fixture = setup()
    const iconName = () =>
      fixture.debugElement.query(By.directive(Icon)).componentInstance.name() as string

    expect(iconName()).toBe('chevrons-left')
    expect(
      collapseToggle(fixture).classList.contains('gbt-app-shell__collapse-toggle--collapsed'),
    ).toBe(false)

    collapseToggle(fixture).click()
    fixture.detectChanges()

    expect(iconName()).toBe('chevrons-left')
    expect(
      collapseToggle(fixture).classList.contains('gbt-app-shell__collapse-toggle--collapsed'),
    ).toBe(true)
  })

  it('expands again on a second click', () => {
    const fixture = setup()
    collapseToggle(fixture).click()
    fixture.detectChanges()
    collapseToggle(fixture).click()
    fixture.detectChanges()

    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(nav.classList.contains('gbt-app-shell__nav--collapsed')).toBe(false)
    expect(collapseToggle(fixture).getAttribute('aria-label')).toBe('Réduire la navigation')
  })

  it('does not collapse on its own if the consumer never updates the bound value (fully controlled)', () => {
    @Component({
      standalone: true,
      imports: [AppShell],
      template: `
        <gbt-app-shell
          navLabel="Navigation principale"
          skipLabel="Aller au contenu principal"
          openMenuLabel="Ouvrir la navigation"
          closeMenuLabel="Fermer la navigation"
          collapseLabel="Réduire la navigation"
          expandLabel="Agrandir la navigation"
        >
          <a shell-brand href="/">Hangar</a>
          <a shell-nav href="/depots" class="gbt-app-shell__link">Dépôts</a>
        </gbt-app-shell>
      `,
    })
    class UncontrolledHost {}

    const fixture = TestBed.createComponent(UncontrolledHost)
    fixture.detectChanges()
    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    fixture.nativeElement.querySelector('.gbt-app-shell__collapse-toggle').click()
    fixture.detectChanges()

    expect(nav.classList.contains('gbt-app-shell__nav--collapsed')).toBe(false)
  })

  it('omits the collapse-toggle button when collapsible is false, without needing collapseLabel/expandLabel', () => {
    @Component({
      standalone: true,
      imports: [AppShell],
      template: `
        <gbt-app-shell
          navLabel="Navigation principale"
          skipLabel="Aller au contenu principal"
          openMenuLabel="Ouvrir la navigation"
          closeMenuLabel="Fermer la navigation"
          [collapsible]="false"
        >
          <a shell-brand href="/">Hangar</a>
          <a shell-nav href="/depots" class="gbt-app-shell__link">Dépôts</a>
        </gbt-app-shell>
      `,
    })
    class NotCollapsibleHost {}

    const fixture = TestBed.createComponent(NotCollapsibleHost)
    fixture.detectChanges()

    expect(fixture.nativeElement.querySelector('.gbt-app-shell__collapse-toggle')).toBeNull()
  })

  it('still lets an app drive collapsed/collapsedChange from its own control when collapsible is false', () => {
    @Component({
      standalone: true,
      imports: [AppShell],
      template: `
        <button type="button" data-external-toggle (click)="collapsed.set(!collapsed())">
          Basculer
        </button>
        <gbt-app-shell
          navLabel="Navigation principale"
          skipLabel="Aller au contenu principal"
          openMenuLabel="Ouvrir la navigation"
          closeMenuLabel="Fermer la navigation"
          [collapsible]="false"
          [collapsed]="collapsed()"
          (collapsedChange)="collapsed.set($event)"
        >
          <a shell-brand href="/">Hangar</a>
          <a shell-nav href="/depots" class="gbt-app-shell__link">Dépôts</a>
        </gbt-app-shell>
      `,
    })
    class ExternallyControlledHost {
      collapsed = signal(false)
    }

    const fixture = TestBed.createComponent(ExternallyControlledHost)
    fixture.detectChanges()
    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(nav.classList.contains('gbt-app-shell__nav--collapsed')).toBe(false)

    fixture.nativeElement.querySelector('[data-external-toggle]').click()
    fixture.detectChanges()

    expect(nav.classList.contains('gbt-app-shell__nav--collapsed')).toBe(true)
  })

  it('has no violation detected by axe, nav collapsed', async () => {
    const fixture = setup()
    collapseToggle(fixture).click()
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })

  it('has no violation detected by axe', async () => {
    await expectNoA11yViolations(setup().nativeElement)
  })
})
