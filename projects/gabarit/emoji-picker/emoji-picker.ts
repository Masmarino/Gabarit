import { booleanAttribute, ChangeDetectionStrategy, Component, input, model } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

let nextId = 0

@Component({
  selector: 'gbt-picker-tabs',
  imports: [Icon],
  template: `
    @for (tab of tabs(); track tab.id) {
      <label>
        <input
          type="radio"
          [name]="group"
          [checked]="tab.id === chosen()"
          (change)="chosen.set(tab.id)"
        />
        <gbt-icon [name]="tab.icon" />
        {{ tab.label }}
      </label>
    }
  `,
  styleUrl: './picker-tabs.scss',
  host: { role: 'radiogroup', '[attr.aria-label]': 'label()', '[attr.data-look]': 'look()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PickerTabs {
  label = input.required<string>()
  tabs = input.required<readonly { id: string; label: string; icon: string }[]>()
  chosen = model.required<string>()
  look = input<'tabs' | 'pills'>('tabs')

  protected readonly group = `gbt-picker-tabs-${++nextId}`
}

@Component({
  selector: 'button[gbtPickerRailItem]',
  template: `<ng-content />`,
  styleUrl: './picker-rail-item.scss',
  host: { '[attr.aria-current]': "seen() ? 'true' : null" },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PickerRailItem {
  seen = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-picker-section',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <ng-content select="[lead]" />
    <h3>{{ title() }}</h3>
    @if (count() !== null) {
      <span>{{ count() }}</span>
    }
  `,
  styleUrl: './picker-section.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PickerSection {
  title = input.required<string>()
  icon = input<string | null>(null)
  count = input<number | null>(null)
}

@Component({
  selector: 'button[gbtPickerCell]',
  template: `<ng-content />`,
  styleUrl: './picker-cell.scss',
  host: {
    '[class.gbt-picker-cell--chosen]': 'chosen()',
    '[class.gbt-picker-cell--picture]': 'picture()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PickerCell {
  chosen = input(false, { transform: booleanAttribute })
  picture = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-picker-empty',
  imports: [Icon],
  template: `
    <span class="gbt-picker-empty__disc"><gbt-icon [name]="icon()" /></span>
    <strong>{{ title() }}</strong>
    <span>{{ detail() }}</span>
  `,
  styleUrl: './picker-empty.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PickerEmpty {
  icon = input('search')
  title = input.required<string>()
  detail = input('')
}

@Component({
  selector: 'gbt-picker-foot',
  template: `
    <span class="gbt-picker-foot__picture"><ng-content /></span>
    <span class="gbt-picker-foot__words">
      <span class="gbt-picker-foot__name">{{ name() }}</span>
      <span class="gbt-picker-foot__from">{{ from() }}</span>
    </span>
    <span class="gbt-picker-foot__aside">{{ aside() }}</span>
  `,
  styleUrl: './picker-foot.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PickerFoot {
  name = input('')
  from = input('')
  aside = input('')
}
