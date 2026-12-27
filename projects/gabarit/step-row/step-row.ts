import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-step-row',
  imports: [Icon],
  template: `
    @switch (state()) {
      @case ('todo') {
        <span class="gbt-step-row__number">{{ number() }}</span>
      }
      @case ('waiting') {
        <span class="gbt-step-row__ring"></span>
      }
      @default {
        <gbt-icon
          [name]="
            state() === 'done' ? 'circle-check' : state() === 'running' ? 'sparkles' : 'minus'
          "
        />
      }
    }
    <span class="gbt-step-row__words">
      <span class="gbt-step-row__title">{{ title() }}</span>
      @if (detail()) {
        <span class="gbt-step-row__detail">{{ detail() }}</span>
      }
    </span>
    @if (stateLabel()) {
      <span class="gbt-step-row__told">{{ stateLabel() }}</span>
    }
  `,
  styleUrl: './step-row.scss',
  host: { role: 'listitem', '[attr.data-state]': 'state()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class StepRow {
  title = input.required<string>()
  detail = input('')
  number = input(1, { transform: numberAttribute })
  state = input<'todo' | 'waiting' | 'running' | 'done' | 'skipped'>('todo')
  stateLabel = input('')
}
