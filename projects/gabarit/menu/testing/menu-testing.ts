import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { Menu } from '../menu'

@Component({
  imports: [Menu],
  template: `
    <gbt-menu label="Mon compte">
      <a role="menuitem" class="gbt-menu__item" href="/compte">Mon compte</a>
      <button role="menuitem" class="gbt-menu__item" type="button" (click)="logout()">
        Déconnexion
      </button>
    </gbt-menu>
  `,
})
export class HostComponent {
  logoutCount = 0
  logout(): void {
    this.logoutCount++
  }
}

export function setup() {
  const fixture = TestBed.createComponent(HostComponent)
  fixture.detectChanges()
  return fixture
}

export const trigger = (f: ReturnType<typeof setup>): HTMLButtonElement =>
  f.nativeElement.querySelector('.gbt-menu__trigger')

export const items = (f: ReturnType<typeof setup>): HTMLElement[] => [
  ...f.nativeElement.querySelectorAll('[role="menuitem"]'),
]
