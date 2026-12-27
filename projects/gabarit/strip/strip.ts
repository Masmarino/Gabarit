import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-strip',
  template: `<ng-content />`,
  styleUrl: './strip.scss',
  host: { '[attr.data-line]': 'line()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Strip {
  line = input<'below' | 'above'>('below')
}
