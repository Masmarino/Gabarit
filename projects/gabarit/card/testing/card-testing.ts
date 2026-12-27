import { Component, signal } from '@angular/core'
import { ComponentFixture, TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Checkbox } from '../../checkbox/checkbox'
import { Icon } from '../../icon/icon'
import { Switch } from '../../switch/switch'
import { Card, CardHeader } from '../card'
import { CardLink } from '../card-link'
import { readStylesheet } from '../../src/testing/stylesheet'

@Component({
  imports: [Card, CardHeader],
  template: `
    <gbt-card [heading]="heading()">
      <div card-header class="custom">Chemin/du/fichier.ts</div>
      <button card-header-actions type="button" class="act">Ouvrir</button>
      <p class="body">Corps</p>
    </gbt-card>
  `,
})
export class CustomHeaderHost {
  heading = signal('')
}

@Component({
  imports: [Card, CardHeader, CardLink],
  template: `
    <gbt-card>
      <h3 card-header><a gbtCardLink href="/release/1">Release 1.2.0</a></h3>
      <button card-header-actions type="button" class="act">Télécharger</button>
      <p>Corps</p>
      <a href="/notes" class="inner">Notes</a>
    </gbt-card>
  `,
})
export class ProjectedLinkHost {}

export function mount(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Card)
  for (const [name, value] of Object.entries(inputs)) {
    fixture.componentRef.setInput(name, value)
  }
  fixture.detectChanges()
  return fixture
}

export const cardRoot = (f: { nativeElement: HTMLElement }): HTMLElement =>
  f.nativeElement.querySelector('.gbt-card') as HTMLElement

export const cardHeader = (f: { nativeElement: HTMLElement }): HTMLElement | null =>
  f.nativeElement.querySelector('.gbt-card__header')

export const iconName = (f: ComponentFixture<unknown>, within: string): string | null => {
  const icon = f.debugElement.query(By.css(`${within} gbt-icon`))
  return icon ? (icon.injector.get(Icon).name() as string) : null
}

export const userAttrs = (el: Element): string[] =>
  el.getAttributeNames().filter((n) => !n.startsWith('_ng'))

export const CARD_SCSS = readStylesheet('card/card.scss')

export const CARD_LINK_SCSS = readStylesheet('card/card-link.scss')

@Component({
  imports: [Card],
  template: `
    <gbt-card [heading]="heading()">
      <div card-header class="custom">Chemin/du/fichier.ts</div>
      <p class="body">Corps</p>
    </gbt-card>
  `,
})
export class CardOnlyHost {
  heading = signal('')
}

@Component({
  imports: [Card, Switch, Checkbox],
  template: `
    <gbt-card heading="Notifications" href="/settings/notifications">
      <gbt-switch label="Courriel" />
      <gbt-checkbox label="Résumé hebdomadaire" />
    </gbt-card>
  `,
})
export class LinkWithControlsHost {}

@Component({
  imports: [Card, CardHeader],
  template: `
    <gbt-card tone="warning">
      <div card-header class="custom">Quota</div>
      <p>Corps</p>
    </gbt-card>
  `,
})
export class TonedCustomHeaderHost {}
