import { booleanAttribute, ChangeDetectionStrategy, Component, input, model } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

let nextId = 0

@Component({
  selector: 'button[gbtStageButton]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <ng-content />
  `,
  styleUrl: './stage-button.scss',
  host: {
    '[attr.data-tone]': 'tone()',
    '[class.gbt-stage-button--stacked]': 'stacked()',
    '[class.gbt-stage-button--large]': 'large()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StageButton {
  icon = input.required<string>()
  tone = input<'neutral' | 'go' | 'stop'>('neutral')
  stacked = input(false, { transform: booleanAttribute })
  large = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-stage-tabs',
  template: `
    @for (tab of tabs(); track tab.id) {
      <label>
        <input
          type="radio"
          [name]="group"
          [checked]="tab.id === chosen()"
          (change)="chosen.set(tab.id)"
        />
        {{ tab.label }}
      </label>
    }
  `,
  styleUrl: './stage-tabs.scss',
  host: { role: 'radiogroup', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StageTabs {
  label = input.required<string>()
  tabs = input.required<readonly { id: string; label: string }[]>()
  chosen = model.required<string>()

  protected readonly group = `gbt-stage-tabs-${++nextId}`
}

@Component({
  selector: 'button[gbtStagePill]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span><ng-content /></span>
  `,
  styleUrl: './stage-pill.scss',
  host: { '[attr.aria-pressed]': 'chosen()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StagePill {
  icon = input.required<string>()
  chosen = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'button[gbtStageSwitch]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-stage-switch__words">
      <span>{{ title() }}</span>
      <span class="gbt-stage-switch__detail">{{ detail() }}</span>
    </span>
    <span class="gbt-stage-switch__track"></span>
  `,
  styleUrl: './stage-switch.scss',
  host: { role: 'switch', '[attr.aria-checked]': 'on()', '(click)': 'on.set(!on())' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StageSwitch {
  icon = input.required<string>()
  title = input.required<string>()
  detail = input('')
  on = model(false)
}
