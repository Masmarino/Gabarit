import { Component, Directive, HostListener, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { Button } from '../button'

@Directive({ selector: '[gbtFakeNavigate]' })
export class FakeNavigate {
  static navigations = 0

  @HostListener('click')
  navigate(): void {
    FakeNavigate.navigations++
  }
}

@Component({
  imports: [Button, FakeNavigate],
  template: `
    <a
      gbtButton
      href="#/groups"
      gbtFakeNavigate
      [variant]="variant()"
      [size]="size()"
      [block]="block()"
      [iconName]="iconName()"
      [iconOnly]="iconOnly()"
      [disabled]="disabled()"
      (click)="clicks.update((n) => n + 1)"
      >Groupes</a
    >
  `,
})
class HostComponent {
  variant = signal<ButtonVariantForTest>('primary')
  size = signal<'small' | 'medium' | 'large'>('medium')
  block = signal(false)
  iconName = signal<string | null>(null)
  iconOnly = signal(false)
  disabled = signal(false)
  clicks = signal(0)
}

type ButtonVariantForTest = 'primary' | 'secondary' | 'danger' | 'ghost' | 'ghost-danger' | 'link'

export function renderLink(configure: (host: HostComponent) => void = () => {}) {
  const fixture = TestBed.createComponent(HostComponent)
  configure(fixture.componentInstance)
  fixture.detectChanges()
  const link: HTMLAnchorElement = fixture.nativeElement.querySelector('a')
  return { fixture, link }
}

@Component({
  imports: [Button],
  template: `<a gbtButton href="#/x" tabindex="0" [disabled]="disabled()">Aller</a>`,
})
export class TabindexHost {
  disabled = signal(false)
}

@Component({
  imports: [Button],
  template: `<a gbtButton class="my-link" href="#/x">Aller</a>`,
})
export class ClassHost {}

@Component({
  imports: [Button],
  template: `<a
    gbtButton
    href="#/new"
    aria-label="Nouveau groupe"
    iconName="plus"
    [iconOnly]="true"
  ></a>`,
})
export class IconOnlyHost {}
