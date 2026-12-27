import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'
import { MentionCount } from '@masmarino/gabarit/mention-count'

@Component({
  selector: 'gbt-navigation-rail',
  template: `
    <div class="gbt-navigation-rail__brand"><ng-content select="[brand]" /></div>
    <div class="gbt-navigation-rail__pages"><ng-content /></div>
    <div class="gbt-navigation-rail__foot"><ng-content select="[foot]" /></div>
  `,
  styleUrl: './navigation-rail.scss',
  host: { role: 'navigation', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NavigationRail {
  label = input('Main')
}

@Component({
  selector: 'button[gbtRailItem], a[gbtRailItem]',
  imports: [Icon, MentionCount],
  template: `
    <span class="gbt-rail-item__icon">
      <gbt-icon [name]="icon()" />
      @if (count() > 0) {
        <span class="gbt-rail-item__count"><gbt-mention-count [count]="count()" /></span>
      }
    </span>
    <span class="gbt-rail-item__label"><ng-content /></span>
    @if (count() > 0) {
      <span class="gbt-rail-item__told">{{ count() }} {{ countLabel() }}</span>
    }
  `,
  styleUrl: './rail-item.scss',
  host: {
    '[attr.aria-current]': "current() ? 'page' : null",
    '[class.gbt-rail-item--current]': 'current()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RailItem {
  icon = input.required<string>()
  current = input(false, { transform: booleanAttribute })
  count = input(0, { transform: numberAttribute })
  countLabel = input('unread')
}

@Component({
  selector: 'button[gbtRailButton]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    @if (busy()) {
      <span class="gbt-rail-button__pip"></span>
    }
  `,
  styleUrl: './rail-button.scss',
  host: {
    '[attr.aria-pressed]': 'on()',
    '[class.gbt-rail-button--on]': 'on() === true',
    '[class.gbt-rail-button--large]': 'large()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RailButton {
  icon = input.required<string>()
  /** A setting's state; `null` for a plain button. */
  on = input<boolean | null>(null)
  large = input(false, { transform: booleanAttribute })
  busy = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'button[gbtRailSearch]',
  imports: [Icon],
  template: `
    <gbt-icon name="search" />
    <span class="gbt-rail-search__label">{{ title() }}</span>
    <span class="gbt-rail-search__keys" aria-hidden="true">{{ shortcut() }}</span>
  `,
  styleUrl: './rail-search.scss',
  host: { '[attr.aria-keyshortcuts]': 'keys()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RailSearch {
  title = input.required<string>()
  shortcut = input.required<string>()
  /** The shortcut as `aria-keyshortcuts` writes it. */
  keys = input<string | null>(null)
}
