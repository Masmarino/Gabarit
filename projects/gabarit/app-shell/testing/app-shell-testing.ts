import { Component, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { AppShell } from '../app-shell'

@Component({
  imports: [AppShell],
  template: `
    <gbt-app-shell
      navLabel="Navigation principale"
      skipLabel="Aller au contenu principal"
      openMenuLabel="Ouvrir la navigation"
      closeMenuLabel="Fermer la navigation"
      collapseLabel="Réduire la navigation"
      expandLabel="Agrandir la navigation"
      [collapsed]="collapsed()"
      (collapsedChange)="collapsed.set($event)"
    >
      <a shell-brand href="/">Hangar</a>
      <a shell-nav href="/depots" class="gbt-app-shell__link" aria-current="page">Dépôts</a>
      <a shell-nav href="/utilisateurs" class="gbt-app-shell__link">Utilisateurs</a>
      <h1 shell-header>Tableau de bord</h1>
      <p data-content>Le contenu de la page.</p>
    </gbt-app-shell>
  `,
})
export class HostComponent {
  collapsed = signal(false)
}

export function setup() {
  const fixture = TestBed.createComponent(HostComponent)
  fixture.detectChanges()
  return fixture
}

export const button = (f: ReturnType<typeof setup>): HTMLButtonElement =>
  f.nativeElement.querySelector('.gbt-app-shell__toggle')

export const collapseToggle = (f: ReturnType<typeof setup>): HTMLButtonElement =>
  f.nativeElement.querySelector('.gbt-app-shell__collapse-toggle')
